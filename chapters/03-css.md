---
title: CSS
---
# CSS

Style is computed by `noonoo-style` from the rules `noonoo-css` parses. The
page you are reading uses custom properties with `var()`, `light-dark()`,
`color-scheme`, `:has()`, one `@media (max-width)` rule and `@font-face`; the
sample below adds `calc()`. The toggle in the corner flips `color-scheme`.

{{sample:css}}

## Light and dark

`color-scheme: light dark` tells the engine the page supports both, and
`light-dark(a, b)` picks a or b by the scheme in force. The toggle on this page
does not run a script. It asks the book for a small element carrying the new
scheme, swaps it in with `hx-get`, and a rule using `:has()` on the body sets
`color-scheme` from it. The next chapter is about that `:has()`.

## Fonts

The book sets its text in a font it carries itself, declared with
`@font-face` and a `url()` the page resolves through the loader. The font is a
Latin subset of Noto Sans under the SIL Open Font License; see `fonts/`.
