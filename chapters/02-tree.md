---
title: HTML and the tree
---
# HTML and the tree

The parser follows the HTML standard's tree construction, so markup that is
not well formed still gives the tree a browser would build. Elements the
author left open are closed, a table row without a table body gets one, and
text is put where it belongs.

{{sample:tree}}

The list is indented by depth, so siblings line up and children sit one step in.
The paragraph was never closed in the source, yet `h2` is at the same indent as
`p`: it is the paragraph's sibling, so the paragraph was closed before the
heading. The table, which the source never opened a body for, gets a `tbody`.
The JSON under the list is the dump of a different, smaller document. It
records the tree, not the source's tags, so it has no closing tags to show. The tree itself is a `Document`: an arena of nodes
with checked mutation. Nodes are identified by `NodeId`.

## Reading the tree without a window

The `noonoo-headless` crate dumps the tree and the accessibility tree as JSON,
which makes a page checkable from a test or a script. The sample above calls
`tree_json` directly.
