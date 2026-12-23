use crate::site::Doc;
use crate::ui::xray_text::XrayText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "xray-text",
    group: "Interactive",
    title: "Xray Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A lens that follows the pointer over a word and shows what's underneath: the same letters inverted, or a different word entirely.",
    intro: "Xray Text puts a round lens under the pointer. Outside it the word is as you set it; inside, the colors flip, light on dark, and if you've given it a second text the lens shows that instead, so one word can hide another: the price behind Sale, the answer behind the question. The lens opens as the pointer arrives and closes as it leaves. Use it for a teaser, a pun, a before and after. The second layer sits exactly over the first and is clipped to a circle at the pointer's place. With reduced motion the lens appears without growing.",
    file: "src/ui/xray_text.rs",
    source: include_str!("../ui/xray_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::xray_text::XrayText;

view! { <h2><XrayText reveal=\"Hello\" text=\"World\" /></h2> }",
    a11y: "Screen readers read the visible text and then the hidden one, from a visually hidden copy, so the secret is never pointer-only for them. On touch screens the lens doesn't open: don't hide anything people need there.",
    keys: &[],
    demos: &[
        ("invert", "Just the Lens", "Without `reveal` the lens shows the same text with its colors flipped. `radius` is the lens's size in ems, 1.6 by default."),
    ],
    demo_source: include_str!("xray_text.rs"),
    render,
    api: &[
        (
            "XrayText",
            &[
                ("text", "String", "required", "The text."),
                ("reveal", "Option<String>", "the text", "What the lens shows instead of the text."),
                ("radius", "f64", "1.6", "The lens's radius, in ems."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, invert);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black tracking-tight">
            <XrayText reveal="INSIDE" text="OUTSIDE" />
        </p>
    }
}
// </hero>

// <invert>
fn invert() -> impl IntoView {
    view! {
        <p class="text-4xl font-extrabold">
            <XrayText radius=3.0 text="Seen from both sides" />
        </p>
    }
}
// </invert>
