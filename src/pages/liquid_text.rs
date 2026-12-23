use crate::site::Doc;
use crate::ui::liquid_text::LiquidText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "liquid-text",
    group: "Interactive",
    title: "Liquid Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters that swell and lean away as the pointer moves through them, settling slowly, like something floating.",
    intro: "Liquid Text behaves as if the line were lying on water. The pointer pushes a soft bulge through it: letters rise and grow a little as it nears, lean away from it on either side, and take their time coming back to rest, so a quick pass leaves a wake behind it. Use it for a calm, tactile headline. Each letter's lift, size and lean come from how near the pointer is and which side it's on, written to the letter as CSS variables; a slow transition gives the water its weight. With reduced motion the letters respond without the slow settle.",
    file: "src/ui/liquid_text.rs",
    source: include_str!("../ui/liquid_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::liquid_text::LiquidText;

view! { <h2><LiquidText text=\"Come closer\" /></h2> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the moving letters are hidden from them. The effect needs a pointer and carries no information, so nothing is lost on a touch screen or a keyboard.",
    keys: &[],
    demos: &[
        ("tune", "Rise", "`rise` is how far a letter lifts right under the pointer, in ems, 0.28 by default; a negative rise presses the letters down instead. `radius` is how wide the bulge is."),
    ],
    demo_source: include_str!("liquid_text.rs"),
    render,
    api: &[
        (
            "LiquidText",
            &[
                ("text", "String", "required", "The text."),
                ("radius", "f64", "90.0", "How far from the pointer letters respond, in pixels."),
                ("rise", "f64", "0.28", "How far a letter lifts right under the pointer, in ems; negative presses it down."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tune);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-bold tracking-tight">
            <LiquidText text="Still water" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-6 text-4xl font-semibold">
            <LiquidText radius=160.0 rise=0.5 text="A long, tall swell" />
            <LiquidText rise={-0.2} text="Pressed under the surface" />
        </div>
    }
}
// </tune>
