---
title: Start
---
# Start

Noonoo is an HTML and CSS engine written from scratch in Rust: it parses a
page, works out its styles, lays it out, and paints it. This book is a noonoo
document. The text you are reading was written in Markdown, turned into HTML by
`noonoo-markdown`, styled by `noonoo-style`, laid out by `noonoo-layout` and
drawn through the window integration. Every example below is real code in this
repository: it is compiled and run when the book is built, and the output
shown under it is what it printed.

## The pipeline

A page goes through four steps. `noonoo-html` builds a tree, `noonoo-style`
computes each element's style, `noonoo-layout` places boxes and lines of text,
and `noonoo-paint` turns the result into drawing commands. The `Engine` type in
`noonoo-engine` holds a document and runs the steps for you.

{{sample:pipeline}}

The box has a position and a size in pixels, taken from the layout the engine
computed for a 320 pixel wide viewport. Nothing was drawn: layout can be read
without a window, which is how the tests in this repository check the book.

## Reading this book

Use the list on the left, or the links at the bottom of a page, to move between
chapters. In the window each link is an `hx-get` request answered from memory
by the book itself, and the new chapter replaces the page in place; see the
interaction chapter once it exists. The same chapters are also written out as
plain static pages with `folio build`.
