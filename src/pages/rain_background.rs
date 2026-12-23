use crate::site::Doc;
use crate::ui::rain_background::RainBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "rain-background",
    group: "Weather",
    title: "Rain Background",
    icon: crate::icons::IMAGE,
    summary: "Rain falling on a slant in three depths: thin near streaks that streak past, and finer, slower ones behind them.",
    intro: "Each layer of rain is rows of thin streaks on lanes of their own, falling along one slant. A streak is brightest at its leading end and fades up its length; near layers are longer, faster and wider apart, far ones fine and slow, which is what gives the rain depth. Use it behind a moody hero, a weather card or a late-night page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/rain_background.rs",
    source: include_str!("../ui/rain_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::rain_background::RainBackground;

view! {
    <RainBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </RainBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Driving Rain", "Denser, longer streaks at a steep slant."),
    ],
    demo_source: include_str!("rain_background.rs"),
    render,
    api: &[
        (
            "RainBackground",
            &[
                ("color", "Option<String>", "#bfdbfe", "The rain's color, any CSS color."),
                ("slant", "f64", "12.0", "How far the rain leans from straight down, in degrees."),
                ("density", "f64", "1.0", "How close together the streaks fall."),
                ("length", "f64", "1.0", "How long the streaks are."),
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
    view! { <RainBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <RainBackground class="min-h-[26rem] w-full bg-slate-950" density=1.8 length=1.6 slant=32.0 />
    }
}
// </tuned>
