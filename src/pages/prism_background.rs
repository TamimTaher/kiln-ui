use crate::site::Doc;
use crate::ui::prism_background::PrismBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "prism-background",
    group: "Light",
    title: "Prism Background",
    icon: crate::icons::IMAGE,
    summary: "A beam of white light enters a glass triangle and leaves it as a fan of the spectrum.",
    intro: "A white beam comes in from the left and meets one face of a triangle drawn in thin glass lines. Inside it bends, and from the far face it leaves as a fan that runs from red through green to violet and fades with distance. `spread` sets how wide the fan opens, and it tilts a little with the pointer. Use it behind a hero about color, design or optics, or for anything that turns one thing into many. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/prism_background.rs",
    source: include_str!("../ui/prism_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::prism_background::PrismBackground;

view! {
    <PrismBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </PrismBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Wide Fan", "A smaller prism with the fan opened wide."),
    ],
    demo_source: include_str!("prism_background.rs"),
    render,
    api: &[
        (
            "PrismBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The color of the incoming beam and the glass, any CSS color."),
                ("size", "f64", "1.0", "How large the triangle is."),
                ("spread", "f64", "1.0", "How wide the fan of colors opens."),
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
    view! { <PrismBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <PrismBackground class="min-h-[26rem] w-full bg-slate-950" size=0.7 spread=1.8 />
    }
}
// </tuned>
