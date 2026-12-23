use crate::site::Doc;
use crate::ui::silk_background::SilkBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "silk-background",
    group: "Gradients",
    title: "Silk Background",
    icon: crate::icons::IMAGE,
    summary: "One color lit like satin: long folds that drift and bend, dark across the fold and bright along its ridge.",
    intro: "A single color is shaded as cloth. Long folds run across the box, bent by slow noise so they never line up, and each is dark in its hollow, bright on its ridge and carries a narrow sheen on top, which is what makes satin look like satin. The folds lean with the pointer. Use it behind a hero for fashion, beauty or anything premium, in your brand color. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/silk_background.rs",
    source: include_str!("../ui/silk_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::silk_background::SilkBackground;

view! {
    <SilkBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SilkBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Champagne", "A pale gold with more, finer folds."),
    ],
    demo_source: include_str!("silk_background.rs"),
    render,
    api: &[
        (
            "SilkBackground",
            &[
                ("color", "Option<String>", "#7c3aed", "The cloth's color, any CSS color."),
                ("scale", "f64", "1.0", "The size of the folds: higher is finer."),
                ("folds", "f64", "1.0", "How many folds cross the box."),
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
    view! { <SilkBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SilkBackground class="min-h-[26rem] w-full" color="#e8cfa0" folds=1.8 scale=1.3 />
    }
}
// </tuned>
