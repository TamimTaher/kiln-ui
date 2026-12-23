use crate::site::Doc;
use crate::ui::crt_background::CrtBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "crt-background",
    group: "Tech",
    title: "Crt Background",
    icon: crate::icons::IMAGE,
    summary: "The face of an old tube screen: scanlines, a faint picture of drifting static, a bright band rolling down it and corners that fall away.",
    intro: "Everything a cathode-ray tube does to a picture, without the picture. The glass bulges, so the image bends at the edges and darkens in the corners. Scanlines run across it. The signal is soft static that drifts, with a little snow, and a brighter band rolls slowly down the screen as it does when a camera films one. All of it is in one phosphor color. Use it behind a retro hero, a terminal demo or a game page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/crt_background.rs",
    source: include_str!("../ui/crt_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::crt_background::CrtBackground;

view! {
    <CrtBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CrtBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The snow and the rolling band are low in contrast and slow; nothing flashes.",
    keys: &[],
    demos: &[
        ("tuned", "Amber Monitor", "Amber phosphor, wide scanlines and flatter glass."),
    ],
    demo_source: include_str!("crt_background.rs"),
    render,
    api: &[
        (
            "CrtBackground",
            &[
                ("color", "Option<String>", "#4ade80", "The phosphor's color, any CSS color."),
                ("pitch", "f64", "3.0", "The distance between scanlines, in pixels."),
                ("curve", "f64", "1.0", "How much the glass bulges."),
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
    view! { <CrtBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CrtBackground class="min-h-[26rem] w-full bg-slate-950" color="#fbbf24" curve=0.4 pitch=5.0 />
    }
}
// </tuned>
