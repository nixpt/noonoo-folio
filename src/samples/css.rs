use noonoo_engine::Engine;

pub fn run() -> String {
    let engine = Engine::from_html(
        "<style>:root { --accent: #2a5db0 } h1 { color: var(--accent); font-size: calc(2 * 12px) }</style>\
         <h1>Title</h1>",
    );
    let styles = engine.compute_styles();
    let heading = engine.dom().get_elements_by_tag_name("h1")[0];
    let style = styles.get(heading).unwrap();
    format!("color: {:?}\nfont-size: {}px", style.color, style.font_size)
}
