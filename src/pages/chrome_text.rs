use crate::site::Doc;
use crate::ui::chrome_text::{ChromeText, Metal};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "chrome-text",
    group: "Decorative",
    title: "Chrome Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Lettering in polished metal: a bright sky above a hard horizon line, and a glint that crosses it now and then.",
    intro: "Chrome Text sets a word in chrome the way a car badge or an eighties film title would: each letter reflects a pale sky down to a dark horizon and bright ground below it, and every few seconds a glint runs across. Silver is the default; gold and copper are a prop away. Use it for a wordmark, a tier name, or a headline that should feel like an object. The metal is a gradient clipped to the letters with the glint as a second layer moved by a CSS keyframe animation. With reduced motion the glint rests.",
    file: "src/ui/chrome_text.rs",
    source: include_str!("../ui/chrome_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::chrome_text::{ChromeText, Metal};

view! { <h1><ChromeText text=\"Turbo\" /></h1> }",
    a11y: "The text is real text and reads as usual. In forced-colors mode the metal is dropped and the text takes the system's color. Metal has light and dark bands in every letter: use it large, where the shapes stay readable.",
    keys: &[],
    demos: &[
        ("metal", "Metal", "`metal` picks the alloy: Silver, the default, Gold or Copper. `glint` false leaves the passing light out."),
    ],
    demo_source: include_str!("chrome_text.rs"),
    render,
    api: &[
        (
            "ChromeText",
            &[
                ("text", "String", "required", "The text."),
                ("metal", "Metal", "Silver", "The alloy: Silver, Gold or Copper."),
                ("glint", "bool", "true", "Whether a glint crosses the letters now and then."),
                ("duration", "Option<u32>", "4500", "The time from one glint to the next, in milliseconds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, metal);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-7xl font-black italic tracking-tight">
            <ChromeText text="TURBO" />
        </p>
    }
}
// </hero>

// <metal>
fn metal() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-8 text-4xl font-extrabold">
            <ChromeText metal=Metal::Gold text="Gold" />
            <ChromeText glint=false metal=Metal::Copper text="Copper" />
        </div>
    }
}
// </metal>
