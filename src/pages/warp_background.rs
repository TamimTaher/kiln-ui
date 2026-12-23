use crate::site::Doc;
use crate::ui::warp_background::WarpBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "warp-background",
    group: "Tech",
    title: "Warp Background",
    icon: crate::icons::IMAGE,
    summary: "Stars stretched into streaks that fly out from the middle of the box, as space looks at a speed it has no business being crossed at.",
    intro: "Every streak starts as a point near the middle and races outward, faster and longer the further it gets, then starts again. There are three layers of them at different speeds, so some seem nearer than others, and each takes a color from your palette. The middle shifts with the pointer, as if you steered. `stretch` sets how long the streaks are. Use it behind a hero about speed, launches or science fiction. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/warp_background.rs",
    source: include_str!("../ui/warp_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::warp_background::WarpBackground;

view! {
    <WarpBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </WarpBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Jump", "Long, crowded streaks in cyan and white."),
    ],
    demo_source: include_str!("warp_background.rs"),
    render,
    api: &[
        (
            "WarpBackground",
            &[
                ("colors", "Vec<&'static str>", "#ffffff, #93c5fd, #c4b5fd", "Two to eight CSS colors the streaks pick from."),
                ("density", "f64", "1.0", "How many streaks there are."),
                ("stretch", "f64", "1.0", "How long the streaks are."),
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
    view! { <WarpBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <WarpBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#22d3ee", "#ffffff"] density=2.0 stretch=1.8 />
    }
}
// </tuned>
