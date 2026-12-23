use crate::site::Doc;
use crate::ui::facets_background::FacetsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "facets-background",
    group: "Generative",
    title: "Facets Background",
    icon: crate::icons::IMAGE,
    summary: "A sheet of flat triangles, each lit by how it tilts, shifting slowly like a cut gem turned in the light.",
    intro: "The box is covered by a mesh of triangles whose corners sit at different heights, and the heights drift. Every triangle is flat, so it has one tilt and one shade: those facing the light take the bright end of your palette and those facing away the dark end. As the heights change, the light seems to move across the facets. The light itself follows the pointer. Use it as a full background behind a hero, a card or a pricing section. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/facets_background.rs",
    source: include_str!("../ui/facets_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::facets_background::FacetsBackground;

view! {
    <FacetsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </FacetsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Rose Quartz", "Smaller facets in pinks."),
    ],
    demo_source: include_str!("facets_background.rs"),
    render,
    api: &[
        (
            "FacetsBackground",
            &[
                ("colors", "Vec<&'static str>", "#1e1b4b, #4338ca, #818cf8, #e0e7ff", "Two to eight CSS colors, from facets in shade to facets in light."),
                ("size", "f64", "90.0", "The width of a triangle, in pixels."),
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
    view! { <FacetsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <FacetsBackground class="min-h-[26rem] w-full" colors=vec!["#831843", "#db2777", "#f9a8d4", "#fdf2f8"] size=50.0 />
    }
}
// </tuned>
