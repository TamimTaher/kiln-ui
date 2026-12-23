use crate::site::Doc;
use crate::ui::constellation_background::ConstellationBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "constellation-background",
    group: "Particles",
    title: "Constellation Background",
    icon: crate::icons::IMAGE,
    summary: "Drifting points joined by fine lines wherever two come near, a web that keeps redrawing itself, with the pointer as one more point.",
    intro: "Points wander slowly, one to a cell of an unseen grid. Whenever two are close enough, a hairline joins them, strongest when they are nearest and gone as they part, so the figure is never the same twice. The pointer is a point as well and gathers lines to the ones around it. Use it behind a hero about networks, graphs, teams or data. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/constellation_background.rs",
    source: include_str!("../ui/constellation_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::constellation_background::ConstellationBackground;

view! {
    <ConstellationBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ConstellationBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Dense Web", "More points, joined from further away, in sky blue."),
    ],
    demo_source: include_str!("constellation_background.rs"),
    render,
    api: &[
        (
            "ConstellationBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The points' and lines' color, any CSS color."),
                ("count", "f64", "1.0", "How many points there are: 2 packs twice as many in."),
                ("reach", "f64", "0.95", "How near two points must be to be joined, in cells, up to 1.3."),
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
    view! { <ConstellationBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <ConstellationBackground class="min-h-[26rem] w-full" color="#38bdf8" count=2.0 reach=1.25 />
    }
}
// </tuned>
