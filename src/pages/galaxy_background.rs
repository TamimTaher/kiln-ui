use crate::site::Doc;
use crate::ui::galaxy_background::GalaxyBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "galaxy-background",
    group: "Space",
    title: "Galaxy Background",
    icon: crate::icons::IMAGE,
    summary: "A spiral galaxy seen at a tilt: arms of gas and stars winding out from a bright core, turning almost too slowly to see.",
    intro: "A disc of light is squashed as if seen from an angle. Its arms follow a logarithmic spiral, mottled by dust, and a fine grid of stars is lit more densely along them than between; the core is a small hot point. It turns very slowly and leans with the pointer. Use it behind a hero that wants scale: a platform, a network, a big number. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/galaxy_background.rs",
    source: include_str!("../ui/galaxy_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::galaxy_background::GalaxyBackground;

view! {
    <GalaxyBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </GalaxyBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Face On", "Four arms, seen from straight above."),
    ],
    demo_source: include_str!("galaxy_background.rs"),
    render,
    api: &[
        (
            "GalaxyBackground",
            &[
                ("colors", "Vec<&'static str>", "#fff3c4, #f0abfc, #818cf8, #1e3a8a", "Two to eight CSS colors, from the core out to the rim."),
                ("arms", "f64", "2.0", "How many arms the spiral has."),
                ("tilt", "f64", "0.55", "How far the disc is tilted away, from 0 (face on) to 1."),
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
    view! { <GalaxyBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <GalaxyBackground class="min-h-[26rem] w-full bg-slate-950" arms=4.0 tilt=0.0 />
    }
}
// </tuned>
