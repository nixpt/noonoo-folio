---
title: CSS
---
# CSS

Style is computed by `noonoo-style`: the cascade, custom properties, the math
functions, `@media`, viewport units, `@font-face` and gradients. The page you
are reading uses most of them. Its colours come from custom properties and
`light-dark()`, and the toggle in the corner flips `color-scheme`.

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
