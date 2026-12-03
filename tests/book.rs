//! The book is a program: these tests build it and check it with the engine,
//! with no window and no GPU.

use noonoo_dom::Document;
use noonoo_engine::Engine;
use noonoo_events::{ElementState, Event, Modifiers, MouseButton, PointerEvent};
use noonoo_folio::samples::SAMPLES;
use noonoo_folio::{Book, BookFetcher, Scheme};
use noonoo_geometry::Size;
use noonoo_hx::Hx;
use noonoo_text::MetricShaper;

fn click() -> Event {
    Event::Click(PointerEvent {
        x: 0.0,
        y: 0.0,
        button: MouseButton::Primary,
        state: ElementState::Released,
        modifiers: Modifiers::default(),
    })
}

fn text_of(doc: &Document, selector: &str) -> String {
    let node = noonoo_query::query_selector(doc, selector)
        .unwrap()
        .unwrap();
    doc.text_content(node)
}

#[test]
fn the_book_loads_its_chapters_in_order() {
    let book = Book::load().unwrap();
    let slugs: Vec<&str> = book.chapters.iter().map(|c| c.slug.as_str()).collect();
    assert_eq!(
        slugs,
        [
            "01-start",
            "02-tree",
            "03-css",
            "04-selectors",
            "05-formats"
        ]
    );
    assert_eq!(book.chapters[0].title, "Start");
}

#[test]
fn every_sample_runs_and_every_chapter_shows_its_samples() {
    let book = Book::load().unwrap();
    for sample in SAMPLES {
        let output = (sample.run)();
        assert!(!output.trim().is_empty(), "{} printed nothing", sample.name);
        assert!(
            book.chapters.iter().any(|c| c
                .html
                .contains(&noonoo_folio::escape(sample.source.trim_end()))),
            "no chapter shows {}",
            sample.name
        );
    }
}

#[test]
fn the_samples_print_what_the_text_says() {
    let by = |name: &str| (SAMPLES.iter().find(|s| s.name == name).unwrap().run)();
    assert_eq!(by("pipeline"), "h1 box: x=8 y=8 width=304 height=38.4");
    let tree = by("tree");
    let lines: Vec<&str> = tree.lines().collect();
    // The paragraph is closed before the heading: `h2` is its sibling, and
    // the table gets a body.
    let at = |name: &str| lines.iter().position(|l| l.trim() == name).unwrap();
    let indent = |i: usize| lines[i].len() - lines[i].trim_start().len();
    assert_eq!(indent(at("p")), indent(at("h2")));
    assert!(indent(at("tbody")) > indent(at("table")));
    assert!(by("css").contains("font-size: 24px"));
    assert!(by("selectors").contains("li:has(ul)      -> [\"a\"]"));
    assert!(by("selectors").contains("[\"b\", \"c\"]"));
    assert!(by("formats").contains("json:"));
}

#[test]
fn every_page_lays_out_with_one_heading_and_a_toc() {
    let book = Book::load().unwrap();
    for i in 0..book.chapters.len() {
        let engine = Engine::from_html(&book.page(i, Scheme::Light, false));
        let doc = engine.dom();
        assert_eq!(
            noonoo_query::query_selector_all(doc, "main h1")
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            noonoo_query::query_selector_all(doc, "nav#toc a")
                .unwrap()
                .len(),
            book.chapters.len()
        );
        let layout = engine.layout(Size::new(960.0, 640.0), &MetricShaper);
        assert!(
            layout.content_height() > 200.0,
            "chapter {i} laid out empty"
        );
        let main = noonoo_query::query_selector(doc, "main#page")
            .unwrap()
            .unwrap();
        let rect = layout.bounding_client_rect(main).unwrap();
        assert!(rect.width > 400.0, "{rect:?}");
    }
}

#[test]
fn the_dark_scheme_is_chosen_by_has_and_changes_the_colours() {
    let book = Book::load().unwrap();
    let colour = |scheme| {
        let engine = Engine::from_html(&book.page(0, scheme, false));
        let styles = engine.compute_styles();
        let body = engine.dom().get_elements_by_tag_name("body")[0];
        let style = styles.get(body).unwrap();
        format!("{:?} on {:?}", style.color, style.background_color)
    };
    assert_ne!(colour(Scheme::Light), colour(Scheme::Dark));
}

#[test]
fn a_toc_click_swaps_the_chapter_and_the_theme_button_flips_the_scheme() {
    let book = Book::load().unwrap();
    let fetcher = BookFetcher::new(&book);
    let hx = Hx::new(&fetcher);
    let mut engine = Engine::from_html(&book.page(0, Scheme::Light, false));

    let link = noonoo_query::query_selector_all(engine.dom(), "nav#toc a").unwrap()[2];
    assert_eq!(text_of(engine.dom(), "main h1"), "Start");
    hx.handle(engine.dom_mut(), &click(), link)
        .unwrap()
        .unwrap();
    assert_eq!(text_of(engine.dom(), "main h1"), "CSS");

    let button = noonoo_query::query_selector(engine.dom(), "#theme")
        .unwrap()
        .unwrap();
    hx.handle(engine.dom_mut(), &click(), button)
        .unwrap()
        .unwrap();
    let marker = noonoo_query::query_selector(engine.dom(), "#scheme")
        .unwrap()
        .unwrap();
    assert_eq!(
        engine.dom().element(marker).unwrap().attr("data-scheme"),
        Some("dark")
    );
}

#[test]
fn the_static_pages_are_plain_links() {
    let book = Book::load().unwrap();
    let page = book.page(1, Scheme::Light, true);
    assert!(page.contains("href=\"03-css.html\""));
    assert!(!page.contains("hx-get=\"/ch/"));
    // Nothing in a static page could answer the theme button, so it is absent
    // and so is the marker that would pin the scheme.
    assert!(!page.contains("hx-get"));
    assert!(!page.contains("id=\"scheme\""));
}

#[test]
fn the_fonts_come_in_through_font_face_and_the_loader() {
    let book = Book::load().unwrap();
    let engine = noonoo_folio::engine_for(&book.page(0, Scheme::Light, false));
    let mut faces: Vec<(String, u16)> = engine
        .loaded_fonts()
        .iter()
        .map(|f| (f.family.clone(), f.weight))
        .collect();
    faces.sort();
    assert_eq!(
        faces,
        [
            ("Folio Mono".to_owned(), 400),
            ("Folio Sans".to_owned(), 400),
            ("Folio Sans".to_owned(), 700)
        ]
    );
}
