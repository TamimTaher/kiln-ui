use crate::site::Doc;
use crate::ui::variable_proximity::VariableProximity;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "variable-proximity",
    group: "Interactive",
    title: "Variable Proximity",
    icon: crate::icons::NAV_PROSE,
    summary: "Running text that thickens around the pointer: each letter's weight rises as the pointer nears and falls as it leaves.",
    intro: "Variable Proximity lets the pointer embolden what it's near. In a line or a paragraph of ordinary weight, the letters around the pointer swell toward bold, most right under it and less with distance, so a soft bulge of heavy type follows the pointer through the words. Use it for body-size text in a hero, a navigation row, or a quote that should respond to being read. For a display word that fills its container, use Text Pressure. Each letter's weight comes from how near the pointer is, written to it as a CSS variable; it needs a variable font with a weight axis to move smoothly. With reduced motion the weight changes without easing.",
    file: "src/ui/variable_proximity.rs",
    source: include_str!("../ui/variable_proximity.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::variable_proximity::VariableProximity;

view! { <p><VariableProximity text=\"Hover along this sentence and the letters lean in.\" /></p> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the reacting letters are hidden from them. The effect needs a pointer and carries no information.",
    keys: &[],
    demos: &[
        ("range", "Weights and Reach", "`from_weight` is the weight at rest and `to_weight` the weight under the pointer: 300 and 900 by default. Swap them and the text thins where you point. `radius` is how far the change reaches."),
    ],
    demo_source: include_str!("variable_proximity.rs"),
    render,
    api: &[
        (
            "VariableProximity",
            &[
                ("text", "String", "required", "The text."),
                ("from_weight", "u32", "300", "The font weight away from the pointer."),
                ("to_weight", "u32", "900", "The font weight right under the pointer."),
                ("radius", "f64", "100.0", "How far from the pointer letters respond, in pixels."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, range);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-lg text-center text-3xl leading-snug">
            <VariableProximity text="Run your pointer along these words and feel the weight follow you." />
        </p>
    }
}
// </hero>

// <range>
fn range() -> impl IntoView {
    view! {
        <p class="text-2xl">
            <VariableProximity from_weight=800 radius=140.0 text="Heavy until you look closely" to_weight=200 />
        </p>
    }
}
// </range>
