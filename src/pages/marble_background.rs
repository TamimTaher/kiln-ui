use crate::site::Doc;
use crate::ui::marble_background::MarbleBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "marble-background",
    group: "Texture",
    title: "Marble Background",
    icon: crate::icons::IMAGE,
    summary: "Polished stone: a pale ground with dark veins that branch and fold, drifting too slowly to catch moving.",
    intro: "Marble's veins are layers that were folded while the stone was soft. The same is done here with noise: one field of noise bends the space another is read in, and thin lines are drawn where the result crosses certain values, so they wander, fork and pinch like the real thing. The ground is clouded slightly with the vein's color. It fills the box. Use it behind a card, a product shot or a luxury brand's hero. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/marble_background.rs",
    source: include_str!("../ui/marble_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::marble_background::MarbleBackground;

view! {
    <MarbleBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MarbleBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Nero", "Black stone with gold veins."),
    ],
    demo_source: include_str!("marble_background.rs"),
    render,
    api: &[
        (
            "MarbleBackground",
            &[
                ("color", "Option<String>", "#f5f5f4", "The stone's color, any CSS color."),
                ("vein", "Option<String>", "#57534e", "The veins' color."),
                ("scale", "f64", "1.0", "The size of the figure: higher is finer veining."),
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
    view! { <MarbleBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <MarbleBackground class="min-h-[26rem] w-full" color="#0c0a09" scale=1.4 vein="#d4a24e" />
    }
}
// </tuned>
