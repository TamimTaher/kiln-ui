use crate::site::Doc;
use crate::ui::circles_background::CirclesBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "circles-background",
    group: "Light",
    title: "Circles Background",
    icon: crate::icons::IMAGE,
    summary: "Fine concentric rings around the middle of the box, widening slowly, with a brightness that travels out from ring to ring.",
    intro: "Thin rings sit one inside another around the center and creep outward, a new one always opening in the middle. A wave of brightness passes from each ring to the next, so the set seems to breathe, and the rings fade toward the corners. Rings near the pointer light up. Use it behind a centered headline, a logo or a call to action that should feel like the source of something. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/circles_background.rs",
    source: include_str!("../ui/circles_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::circles_background::CirclesBackground;

view! {
    <CirclesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CirclesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Tight Rings", "Closer, thicker rings in cyan."),
    ],
    demo_source: include_str!("circles_background.rs"),
    render,
    api: &[
        (
            "CirclesBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The rings' color, any CSS color."),
                ("spacing", "f64", "56.0", "The gap between rings, in pixels."),
                ("thickness", "f64", "1.0", "How thick each ring is, in pixels."),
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
    view! { <CirclesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CirclesBackground class="min-h-[26rem] w-full bg-slate-950" color="#22d3ee" spacing=28.0 thickness=2.0 />
    }
}
// </tuned>
