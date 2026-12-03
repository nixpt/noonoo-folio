---
title: HTML and the tree
---
# HTML and the tree

The parser follows the HTML standard's tree construction, so markup that is
not well formed still gives the tree a browser would build. Elements the
author left open are closed, a table row without a table body gets one, and
text is put where it belongs.

{{sample:tree}}

The paragraph was never closed in the source, yet the list above shows it
closed before the heading. The tree itself is a `Document`: an arena of nodes
with checked mutation. Nodes are identified by `NodeId`, and the ids are
stable for the same bytes, so a test can name a node and find it again.

## Reading the tree without a window

The `noonoo-headless` crate dumps the tree and the accessibility tree as JSON,
which makes a page checkable from a test or a script. The command
`noonoo --tree page.html` prints the same thing from the command line.
