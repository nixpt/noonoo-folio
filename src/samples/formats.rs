pub fn run() -> String {
    let json = noonoo_json::Json::parse(r#"{"name": "folio", "chapters": [1, 2]}"#).unwrap();
    let toml = noonoo_toml::to_json("title = \"Folio\"\n[book]\npages = 5").unwrap();
    let ini = noonoo_ini::to_json("[book]\ntitle = Folio");
    let csv = noonoo_csv::parse_csv("a,b\n1,\"x,y\"");
    let caison = noonoo_caison::Document::parse("port: 8080")
        .unwrap()
        .to_json()
        .unwrap();
    let markdown = noonoo_markdown::markdown_to_html("# Hi\n\nSome *text*.");
    let xml = noonoo_xml::parse("<a><b/></a>").unwrap();
    format!(
        "json:     {json}\ntoml:     {toml}\nini:      {ini}\ncsv:      {csv:?}\ncaison:   {caison}\nmarkdown: {}\nxml:      {} nodes",
        markdown.trim().replace('\n', ""),
        xml.tree().len()
    )
}
