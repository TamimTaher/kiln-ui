use crate::site::Doc;
use crate::ui::sphere_background::SphereBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sphere-background",
    group: "Generative",
    title: "Sphere Background",
    icon: crate::icons::IMAGE,
    summary: "A wire globe turning in the middle of the box: lines of longitude and latitude, bright on the near side and faint on the far one.",
    intro: "The sphere is drawn by its grid alone. For every pixel inside its outline there are two points on it, one on the near side and one on the far; both are turned with the globe and checked against the lines of longitude and latitude, and the far side is drawn fainter so you can read which way it turns. It spins steadily and tips toward the pointer. Use it behind a hero about the web, global reach, networks or data. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/sphere_background.rs",
    source: include_str!("../ui/sphere_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::sphere_background::SphereBackground;

view! {
    <SphereBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SphereBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Fine Mesh", "A smaller globe with many lines, in emerald."),
    ],
    demo_source: include_str!("sphere_background.rs"),
    render,
    api: &[
        (
            "SphereBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The lines' color, any CSS color."),
                ("lines", "f64", "16.0", "How many lines of longitude there are, from 4 to 48."),
                ("size", "f64", "1.0", "How large the globe is."),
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
    view! { <SphereBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SphereBackground class="min-h-[26rem] w-full bg-slate-950" color="#34d399" lines=32.0 size=0.8 />
    }
}
// </tuned>
