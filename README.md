# Folio

A guidebook for [noonoo](https://github.com/nixpt/noonoo), made with noonoo.

The chapters are Markdown, the table of contents is TOML, the pages are laid out
by noonoo's own HTML and CSS engine, and the live reader draws them in a window
through noonoo's winit integration. Navigation and the light/dark switch are
`hx-get` requests answered by the book itself, and the switch is a `:has()`
rule. Each example in the text is a real function in `src/samples/`: the book
shows its source and the text it returned when the book was built, so the
examples cannot drift from the API.

## Read it

```sh
cargo run                      # the reader window (Escape closes it)
cargo run -- build book        # static pages and fonts into ./book
cargo run -- list              # the chapters
cargo test --no-default-features   # build and check the book, no window or GPU
```

`--no-default-features` leaves out the window (the `reader` feature), which is
the only part that needs a GPU stack.

## Status

Version 0: chapters on the pipeline, HTML and the tree, CSS, selectors and
the data formats; the reader with chapter navigation and the colour-scheme
switch; the static build. noonoo is pinned to one commit of its main branch
until the 0.21 release is on crates.io.

## Fonts and licences

The code is MIT OR Apache-2.0 (`LICENSE`, `LICENSE-APACHE`). The bundled fonts are
Latin subsets of Noto Sans and Noto Sans Mono under the SIL Open Font License 1.1
(`fonts/OFL.txt`).
