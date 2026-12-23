use crate::site::Doc;
use crate::ui::ribbons_background::RibbonsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ribbons-background",
    group: "Gradients",
    title: "Ribbons Background",
    icon: crate::icons::IMAGE,
    summary: "Ribbons of color wave across the box and turn as they go, wide and bright face on, thin as a line edge on.",
    intro: "Each ribbon follows its own waving line from one side of the box to the other, and twists along its length: where it faces you it is wide and lit, where it turns edge on it narrows to a thread. They draw themselves in from one side when they first show. Use it behind a product hero or a section about flow, pipelines or motion. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/ribbons_background.rs",
    source: include_str!("../ui/ribbons_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::ribbons_background::RibbonsBackground;

view! {
    <RibbonsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </RibbonsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Three Wide Ribbons", "Fewer, wider ribbons that barely turn."),
    ],
    demo_source: include_str!("ribbons_background.rs"),
    render,
    api: &[
        (
            "RibbonsBackground",
            &[
                ("colors", "Vec<&'static str>", "#f43f5e, #f59e0b, #10b981, #3b82f6, #8b5cf6", "Two to eight CSS colors, one for each ribbon in turn."),
                ("count", "f64", "5.0", "How many ribbons there are, from 1 to 8."),
                ("width", "f64", "1.0", "How wide a ribbon is, face on."),
                ("twist", "f64", "1.0", "How often a ribbon turns over along its length."),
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
    view! { <RibbonsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <RibbonsBackground class="min-h-[26rem] w-full" count=3.0 twist=0.4 width=2.2 />
    }
}
// </tuned>
