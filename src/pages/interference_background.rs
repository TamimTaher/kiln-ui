use crate::site::Doc;
use crate::ui::interference_background::InterferenceBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "interference-background",
    group: "Generative",
    title: "Interference Background",
    icon: crate::icons::IMAGE,
    summary: "Rings spreading from a few moving points and crossing: bright where two crests meet, dark where a crest meets a trough.",
    intro: "Each point sends out even rings, like a pin tapping still water. Where the rings of two points cross they add up or cancel, and the result is a pattern of bright and dark fringes that neither set of rings has on its own. The points wander slowly, so the fringes keep sweeping and reshaping. While the pointer is over the box, one of the points follows it. Use it behind a hero about waves, sound, optics or physics. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/interference_background.rs",
    source: include_str!("../ui/interference_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::interference_background::InterferenceBackground;

view! {
    <InterferenceBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </InterferenceBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Two Slits", "Two points with short waves, in cyan."),
    ],
    demo_source: include_str!("interference_background.rs"),
    render,
    api: &[
        (
            "InterferenceBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The color of the bright fringes, any CSS color."),
                ("sources", "f64", "3.0", "How many points send out rings, from 2 to 6."),
                ("wavelength", "f64", "36.0", "The distance from one ring to the next, in pixels."),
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
    view! { <InterferenceBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <InterferenceBackground class="min-h-[26rem] w-full bg-slate-950" color="#22d3ee" sources=2.0 wavelength=18.0 />
    }
}
// </tuned>
