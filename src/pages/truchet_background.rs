use crate::site::Doc;
use crate::ui::truchet_background::TruchetBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "truchet-background",
    group: "Grids",
    title: "Truchet Background",
    icon: crate::icons::IMAGE,
    summary: "Square tiles, each carrying two quarter-circle arcs, laid at random so the arcs join into loops and wandering paths.",
    intro: "Every tile has the same drawing on it: two arcs, each joining the middles of two neighboring sides. Turn a tile a quarter and the arcs join the other pair. Laid at random, the arcs always meet their neighbors' and run on as loops and long meanders, a pattern first described by Sébastien Truchet in 1704. Here some tiles turn over now and then, rerouting the paths around them, and the palette drifts slowly across. Use it as a quiet texture behind a section or card. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/truchet_background.rs",
    source: include_str!("../ui/truchet_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::truchet_background::TruchetBackground;

view! {
    <TruchetBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </TruchetBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Bold Loops", "Large tiles with heavy arcs in rose and amber."),
    ],
    demo_source: include_str!("truchet_background.rs"),
    render,
    api: &[
        (
            "TruchetBackground",
            &[
                ("colors", "Vec<&'static str>", "#6366f1, #22d3ee", "Two to eight CSS colors that drift across the pattern."),
                ("size", "f64", "40.0", "The width of a tile, in pixels."),
                ("thickness", "f64", "2.0", "How thick the arcs are, in pixels."),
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
    view! { <TruchetBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <TruchetBackground class="min-h-[26rem] w-full" colors=vec!["#f43f5e", "#f59e0b"] size=72.0 thickness=8.0 />
    }
}
// </tuned>
