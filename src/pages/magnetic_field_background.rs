use crate::site::Doc;
use crate::ui::magnetic_field_background::MagneticFieldBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "magnetic-field-background",
    group: "Tech",
    title: "Magnetic Field Background",
    icon: crate::icons::IMAGE,
    summary: "The lines of force between two poles, drawn as fine curves that arc from one to the other, with light traveling along them.",
    intro: "Two poles sit in the box and circle each other slowly. Between and around them run the field's lines: arcs that leave one pole and return to the other, crowded where the field is strong. Light moves along every line from the first pole to the second. While the pointer is over the box, the first pole follows it. Use it behind a hero about physics, energy, attraction or connection. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/magnetic_field_background.rs",
    source: include_str!("../ui/magnetic_field_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::magnetic_field_background::MagneticFieldBackground;

view! {
    <MagneticFieldBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MagneticFieldBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Dense Field", "Fifty lines in sky blue."),
    ],
    demo_source: include_str!("magnetic_field_background.rs"),
    render,
    api: &[
        (
            "MagneticFieldBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The lines' color, any CSS color."),
                ("lines", "f64", "24.0", "How many lines leave a pole, from 4 to 64."),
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
    view! { <MagneticFieldBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <MagneticFieldBackground class="min-h-[26rem] w-full bg-slate-950" color="#38bdf8" lines=50.0 />
    }
}
// </tuned>
