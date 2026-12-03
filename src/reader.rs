//! The live reader: the book in a window, drawn by noonoo.
//!
//! One document holds the whole page (header, contents, chapter). A click is
//! dispatched into it by the shell; the listener only queues the click, and
//! after the window event the reader hands it to `noonoo-hx`, which asks the
//! [`BookFetcher`] for the next chapter (or the flipped colour scheme) and
//! swaps the answer into the document. The window then lays the page out
//! again.

use std::sync::mpsc::{Receiver, channel};

use noonoo_dom::NodeId;
use noonoo_engine::{Engine, FontData};
use noonoo_events::{Event, EventPhase, Propagation};
use noonoo_geometry::{Rect, Size};
use noonoo_hx::Hx;
use noonoo_shell::Host;
use noonoo_ttf::{Font, FontSet};
use noonoo_winit::{Flow, View};
use winit::application::ApplicationHandler;
use winit::event::{ElementState, WindowEvent};
use winit::event_loop::{ActiveEventLoop, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::window::WindowId;

use crate::{Book, BookFetcher, Scheme, engine_for};

/// The faces `@font-face` loaded into `engine`, as a set the window can
/// measure and draw with.
fn font_set(engine: &Engine) -> Result<&'static FontSet<'static>, Box<dyn std::error::Error>> {
    let mut set = FontSet::new();
    for face in engine.loaded_fonts() {
        let FontData::Bytes(bytes) = &face.data else {
            continue;
        };
        let font = Font::parse(bytes).map_err(|e| format!("{}: {e:?}", face.family))?;
        let font: &'static Font = Box::leak(Box::new(font));
        set.add(face.family.clone(), face.weight, face.italic, font);
    }
    set.set_generic("sans-serif", ["Folio Sans"]);
    set.set_generic("monospace", ["Folio Mono"]);
    Ok(Box::leak(Box::new(set)))
}

struct Reader {
    view: View,
    clicks: Receiver<(NodeId, Event)>,
    fetcher: BookFetcher<'static>,
}

impl Reader {
    fn new(book: &'static Book) -> Result<Self, Box<dyn std::error::Error>> {
        let size = Size::new(1000.0, 720.0);
        let mut host = Host::new(size);
        let page = engine_for(&book.page(0, Scheme::Light, false));
        let fonts = font_set(&page)?;
        host.add_content(page, Rect::new(0.0, 0.0, size.width, size.height));

        let (send, clicks) = channel();
        let view = View::new(
            format!("{} - {}", book.title, book.subtitle),
            host,
            move |node, event, phase| {
                // Called once per node on the path; the target's turn is enough.
                if let (Event::Click(_), EventPhase::Target) = (event, phase) {
                    let _ = send.send((node, event.clone()));
                }
                Propagation::Continue
            },
        )
        .with_fonts(fonts)
        .with_resize_hook(|host, size| {
            for layer in host.layers_mut() {
                layer.rect.width = size.width;
                layer.rect.height = size.height;
            }
        });
        Ok(Self {
            view,
            clicks,
            fetcher: BookFetcher::new(book),
        })
    }

    /// Give the queued clicks to hx, and redraw if one changed the page.
    fn navigate(&mut self) {
        let hx = Hx::new(&self.fetcher);
        let mut changed = false;
        while let Ok((node, event)) = self.clicks.try_recv() {
            let doc = self.view.host_mut().layers_mut()[0].engine_mut().dom_mut();
            match hx.handle(doc, &event, node) {
                Ok(Some(_)) => changed = true,
                Ok(None) => {}
                Err(error) => eprintln!("folio: {}", error.0),
            }
        }
        if changed {
            self.view.invalidate();
        }
    }
}

impl ApplicationHandler for Reader {
    fn can_create_surfaces(&mut self, event_loop: &dyn ActiveEventLoop) {
        self.view.can_create_surfaces(event_loop);
    }

    fn window_event(&mut self, event_loop: &dyn ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let WindowEvent::KeyboardInput { event: key, .. } = &event
            && key.state == ElementState::Pressed
            && key.logical_key == Key::Named(NamedKey::Escape)
        {
            event_loop.exit();
            return;
        }
        if self.view.window_event(event) == Flow::Close {
            event_loop.exit();
        }
        self.navigate();
    }

    fn about_to_wait(&mut self, _: &dyn ActiveEventLoop) {
        self.view.about_to_wait();
    }

    fn proxy_wake_up(&mut self, _: &dyn ActiveEventLoop) {
        self.view.proxy_wake_up();
    }

    fn suspended(&mut self, _: &dyn ActiveEventLoop) {
        self.view.suspended();
    }
}

/// Open the reader window on `book` and run until it closes.
pub fn run(book: Book) -> Result<(), Box<dyn std::error::Error>> {
    // The window keeps the book for as long as it runs.
    let book: &'static Book = Box::leak(Box::new(book));
    EventLoop::new()?.run_app(Reader::new(book)?)?;
    Ok(())
}
