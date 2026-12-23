use crate::site::Doc;
use crate::ui::neon_text::NeonText;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "neon-text",
    group: "Decorative",
    title: "Neon Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A neon tube sign: a hot core, a wide colored glow that breathes, and a switch that stutters it on.",
    intro: "Neon Text bends a word into a glass tube and lights it. The letters have a bright core, a tight halo and a wide soft glow in your color, and the glow swells and settles slowly, as gas tubes do. Switch it off and the tube goes grey and dark; switch it on and it catches in a couple of stutters before it holds. Use it on a dark surface, for a bar's name, an on-air light, an open sign. For letters that each misbehave on their own, use Flickering Text. The light is layered text shadows; the breathing and the start-up are CSS keyframes. With reduced motion the sign is simply on or off.",
    file: "src/ui/neon_text.rs",
    source: include_str!("../ui/neon_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::neon_text::NeonText;

view! { <h2><NeonText text=\"Open\" /></h2> }",
    a11y: "The text is real text and reads as usual, lit or not. On a light page the core is the color itself, not white, so the word keeps its contrast; the glow is at its best on a dark one. On and off is visual: say the state in words where it matters.",
    keys: &[],
    demos: &[
        ("switch", "On and Off", "`lit` takes a signal: turn it off and the tube goes dark; turn it on and it stutters alight. `color` is the gas, any CSS color, and `pulse` false holds the glow steady."),
    ],
    demo_source: include_str!("neon_text.rs"),
    render,
    api: &[
        (
            "NeonText",
            &[
                ("text", "String", "required", "The text."),
                ("color", "Option<String>", "a hot pink", "The gas's color, any CSS color."),
                ("lit", "Signal<bool>", "true", "Whether the tube is lit."),
                ("pulse", "bool", "true", "Whether the glow breathes."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, switch);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="rounded-xl bg-neutral-950 px-12 py-10">
            <p class="text-6xl font-semibold tracking-wide">
                <NeonText text="Open 24h" />
            </p>
        </div>
    }
}
// </hero>

// <switch>
fn switch() -> impl IntoView {
    let lit = RwSignal::new(true);
    view! {
        <div class="flex flex-col items-center gap-5 rounded-xl bg-neutral-950 px-12 py-8">
            <p class="text-5xl font-semibold tracking-wide">
                <NeonText color="oklch(0.8 0.16 200)" lit=lit pulse=false text="ON AIR" />
            </p>
            <label class="flex items-center gap-3 text-sm text-neutral-300">
                <Switch checked=lit on_checked_change=move |now| lit.set(now) />
                "Power"
            </label>
        </div>
    }
}
// </switch>
