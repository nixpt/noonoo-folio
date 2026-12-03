//! `folio`: open the book, or write it out as static pages.
//!
//! ```sh
//! folio              # the live reader window
//! folio build [dir]  # static HTML pages and fonts into dir (default: book)
//! folio list         # the chapters
//! ```

use std::path::Path;
use std::process::ExitCode;

use noonoo_folio::{Book, FONT_LICENCE, FONTS, Scheme};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("folio: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let book = Book::load().map_err(|e| e.to_string())?;
    match args.first().map(String::as_str) {
        None | Some("read") => read(book),
        Some("build") => build(&book, Path::new(args.get(1).map_or("book", String::as_str))),
        Some("list") => {
            for chapter in &book.chapters {
                println!("{}  {}", chapter.slug, chapter.title);
            }
            Ok(())
        }
        Some("--help" | "-h" | "help") => {
            println!("usage: folio [read | build [dir] | list]");
            Ok(())
        }
        Some(other) => Err(format!("unknown command `{other}` (try `folio help`)")),
    }
}

#[cfg(feature = "reader")]
fn read(book: Book) -> Result<(), String> {
    noonoo_folio::reader::run(book).map_err(|e| e.to_string())
}

#[cfg(not(feature = "reader"))]
fn read(_: Book) -> Result<(), String> {
    Err("built without the `reader` feature; use `folio build`".into())
}

/// Write every chapter as `<slug>.html`, the first also as `index.html`, and
/// the fonts the pages name.
fn build(book: &Book, dir: &Path) -> Result<(), String> {
    let io = |e: std::io::Error| e.to_string();
    std::fs::create_dir_all(dir.join("fonts")).map_err(io)?;
    for (i, chapter) in book.chapters.iter().enumerate() {
        let page = book.page(i, Scheme::Light, true);
        std::fs::write(dir.join(format!("{}.html", chapter.slug)), &page).map_err(io)?;
        if i == 0 {
            std::fs::write(dir.join("index.html"), &page).map_err(io)?;
        }
    }
    std::fs::write(dir.join("fonts").join("OFL.txt"), FONT_LICENCE).map_err(io)?;
    for (name, bytes) in FONTS {
        std::fs::write(dir.join("fonts").join(name), bytes).map_err(io)?;
    }
    println!("wrote {} pages to {}", book.chapters.len(), dir.display());
    Ok(())
}
