use crate::site::Doc;
use crate::ui::paths_background::PathsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "paths-background",
    group: "Waves",
    title: "Paths Background",
    icon: crate::icons::IMAGE,
    summary: "A bundle of hairlines that fans out across the box, each drawing itself from one side to the other, resting, and letting go.",
    intro: "Twenty-odd fine curves leave one edge of the box close together and spread as they cross it, each bending a little its own way. Faintly, they are always there; brightly, each one draws itself along its length, holds, and then releases from where it began, on a beat of its own, so light is always travelling somewhere along the bundle. Use it behind a hero about flow, routing or growth. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/paths_background.rs",
    source: include_str!("../ui/paths_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::paths_background::PathsBackground;

view! {
    <PathsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PathsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Narrow Bundle", "Twelve emerald curves kept close together."),
    ],
    demo_source: include_str!("paths_background.rs"),
    render,
    api: &[
        (
            "PathsBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The lines' color, any CSS color."),
                ("count", "f64", "22.0", "How many curves there are, up to 28."),
                ("spread", "f64", "1.0", "How far the bundle opens across the box."),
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
    view! { <PathsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PathsBackground class="min-h-[26rem] w-full" color="#34d399" count=12.0 spread=0.45 />
    }
}
// </tuned>
