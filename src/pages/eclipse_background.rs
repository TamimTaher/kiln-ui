use crate::site::Doc;
use crate::ui::eclipse_background::EclipseBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "eclipse-background",
    group: "Space",
    title: "Eclipse Background",
    icon: crate::icons::IMAGE,
    summary: "A total eclipse: a black disc, a thin ring of fire, streamers of corona reaching out, and one bead of sun creeping round its edge.",
    intro: "A dark disc sits in the middle of the box. Around it the corona reaches out in uneven streamers that shift very slowly, a hairline of light traces the disc's edge, and a single bright bead, the last of the sun, travels around the rim. The whole figure leans a little with the pointer. Use it as a focal hero on a dark page, behind a launch date or a single word. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/eclipse_background.rs",
    source: include_str!("../ui/eclipse_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::eclipse_background::EclipseBackground;

view! {
    <EclipseBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </EclipseBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Blue Giant", "A cold corona that reaches twice as far around a smaller disc."),
    ],
    demo_source: include_str!("eclipse_background.rs"),
    render,
    api: &[
        (
            "EclipseBackground",
            &[
                ("color", "Option<String>", "#ffd9a0", "The corona's color, any CSS color."),
                ("size", "f64", "1.0", "The disc's size."),
                ("corona", "f64", "1.0", "How far the streamers reach."),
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
    view! { <EclipseBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <EclipseBackground class="min-h-[26rem] w-full bg-slate-950" color="#9cc9ff" corona=2.0 size=0.7 />
    }
}
// </tuned>
