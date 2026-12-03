//! # Folio
//!
//! A guidebook for noonoo, made with noonoo. The chapters are Markdown files,
//! the table of contents is `book.toml`, and the examples are the functions in
//! [`samples`]. [`Book`] turns them into HTML pages: for the live reader (see
//! the `reader` feature), for the static build (`folio build`), and for the
//! tests, which lay the pages out with the engine.

use std::cell::Cell;
use std::fmt::Write as _;

use noonoo_engine::Engine;
use noonoo_hx::{Fetcher, HxError, Request, Response};
use noonoo_json::Json;
use noonoo_net::{Completion, LoadError, Loader};

pub mod samples;

#[cfg(feature = "reader")]
pub mod reader;

/// The book's table of contents.
const BOOK_TOML: &str = include_str!("../book.toml");
/// The book's stylesheet.
const STYLE: &str = include_str!("../style.css");

/// The chapters' Markdown, by slug.
const SOURCES: &[(&str, &str)] = &[
    ("01-start", include_str!("../chapters/01-start.md")),
    ("02-tree", include_str!("../chapters/02-tree.md")),
    ("03-css", include_str!("../chapters/03-css.md")),
    ("04-selectors", include_str!("../chapters/04-selectors.md")),
    ("05-formats", include_str!("../chapters/05-formats.md")),
];

/// The licence the fonts come under, written next to them in the static build.
pub const FONT_LICENCE: &str = include_str!("../fonts/OFL.txt");

/// The fonts the book carries: file name and bytes.
pub const FONTS: &[(&str, &[u8])] = &[
    (
        "FolioSans-Regular.ttf",
        include_bytes!("../fonts/FolioSans-Regular.ttf"),
    ),
    (
        "FolioSans-Bold.ttf",
        include_bytes!("../fonts/FolioSans-Bold.ttf"),
    ),
    (
        "FolioSansMono-Regular.ttf",
        include_bytes!("../fonts/FolioSansMono-Regular.ttf"),
    ),
];

/// Serves the book's own fonts to the engine's loader: `@font-face` in
/// `style.css` names `fonts/<file>`, and this answers from the bytes in the
/// binary, so the same declaration works in the reader and in a browser.
pub struct FontLoader;

impl Loader for FontLoader {
    fn start(&self, request: noonoo_net::Request, completion: Completion) {
        let name = request.url.rsplit('/').next().unwrap_or_default();
        completion.complete(match FONTS.iter().find(|(file, _)| *file == name) {
            Some((_, bytes)) => Ok(bytes.to_vec()),
            None => Err(LoadError::Io(format!("no font {name}"))),
        });
    }
}

/// An engine over `html` with the `@font-face` fonts of the page loaded.
pub fn engine_for(html: &str) -> Engine {
    let mut engine = Engine::from_html(html);
    engine.set_base_url("http://folio/");
    engine.set_loader(FontLoader);
    engine.load_resources();
    for _ in 0..8 {
        if engine.poll_resources() {
            engine.load_resources();
        }
    }
    engine
}

/// One chapter.
#[derive(Clone, Debug)]
pub struct Chapter {
    /// The file stem, such as `01-start`.
    pub slug: String,
    /// The title from the chapter's front matter.
    pub title: String,
    /// The body HTML, examples included.
    pub html: String,
}

/// Which colour scheme the page is showing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scheme {
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl Scheme {
    /// The other one.
    pub fn flipped(self) -> Scheme {
        match self {
            Scheme::Light => Scheme::Dark,
            Scheme::Dark => Scheme::Light,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Scheme::Light => "light",
            Scheme::Dark => "dark",
        }
    }
}

/// The whole book.
#[derive(Clone, Debug)]
pub struct Book {
    /// The book's title.
    pub title: String,
    /// The line under it.
    pub subtitle: String,
    /// The chapters, in reading order.
    pub chapters: Vec<Chapter>,
}

/// Why the book could not be built.
#[derive(Debug)]
pub struct BuildError(pub String);

impl std::fmt::Display for BuildError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BuildError {}

