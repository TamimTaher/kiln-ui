use crate::site::Doc;
use crate::ui::gravity_text::GravityText;
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gravity-text",
    group: "Motion",
    title: "Gravity Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Letters dropped from above: they fall, hit the line, bounce a few times and come to rest, each on its own timing.",
    intro: "Gravity Text drops a word onto the page. The letters fall from well above the line, tumbling a little, speed up as they come, hit, bounce, bounce lower, and settle; they don't all let go at once, so the word lands in a clatter. Press it and it drops again. Use it for a headline with weight, a game's title, a result that should land. One CSS keyframe animation with a falling curve and three smaller bounces runs on every letter; when each lets go is worked out from its place so they scatter without being random. With reduced motion the word is simply there.",
    file: "src/ui/gravity_text.rs",
    source: include_str!("../ui/gravity_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::gravity_text::GravityText;

view! { <h1><GravityText text=\"Drop it\" /></h1> }",
    a11y: "Screen readers read the text once as plain text from a visually hidden copy; the falling letters are hidden from them. Pressing it only replays the drop.",
    keys: &[],
    demos: &[
        ("tune", "Height and Time", "`height` is how far above the line the letters start, in ems, 5 by default, and `duration` how long one letter takes to fall and settle. Press either to drop it again."),
    ],
    demo_source: include_str!("gravity_text.rs"),
    render,
    api: &[
        (
            "GravityText",
            &[
                ("text", "String", "required", "The text."),
                ("height", "f64", "5.0", "How far above the line the letters start, in ems."),
                ("duration", "Option<u32>", "1400", "How long one letter takes to fall and settle, in milliseconds."),
                ("trigger", "Trigger", "View", "When it drops: on Mount, or once it scrolls into View."),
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
            <GravityText text="GRAVITY" />
        </p>
    }
}
// </hero>

// <tune>
fn tune() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-3xl font-extrabold">
            <GravityText duration=2400u32 height=9.0 text="From a great height" trigger=Trigger::Mount />
            <GravityText duration=800u32 height=1.5 text="A short hop" trigger=Trigger::Mount />
        </div>
    }
}
// </tune>
