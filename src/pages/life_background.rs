use crate::site::Doc;
use crate::ui::life_background::LifeBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "life-background",
    group: "Generative",
    title: "Life Background",
    icon: crate::icons::IMAGE,
    summary: "Conway's Game of Life: a grid of cells that live, die and are born by three rules, throwing up gliders, blinkers and slow explosions.",
    intro: "Every cell is alive or dead. At each step, a live cell with two or three live neighbors stays alive, a dead cell with exactly three comes alive, and every other cell is dead. From those rules and a random start come patterns that crawl, oscillate and collide. A small simulation keeps the grid; cells that just died leave a fading mark, new colonies are sown now and then so it never settles for good, and moving the pointer over the box scatters live cells. Use it behind a hero about emergence, simulation or computing. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/life_background.rs",
    source: include_str!("../ui/life_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::life_background::LifeBackground;

view! {
    <LifeBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LifeBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Scattering cells with the pointer is play; nothing depends on it.",
    keys: &[],
    demos: &[
        ("tuned", "Slow Burn", "Amber cells with a red trail, four steps a second."),
    ],
    demo_source: include_str!("life_background.rs"),
    render,
    api: &[
        (
            "LifeBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The color of live cells, any CSS color."),
                ("trail", "Option<String>", "#64748b", "The color of the mark a cell leaves when it dies."),
                ("rate", "f64", "10.0", "How many steps it takes a second, on a 60 Hz screen."),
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
    view! { <LifeBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LifeBackground class="min-h-[26rem] w-full bg-slate-950" color="#fbbf24" rate=4.0 trail="#b91c1c" />
    }
}
// </tuned>
