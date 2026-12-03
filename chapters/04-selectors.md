---
title: Selectors
---
# Selectors

`noonoo-selectors` parses and matches selectors: type, class, id, attributes,
the structural pseudo-classes, `:not()`, `:is()`, `:where()`, `:has()`, the four
combinators and pseudo-elements. `noonoo-query` applies them to a document the
way `querySelectorAll` does.

{{sample:selectors}}

## `:has()`

`:has()` selects an element by what is inside it or after it. It is the one
selector that looks forward, so noonoo bounds the work it may do: a stylesheet
pass or a query has a budget of steps, and a `:has()` that runs out matches
nothing, and so does any selector that reached it, `:not()` included, so a
budget can never turn a cut into a match.

This book uses `:has()` for its theme: `body:has(#scheme[data-scheme="dark"])`
sets the dark scheme with no script and no class on the body.

## Query errors

A selector the engine cannot evaluate is an error rather than a silent
no-match, so a typo does not look like an empty result.
