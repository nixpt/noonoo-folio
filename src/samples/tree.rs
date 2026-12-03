use noonoo_html::parse;

pub fn run() -> String {
    let doc = parse("<p>one<h2>two</h2><table><tr><td>cell</table>");
    let names: Vec<String> = doc
        .elements()
        .into_iter()
        .map(|id| doc.element(id).unwrap().name.clone())
        .collect();
    let small = parse("<p class=a>hi</p>");
    format!(
        "{}\n{}",
        names.join(" > "),
        noonoo_headless::tree_json(&small)
    )
}
