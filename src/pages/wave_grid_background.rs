use crate::site::Doc;
use crate::ui::wave_grid_background::WaveGridBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "wave-grid-background",
    group: "Waves",
    title: "Wave Grid Background",
    icon: crate::icons::IMAGE,
    summary: "A field of dots laid out like a tilted sheet, lifted and dropped by waves that travel through it, with a swell under the pointer.",
    intro: "Dots stand in rows squashed as if the grid were lying back at an angle. Two waves cross it, and each dot rises and falls with the water under it, growing and brightening at the crest and shrinking in the trough, so you read the surface from the dots alone. The pointer raises a swell where it rests. Use it behind a hero about data, sound or anything measured. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/wave_grid_background.rs",
    source: include_str!("../ui/wave_grid_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::wave_grid_background::WaveGridBackground;

view! {
    <WaveGridBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </WaveGridBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Fine Mesh", "A tighter grid in violet with a gentler wave."),
    ],
    demo_source: include_str!("wave_grid_background.rs"),
    render,
    api: &[
        (
            "WaveGridBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The dots' color, any CSS color."),
                ("spacing", "f64", "26.0", "The distance between two dots, in pixels."),
                ("amplitude", "f64", "1.0", "How high the waves lift the dots, up to 1."),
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
    view! { <WaveGridBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <WaveGridBackground class="min-h-[26rem] w-full" amplitude=0.6 color="#a78bfa" spacing=16.0 />
    }
}
// </tuned>
