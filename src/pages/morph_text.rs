use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::morph_text::{MorphText, SwappingText};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "morph-text",
    group: "Cycling",
    title: "Morph Text",
    icon: crate::icons::NAV_PROSE,
    summary: "One word melts into the next: the letters blur together, pool like ink and resolve into the new word.",
    intro: "Morph Text changes one word into another without either leaving: the old word softens while the new one sharpens in the same place, and for a moment the two fuse into a single shape. Use it for a short word or two in a big size, where the fused shapes can be seen. The melt is a blur on both words under an SVG filter that hardens the blurred edges, switched on only while a change is under way so the text is crisp at rest. With reduced motion the words swap in place.",
    file: "src/ui/morph_text.rs",
    source: include_str!("../ui/morph_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::morph_text::MorphText;

view! { <MorphText texts=vec![\"Design\", \"Build\", \"Ship\"] /> }",
    a11y: "Screen readers read every word once, as a list, from a visually hidden copy; the morphing words are hidden from them.",
    keys: &[],
    demos: &[
        ("letters", "Shared letters", "Change the word to see shared letters glide to their next positions."),
        ("swapping", "Swap changed letters", "Letters that stay in the same position hold still while the others swap."),
        ("pace", "Pace", "`duration` is how long each word stays, 2400 ms by default, and `morph` how long the melt takes, 900 ms. A long melt lingers on the in-between shapes."),
    ],
    demo_source: include_str!("morph_text.rs"),
    render,
    api: &[
        ("SwappingText", &[
            ("text", "Signal<String>", "required", "The new text to display."),
            ("reflow", "bool", "false", "Matches letters in order and moves them across fixed-width slots."),
            ("down", "bool", "false", "Reverses the vertical direction of swapped letters."),
            ("stagger", "u32", "40", "Milliseconds between changed positions."),
        ]),
        (
            "MorphText",
            &[
                ("texts", "Vec<&'static str>", "required", "The words, shown in turn from the first."),
                ("duration", "u32", "2400", "How long each word stays, in milliseconds."),
                ("morph", "u32", "900", "How long the melt from one word to the next takes, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, letters, swapping, pace);

// <letters>
fn letters() -> impl IntoView {
    let text = RwSignal::new("FORM".to_string());
    view! {
        <div class="grid justify-items-center gap-4">
            <SwappingText reflow=true text=text class="text-4xl font-semibold" />
            <Button variant=Variant::Outline on:click=move |_| text.update(|t| *t = if t == "FORM" { "REFORM" } else { "FORM" }.into())>"Change word"</Button>
        </div>
    }
}
// </letters>

// <swapping>
fn swapping() -> impl IntoView {
    let text = RwSignal::new("PREVIEW 01".to_string());
    view! {
        <div class="grid justify-items-center gap-4">
            <SwappingText text=text class="text-2xl font-mono font-semibold" />
            <Button variant=Variant::Outline on:click=move |_| text.update(|t| *t = if t.ends_with("01") { "PREVIEW 02" } else { "PREVIEW 01" }.into())>"Swap version"</Button>
        </div>
    }
}
// </swapping>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-6xl font-bold tracking-tight">
            <MorphText texts=vec!["Design", "Build", "Ship"] />
        </p>
    }
}
// </hero>

// <pace>
fn pace() -> impl IntoView {
    view! {
        <p class="text-4xl font-bold tracking-tight">
            <MorphText duration=3200 morph=1800 texts=vec!["Day", "Night"] />
        </p>
    }
}
// </pace>
