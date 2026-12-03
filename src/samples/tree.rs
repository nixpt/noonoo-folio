use noonoo_html::parse;

pub fn run() -> String {
    let doc = parse("<p>one<h2>two</h2><table><tr><td>cell</table>");
    // One line per element in document order, indented by depth: siblings
    // share an indent, children sit one step further in.
    let names: Vec<String> = doc
        .elements()
        .into_iter()
        .map(|id| {
            let mut depth = 0usize;
            let mut at = id;
            while let Some(up) = doc.tree().parent(at) {
                depth += 1;
                at = up;
            }
            // The document node is the root, so depth 1 is the html element.
            format!(
                "{}{}",
                "  ".repeat(depth.saturating_sub(1)),
                doc.element(id).unwrap().name
            )
        })
        .collect();
    let small = parse("<p class=a>hi</p>");
    format!(
        "{}\n{}",
        names.join("\n"),
        noonoo_headless::tree_json(&small)
    )
}
