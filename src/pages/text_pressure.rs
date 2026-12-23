use crate::site::Doc;
use crate::ui::text_pressure::TextPressure;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "text-pressure",
    group: "Interactive",
    title: "Text Pressure",
    icon: crate::icons::NAV_PROSE,
    summary: "A word set edge to edge whose letters grow heavy and tall under the pointer, as if you were pressing on the type.",
    intro: "Text Pressure spreads a word across the full width of its container, light and even, and then lets the pointer lean on it. Letters near the pointer thicken toward black and rise a little, the ones furthest stay thin, and the weight follows the pointer along the word. It shows off what a variable font can do. Use it for a display headline, a title screen, a typeface's own specimen. Each letter's weight comes from how near the pointer is, written to it as a CSS variable; a font with a weight axis, like the one on this site, makes the change continuous. With reduced motion the weight changes without easing.",
    file: "src/ui/text_pressure.rs",
    source: include_str!("../ui/text_pressure.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::text_pressure::TextPressure;

view! { <TextPressure text=\"PRESSURE\" /> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the spread letters are hidden from them. The effect needs a pointer and carries no information.",
    keys: &[],
    demos: &[
        ("range", "Weights and Reach", "`min_weight` and `max_weight` are the font weights away from the pointer and right under it: 200 and 900 by default. `radius` is how far the pressure spreads; `stretch` is how much taller the pressed letters stand."),
    ],
    demo_source: include_str!("text_pressure.rs"),
    render,
    api: &[
        (
            "TextPressure",
            &[
                ("text", "String", "required", "The text."),
                ("min_weight", "u32", "200", "The font weight away from the pointer."),
                ("max_weight", "u32", "900", "The font weight right under the pointer."),
                ("radius", "f64", "180.0", "How far from the pointer letters respond, in pixels."),
                ("stretch", "f64", "0.25", "How much taller the letter under the pointer stands, as a fraction of its height."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, range);

// <hero>
fn hero() -> impl IntoView {
    view! { <TextPressure class="w-full max-w-xl text-7xl uppercase" text="Pressure" /> }
}
// </hero>

// <range>
fn range() -> impl IntoView {
    view! {
        <TextPressure class="w-full max-w-md text-5xl uppercase" max_weight=400 min_weight=900 radius=120.0 stretch=0.0 text="Lighten" />
    }
}
// </range>
