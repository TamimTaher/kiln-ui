use crate::site::Doc;
use crate::ui::wind_background::WindBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "wind-background",
    group: "Weather",
    title: "Wind Background",
    icon: crate::icons::IMAGE,
    summary: "Wind made visible: fine streaks that run across the box along long bends in the air, each at its own speed.",
    intro: "You can't draw wind, only what it moves. Here that is rows of thin streaks, each a dash that travels along its row and thins at both ends, and all the rows bend together along slow curves, the way gusts follow the shape of the air. Use it behind a hero about speed, energy, flight or weather, or anywhere a few moving lines are enough. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/wind_background.rs",
    source: include_str!("../ui/wind_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::wind_background::WindBackground;

view! {
    <WindBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </WindBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Gale", "More rows, three times as fast, in sky blue."),
    ],
    demo_source: include_str!("wind_background.rs"),
    render,
    api: &[
        (
            "WindBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The streaks' color, any CSS color."),
                ("strength", "f64", "1.0", "How fast the streaks travel."),
                ("density", "f64", "1.0", "How many rows of streaks there are."),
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
    view! { <WindBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <WindBackground class="min-h-[26rem] w-full" color="#7dd3fc" density=1.8 strength=3.0 />
    }
}
// </tuned>
