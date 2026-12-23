use crate::site::Doc;
use crate::ui::swirl_background::SwirlBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "swirl-background",
    group: "Gradients",
    title: "Swirl Background",
    icon: crate::icons::IMAGE,
    summary: "Arms of color wound around a bright center, turning slowly like cream stirred into coffee.",
    intro: "The box is read in polar coordinates: arms of color wind tighter toward the middle, ripple a little along their length, and the whole figure turns as one around a small bright core. The center leans toward the pointer. Use it for a focal hero, a loading state or a section about gravity, focus or attention. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/swirl_background.rs",
    source: include_str!("../ui/swirl_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::swirl_background::SwirlBackground;

view! {
    <SwirlBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SwirlBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Tight Spiral", "Five arms, wound twice as tight."),
    ],
    demo_source: include_str!("swirl_background.rs"),
    render,
    api: &[
        (
            "SwirlBackground",
            &[
                ("colors", "Vec<&'static str>", "#0ea5e9, #6366f1, #d946ef, #f97316", "Two to eight CSS colors the scene runs through."),
                ("arms", "f64", "3.0", "How many arms wind around the center."),
                ("twist", "f64", "1.0", "How tightly the arms wind."),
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
    view! { <SwirlBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SwirlBackground class="min-h-[26rem] w-full" arms=5.0 twist=2.0 />
    }
}
// </tuned>
