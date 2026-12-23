use crate::site::Doc;
use crate::ui::snow_background::SnowBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "snow-background",
    group: "Weather",
    title: "Snow Background",
    icon: crate::icons::IMAGE,
    summary: "Snow falling in four depths: large soft flakes close by, a fine dust of them far off, all swaying as they come down.",
    intro: "Four layers of flakes fall at their own speeds, near ones larger, softer-edged and faster. Every flake sways from side to side on a beat of its own, and `wind` pushes the whole fall to one side, near layers further than far ones. On a light surface the flakes are drawn as soft blue-grey, so they still show. Use it for a winter campaign, a holiday page or a quiet card. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/snow_background.rs",
    source: include_str!("../ui/snow_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::snow_background::SnowBackground;

view! {
    <SnowBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SnowBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Blizzard", "Three times the flakes, smaller, in a strong wind."),
    ],
    demo_source: include_str!("snow_background.rs"),
    render,
    api: &[
        (
            "SnowBackground",
            &[
                ("color", "Option<String>", "#ffffff", "The flakes' color on a dark surface, any CSS color."),
                ("count", "f64", "1.0", "How many flakes there are: 2 packs twice as many in."),
                ("wind", "f64", "0.0", "How hard the wind pushes the fall sideways; negative blows the other way."),
                ("size", "f64", "1.0", "The flakes' size."),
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
    view! { <SnowBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SnowBackground class="min-h-[26rem] w-full bg-slate-950" count=3.0 size=0.8 wind=3.0 />
    }
}
// </tuned>
