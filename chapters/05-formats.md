---
title: Data formats
---
# Data formats

Noonoo reads the formats an application meets around a page without borrowing
a parser for any of them: JSON, TOML, INI, CSV and TSV, caison, XML and
Markdown. The book's own table of contents is a TOML file, and every chapter
is a Markdown file with a small front matter block.

{{sample:formats}}

Each parser is a separate crate and none uses a third-party dependency. Some
build on the shared `noonoo-parse` helpers or on each other (TOML and INI on the
JSON value, XML on the DOM), so a program pays only for the crates it names. TOML and INI can be turned into the same JSON value
the JSON parser produces, which is how the tree dump and the configuration
files of the tools in this family share one shape.

## What this book reads

At build time the book reads `book.toml` with `noonoo-toml`, splits each
chapter's front matter with `noonoo-markdown`, and converts the text to HTML.
The window then lays out that HTML with the same engine you have just read
about.
