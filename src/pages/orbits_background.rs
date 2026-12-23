use crate::site::Doc;
use crate::ui::orbits_background::OrbitsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "orbits-background",
    group: "Space",
    title: "Orbits Background",
    icon: crate::icons::IMAGE,
    summary: "A small solar system: hairline orbits around a warm star, each with a planet that leaves a fading arc behind it.",
    intro: "Orbits are drawn as thin ellipses around a star in the middle, tilted as if seen from above and to one side. Each carries one planet, a small point of colored light, and the part of the orbit just behind the planet is brighter, like a trail. Inner planets go round faster than outer ones. Use it for a platform diagram of a hero, a section about ecosystems or integrations, or a loading state with patience. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/orbits_background.rs",
    source: include_str!("../ui/orbits_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::orbits_background::OrbitsBackground;

view! {
    <OrbitsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </OrbitsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Seen From Above", "Eight orbits with no tilt: circles."),
    ],
    demo_source: include_str!("orbits_background.rs"),
    render,
    api: &[
        (
            "OrbitsBackground",
            &[
                ("colors", "Vec<&'static str>", "#fbbf24, #34d399, #60a5fa, #f472b6, #a78bfa", "Two to eight CSS colors, one for each planet in turn."),
                ("count", "f64", "5.0", "How many orbits there are, from 1 to 8."),
                ("tilt", "f64", "0.6", "How far the system is tilted away, from 0 (seen from above) to 1."),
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
    view! { <OrbitsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <OrbitsBackground class="min-h-[26rem] w-full" count=8.0 tilt=0.0 />
    }
}
// </tuned>
