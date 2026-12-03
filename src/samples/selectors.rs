use noonoo_html::parse;
use noonoo_query::query_selector_all;

pub fn run() -> String {
    let doc = parse("<ul><li id=a>one<ul><li id=b>nested</li></ul></li><li id=c>two</li></ul>");
    let ids = |selector: &str| -> Vec<String> {
        query_selector_all(&doc, selector)
            .unwrap()
            .into_iter()
            .map(|id| doc.element(id).unwrap().id().unwrap_or("").to_owned())
            .collect()
    };
    format!(
        "li:has(ul)      -> {:?}\nli:not(:has(ul)) -> {:?}",
        ids("li:has(ul)"),
        ids("li:not(:has(ul))")
    )
}
