use crate::site::Doc;
use crate::ui::portal_background::PortalBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "portal-background",
    group: "Light",
    title: "Portal Background",
    icon: crate::icons::IMAGE,
    summary: "A doorway of light: a bright ring with streaks spiraling into its dark middle and a glow spilling outside it.",
    intro: "The ring's rim is the brightest part. Inside it, arms of light wind toward the center, tighter the closer they get, and fade to nothing before they arrive; outside, the same arms spill a faint glow. The colors of your palette travel around the ring. `twist` sets how tightly the arms wind. Use it behind a centered headline, a game's title or a sign-in card that should feel like a way through. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/portal_background.rs",
    source: include_str!("../ui/portal_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::portal_background::PortalBackground;

view! {
    <PortalBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PortalBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Hellgate", "A larger ring in reds, wound tight."),
    ],
    demo_source: include_str!("portal_background.rs"),
    render,
    api: &[
        (
            "PortalBackground",
            &[
                ("colors", "Vec<&'static str>", "#22d3ee, #818cf8, #e879f9", "Two to eight CSS colors that travel around the ring."),
                ("size", "f64", "1.0", "How large the ring is."),
                ("twist", "f64", "1.0", "How tightly the arms wind toward the middle."),
                ("intensity", "f64", "1.0", "How strongly it shows over the surface."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene answers the pointer. Touch never moves it."),
                ("opacity", "f64", "1.0", "How strongly the scene shows over the surface, from 0 to 1."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("quality", "f64", "1.0", "Render scale, from 0.25 to 1, of the screen's pixels."),
                ("speed", "f64", "1.0", "Animation speed: 1 is normal, 0 holds the frame."),
                ("class", "String", "\"\"", "Extra classes for the root: give it a height, and a background of its own if you like."),
                ("children", "Option<Children>", "None", "What sits on top of the scene, in normal flow."),
            ],
        ),
    ],
};

demos!(hero, tuned);

// <hero>
fn hero() -> impl IntoView {
    view! { <PortalBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PortalBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#dc2626", "#f97316", "#fde047"] size=1.2 twist=2.5 />
    }
}
// </tuned>
