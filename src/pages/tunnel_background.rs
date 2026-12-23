use crate::site::Doc;
use crate::ui::tunnel_background::{HoleBackground, TunnelBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "tunnel-background",
    group: "Light",
    title: "Tunnel Background",
    icon: crate::icons::IMAGE,
    summary: "The view down an endless lit tunnel: rings and ribs of light rushing toward you out of a dark middle.",
    intro: "The walls of the tunnel are drawn as a grid, rings across it and ribs along it, with the far end in the middle of the box. The grid flows outward, so you seem to move forward; a few panels between the lines are lit, and the palette changes with depth. The far end shifts with the pointer, as if you leaned. Use it behind a hero about speed, travel or the future. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/tunnel_background.rs",
    source: include_str!("../ui/tunnel_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::tunnel_background::TunnelBackground;

view! {
    <TunnelBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </TunnelBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("hole", "Rings and Rising Sparks", "Rings descend into a well beneath an aurora while small sparks rise out."),
        ("tuned", "Hex Shaft", "Six ribs and close rings in green."),
    ],
    demo_source: include_str!("tunnel_background.rs"),
    render,
    api: &[
        (
            "TunnelBackground",
            &[
                ("colors", "Vec<&'static str>", "#22d3ee, #6366f1, #e879f9", "Two to eight CSS colors, changing with depth."),
                ("sides", "f64", "12.0", "How many ribs run along the tunnel, from 3 to 32."),
                ("density", "f64", "1.0", "How closely the rings follow one another."),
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
            "HoleBackground",
            &[
                ("stroke_color", "Option<String>", "var(--muted-foreground)", "Tint of the rings and spokes."),
                ("particle_color", "Option<String>", "currentColor", "Tint of the rising sparks."),
                ("lines", "usize", "50", "Number of spokes around the well."),
                ("discs", "usize", "50", "Number of descending rings."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, tuned, hole);

// <hero>
fn hero() -> impl IntoView {
    view! { <TunnelBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <TunnelBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#22c55e", "#a3e635"] density=2.0 sides=6.0 />
    }
}
// </tuned>

// <hole>
fn hole() -> impl IntoView {
    view! { <HoleBackground class="min-h-72 w-full text-foreground" /> }
}
// </hole>
