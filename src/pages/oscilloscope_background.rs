use crate::site::Doc;
use crate::ui::oscilloscope_background::OscilloscopeBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "oscilloscope-background",
    group: "Tech",
    title: "Oscilloscope Background",
    icon: crate::icons::IMAGE,
    summary: "A glowing trace on a graticule: a waveform that keeps changing shape as a bright spot sweeps it from left to right.",
    intro: "The screen has the faint grid of a real oscilloscope, ten divisions by eight, with a heavier cross through the middle. On it is a single trace, the sum of two waves and a little noise, so its shape keeps evolving. The spot that draws it sweeps left to right; the trace is brightest just behind the spot and fades until the spot comes round again. Use it behind a hero about audio, signals, electronics or monitoring. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/oscilloscope_background.rs",
    source: include_str!("../ui/oscilloscope_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::oscilloscope_background::OscilloscopeBackground;

view! {
    <OscilloscopeBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </OscilloscopeBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Fast Signal", "Three times the frequency, in cyan."),
    ],
    demo_source: include_str!("oscilloscope_background.rs"),
    render,
    api: &[
        (
            "OscilloscopeBackground",
            &[
                ("color", "Option<String>", "#4ade80", "The trace's color, any CSS color."),
                ("frequency", "f64", "1.0", "How many waves fit across the screen."),
                ("amplitude", "f64", "1.0", "How tall the waves are."),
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
    view! { <OscilloscopeBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <OscilloscopeBackground class="min-h-[26rem] w-full bg-slate-950" amplitude=0.7 color="#22d3ee" frequency=3.0 />
    }
}
// </tuned>
