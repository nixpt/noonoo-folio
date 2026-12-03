use noonoo_engine::Engine;
use noonoo_geometry::Size;
use noonoo_text::MetricShaper;

pub fn run() -> String {
    let engine = Engine::from_html("<h1>Hello</h1><p>One <b>bold</b> word.</p>");
    let layout = engine.layout(Size::new(320.0, 200.0), &MetricShaper);
    let heading = engine.dom().get_elements_by_tag_name("h1")[0];
    let rect = layout.bounding_client_rect(heading).unwrap();
    format!(
        "h1 box: x={} y={} width={} height={}",
        rect.x, rect.y, rect.width, rect.height
    )
}
