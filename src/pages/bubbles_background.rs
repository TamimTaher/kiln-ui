use crate::site::Doc;
use crate::ui::bubbles_background::{BubblesBackground, GradientBubblesBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bubbles-background",
    group: "Particles",
    title: "Bubbles Background",
    icon: crate::icons::IMAGE,
    summary: "Bubbles rise through the box, wobbling as they go: thin walls, a small highlight, nothing inside.",
    intro: "Two layers of bubbles drift upward at different speeds, each swaying from side to side on its own beat. A bubble is drawn the way you see one: a faint film, a wall that is a little thicker toward the bottom, and a small highlight up and to one side. Use it behind something light-hearted: a drinks brand, a bath product, a celebration, a loading screen. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/bubbles_background.rs",
    source: include_str!("../ui/bubbles_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::bubbles_background::BubblesBackground;

view! {
    <BubblesBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BubblesBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("gradient_bubbles", "Gradient Bubbles", "Five overlapping gradients drift while a sixth follows the pointer or a tap."),
        ("ambient_bubbles", "Ambient Gradient Bubbles", "A five-color loop without pointer interaction."),
        ("tuned", "Champagne", "Many small golden bubbles."),
    ],
    demo_source: include_str!("bubbles_background.rs"),
    render,
    api: &[
        (
            "BubblesBackground",
            &[
                ("color", "Option<String>", "#7dd3fc", "The bubbles' color, any CSS color."),
                ("count", "f64", "1.0", "How many bubbles there are: 2 packs twice as many in."),
                ("size", "f64", "1.0", "The bubbles' size."),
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
            "GradientBubblesBackground",
            &[
                ("colors", "Vec<&'static str>", "six colors", "The CSS colors of the five orbits and the following bubble."),
                ("interactive", "bool", "false", "Adds a spring-following bubble. A tap moves it on touch devices."),
                ("spring", "PointerSpring", "100 stiffness, 20 damping", "Controls the motion toward the pointer."),
                ("paused", "Signal<bool>", "false", "Holds the current frame."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, tuned, gradient_bubbles, ambient_bubbles);

// <hero>
fn hero() -> impl IntoView {
    view! { <BubblesBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <BubblesBackground class="min-h-[26rem] w-full" color="#fcd34d" count=3.0 size=0.6 />
    }
}
// </tuned>

// <gradient_bubbles>
fn gradient_bubbles() -> impl IntoView {
    view! { <GradientBubblesBackground class="min-h-72 w-full" interactive=true /> }
}
// </gradient_bubbles>

// <ambient_bubbles>
fn ambient_bubbles() -> impl IntoView {
    view! { <GradientBubblesBackground class="min-h-72 w-full" colors=vec!["#344867","#4e908e","#8fbf9f","#ae7c62","#7e6389"] /> }
}
// </ambient_bubbles>
