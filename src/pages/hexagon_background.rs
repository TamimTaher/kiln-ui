use crate::site::Doc;
use crate::ui::hexagon_background::{HexagonBackground, HexagonTrailBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hexagon-background",
    group: "Grids",
    title: "Hexagon Background",
    icon: crate::icons::IMAGE,
    summary: "A honeycomb drawn in fine lines, with a soft light that passes from cell to cell and gathers under the pointer.",
    intro: "The box is tiled with hexagons. Their edges are thin lines; their insides are lit faintly by a wave that crosses the comb at a slant, and a few cells glint on their own. The cells around the pointer light up, brightest in the one it's over. Use it behind a hero about structure, chemistry, networks or games. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/hexagon_background.rs",
    source: include_str!("../ui/hexagon_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[("src/ui/background_motion.css", include_str!("../ui/background_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: "use crate::ui::hexagon_background::HexagonBackground;

view! {
    <HexagonBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </HexagonBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("hover_trail", "Hexagon Trail", "Move across the honeycomb to light each cell. The trail fades as you leave."),
        ("tuned", "Fine Comb", "Small cells with heavier lines, in amber."),
    ],
    demo_source: include_str!("hexagon_background.rs"),
    render,
    api: &[
        (
            "HexagonBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The comb's color, any CSS color."),
                ("size", "f64", "44.0", "The width of a cell, in pixels."),
                ("thickness", "f64", "1.0", "How thick the lines are, in pixels."),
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
        (
            "HexagonTrailBackground",
            &[
                ("size", "f64", "75.0", "Width of a hexagon in pixels."),
                ("gap", "f64", "3.0", "Separation between neighboring cells."),
                ("highlight", "Option<String>", "var(--primary)", "Background color of a hovered cell."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, tuned, hover_trail);

// <hero>
fn hero() -> impl IntoView {
    view! { <HexagonBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <HexagonBackground class="min-h-[26rem] w-full bg-slate-950" color="#f59e0b" size=24.0 thickness=1.5 />
    }
}
// </tuned>

// <hover_trail>
fn hover_trail() -> impl IntoView {
    view! { <HexagonTrailBackground class="min-h-72 w-full text-foreground" size=54.0 gap=3.0 highlight="var(--chart-2)" /> }
}
// </hover_trail>
