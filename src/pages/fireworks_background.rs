use crate::site::Doc;
use crate::ui::fireworks_background::{FireworksBackground, FireworksCircle};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "fireworks-background",
    group: "Particles",
    title: "Fireworks Background",
    icon: crate::icons::IMAGE,
    summary: "Shells climb from the bottom of the box and break into rings of sparks that spread, sink and fade, and a press fires one of your own.",
    intro: "Four launchers take turns. A shell rises on a thin trail, breaks with a flash, and throws out a ring of sparks that fly, slow, sink under their own weight and twinkle out, each burst in one of your colors and somewhere new. Press anywhere and a burst goes off under the pointer. Use it for a celebration: a milestone, a new year, a completed purchase. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/fireworks_background.rs",
    source: include_str!("../ui/fireworks_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::fireworks_background::FireworksBackground;

view! {
    <FireworksBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FireworksBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. A burst opens with a short flash; at the default frequency there is well under one a second.",
    keys: &[],
    demos: &[
        ("fireworks_circle", "Fireworks Circle", "Adjustable rockets launch toward the press point and open into circles of sparks."),
        ("tuned", "Finale", "Shells twice as often and larger, in gold and white."),
    ],
    demo_source: include_str!("fireworks_background.rs"),
    render,
    api: &[
        (
            "FireworksBackground",
            &[
                ("colors", "Vec<&'static str>", "#f43f5e, #fbbf24, #34d399, #60a5fa, #c084fc", "Two to eight CSS colors the bursts take."),
                ("circle", "Option<FireworksCircle>", "None", "Opts into circular bursts with min and max ranges for rocket and particle speed and size."),
                ("frequency", "f64", "1.0", "How often shells go up: 2 is twice as often."),
                ("size", "f64", "1.0", "How large a burst grows."),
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

demos!(hero, tuned, fireworks_circle);

// <hero>
fn hero() -> impl IntoView {
    view! { <FireworksBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FireworksBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#fde68a", "#fbbf24", "#ffffff"] frequency=2.2 size=1.4 />
    }
}
// </tuned>

// <fireworks_circle>
fn fireworks_circle() -> impl IntoView {
    view! { <FireworksBackground class="min-h-72 w-full" colors=vec!["var(--foreground)"] circle=FireworksCircle { rocket_size: [7.0; 2], rocket_speed: [7.0; 2], particle_size: [7.0; 2], particle_speed: [7.0; 2] } quality=0.75 /> }
}
// </fireworks_circle>
