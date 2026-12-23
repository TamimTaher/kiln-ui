use crate::site::Doc;
use crate::ui::elastic_text::ElasticText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "elastic-text",
    group: "Interactive",
    title: "Elastic Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that stretch tall toward the pointer and spring back with a wobble when it moves on.",
    intro: "Elastic Text makes a line feel like rubber. As the pointer passes, the letters under it stretch upward from the baseline, tallest right at the pointer and less so to each side; when it leaves, they snap back and overshoot once or twice before they rest. Use it for a playful headline or a logo that should want to be touched. Each letter's height comes from how near the pointer is, written to it as a CSS variable, and a springy CSS transition does the rest. With reduced motion the letters still stretch, without the wobble.",
    file: "src/ui/elastic_text.rs",
    source: include_str!("../ui/elastic_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::elastic_text::ElasticText;

view! { <h2><ElasticText text=\"Come closer\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The effect needs a pointer and carries no information, so nothing is lost on a touch screen or a keyboard.",
    keys: &[],
    demos: &[
        ("tune", "Stretch and Reach", "`stretch` is how much taller a letter gets right under the pointer, as a fraction of its height: 0.7 by default. `radius` is how far the pull reaches."),
    ],
    demo_source: include_str!("elastic_text.rs"),
    render,
    api: &[
        (
            "ElasticText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "90.0", "How far from the pointer letters respond, in pixels."),
                ("stretch", "f64", "0.7", "How much taller a letter gets right under the pointer, as a fraction of its height."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <ElasticText text="STRETCH" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-4xl font-extrabold">
            <ElasticText radius=220.0 stretch=0.35 text="A wide, gentle swell" />
            <ElasticText radius=45.0 stretch=1.6 text="One letter at a time" />
        </div>
    }
}
// </tune>