/// HTML-escape `text`.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Book {
    /// Read `book.toml` and the chapters, run the samples and build the HTML.
    pub fn load() -> Result<Book, BuildError> {
        let toml =
            noonoo_toml::to_json(BOOK_TOML).map_err(|e| BuildError(format!("book.toml: {e:?}")))?;
        let text = |key: &str| match toml.get(key) {
            Some(Json::String(s)) => Ok(s.clone()),
            _ => Err(BuildError(format!("book.toml: `{key}` is missing"))),
        };
        let slugs = toml
            .get("chapters")
            .and_then(Json::as_array)
            .ok_or_else(|| BuildError("book.toml: `chapters` is missing".into()))?;
        let mut chapters = Vec::new();
        for slug in slugs {
            let Json::String(slug) = slug else {
                return Err(BuildError(
                    "book.toml: a chapter name is not a string".into(),
                ));
            };
            let (_, source) = SOURCES
                .iter()
                .find(|(name, _)| name == slug)
                .ok_or_else(|| BuildError(format!("no chapter file for `{slug}`")))?;
            chapters.push(chapter(slug, source)?);
        }
        Ok(Book {
            title: text("title")?,
            subtitle: text("subtitle")?,
            chapters,
        })
    }

    /// The index of the chapter named `slug`.
    pub fn index_of(&self, slug: &str) -> Option<usize> {
        self.chapters.iter().position(|c| c.slug == slug)
    }

    /// The table of contents, with chapter `current` marked. Links work as
    /// plain links in a browser and as `hx-get` requests in the reader.
    fn toc(&self, current: usize, plain: bool) -> String {
        let mut out = String::from("<nav id=\"toc\">");
        for (i, c) in self.chapters.iter().enumerate() {
            let here = if i == current { " class=\"here\"" } else { "" };
            let _ = write!(
                out,
                "<a href=\"{}\"{here} {}>{}</a>",
                href(&c.slug, plain),
                hx(&c.slug, plain),
                escape(&c.title)
            );
        }
        out.push_str("</nav>");
        out
    }

    /// Chapter `i` as the content of `<main id="page">`: its body and the
    /// links to the neighbouring chapters.
    pub fn fragment(&self, i: usize, plain: bool) -> String {
        let mut out = self.chapters[i].html.clone();
        out.push_str("<div class=\"pager\">");
        match i.checked_sub(1).map(|p| &self.chapters[p]) {
            Some(p) => {
                let _ = write!(
                    out,
                    "<a href=\"{}\" {}>&larr; {}</a>",
                    href(&p.slug, plain),
                    hx(&p.slug, plain),
                    escape(&p.title)
                );
            }
            None => out.push_str("<span></span>"),
        }
        if let Some(n) = self.chapters.get(i + 1) {
            let _ = write!(
                out,
                "<a href=\"{}\" {}>{} &rarr;</a>",
                href(&n.slug, plain),
                hx(&n.slug, plain),
                escape(&n.title)
            );
        }
        out.push_str("</div>");
        out
    }

    /// A full page for chapter `i`. With `plain`, links are ordinary
    /// `<a href>`s to the other static pages; without it they carry `hx-get`
    /// as well, for the reader.
    ///
    /// The plain pages have no theme button and no scheme marker: nothing
    /// there could answer the button, and without the marker `color-scheme:
    /// light dark` follows the reader's own preference.
    pub fn page(&self, i: usize, scheme: Scheme, plain: bool) -> String {
        let (button, marker) = if plain {
            (String::new(), String::new())
        } else {
            (
                "<button class=\"theme\" id=\"theme\" hx-get=\"/theme\" hx-target=\"#scheme\" hx-swap=\"outerHTML\">Light / dark</button>"
                    .to_string(),
                scheme_marker(scheme),
            )
        };
        format!(
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\"><title>{title} - {book}</title><style>{style}</style></head><body>\
             <header class=\"bar\"><div><span class=\"name\">{book}</span><span class=\"tag\">{sub}</span></div>\
             {button}</header>\
             <div id=\"app\">{toc}<main id=\"page\">{page}</main></div>{scheme}</body></html>",
            title = escape(&self.chapters[i].title),
            book = escape(&self.title),
            sub = escape(&self.subtitle),
            style = STYLE,
            toc = self.toc(i, plain),
            page = self.fragment(i, plain),
            scheme = marker,
        )
    }
}

fn href(slug: &str, plain: bool) -> String {
    if plain {
        format!("{slug}.html")
    } else {
        format!("#{slug}")
    }
}

fn hx(slug: &str, plain: bool) -> String {
    if plain {
        String::new()
    } else {
        format!("hx-get=\"/ch/{slug}\" hx-target=\"#page\"")
    }
}

/// The element the theme rule in `style.css` looks for.
fn scheme_marker(scheme: Scheme) -> String {
    format!(
        "<span id=\"scheme\" data-scheme=\"{}\" hidden></span>",
        scheme.name()
    )
}

/// Build one chapter: split its front matter, convert the Markdown, and put
/// each sample's source and output where the chapter asks for it.
fn chapter(slug: &str, source: &str) -> Result<Chapter, BuildError> {
    let (front, body) = noonoo_markdown::split_front_matter(source);
    let title = front
        .get("title")
        .ok_or_else(|| BuildError(format!("{slug}: no title in the front matter")))?
        .to_owned();
    let mut html = noonoo_markdown::markdown_to_html(body);
    for sample in samples::SAMPLES {
        let marker = format!("<p>{{{{sample:{}}}}}</p>", sample.name);
        if html.contains(&marker) {
            html = html.replace(&marker, &sample_html(sample));
        }
    }
    if let Some(at) = html.find("{{sample:") {
        let end = html[at..].find("}}").map_or(html.len(), |e| at + e + 2);
        return Err(BuildError(format!(
            "{slug}: unknown sample {}",
            &html[at..end]
        )));
    }
    Ok(Chapter {
        slug: slug.to_owned(),
        title,
        html,
    })
}

fn sample_html(sample: &samples::Sample) -> String {
    format!(
        "<pre><code>{}</code></pre><p class=\"label\">Output</p><pre class=\"out\">{}</pre>",
        escape(sample.source.trim_end()),
        escape(&(sample.run)())
    )
}

/// Answers the reader's `hx-get` requests from memory: `/ch/<slug>` with a
/// chapter's fragment and `/theme` with the flipped scheme marker.
pub struct BookFetcher<'a> {
    book: &'a Book,
    dark: Cell<bool>,
}

impl<'a> BookFetcher<'a> {
    /// A fetcher for `book`, starting in the light scheme.
    pub fn new(book: &'a Book) -> Self {
        Self {
            book,
            dark: Cell::new(false),
        }
    }
}

impl Fetcher for BookFetcher<'_> {
    fn fetch(&self, request: &Request) -> Result<Response, HxError> {
        let url = request.url.as_str();
        let body = if url == "/theme" {
            self.dark.set(!self.dark.get());
            scheme_marker(if self.dark.get() {
                Scheme::Dark
            } else {
                Scheme::Light
            })
        } else if let Some(slug) = url.strip_prefix("/ch/") {
            let i = self
                .book
                .index_of(slug)
                .ok_or_else(|| HxError(format!("no chapter {slug}")))?;
            self.book.fragment(i, false)
        } else {
            return Err(HxError(format!("no such page {url}")));
        };
        Ok(Response { status: 200, body })
    }
}
