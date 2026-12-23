use crate::site::Doc;
use crate::ui::clouds_background::CloudsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "clouds-background",
    group: "Weather",
    title: "Clouds Background",
    icon: crate::icons::IMAGE,
    summary: "Cumulus drifting across the box in two layers, their tops catching the light and their undersides in shade.",
    intro: "Two layers of cloud cross the box at different speeds. Each is cut from noise, and each is shaded as a cloud is: where it thins toward the light its top is bright, and underneath it sits in its own shadow. The sky is whatever surface you put behind it. The layers slide with the pointer. Use it behind a calm hero, a weather card or a travel page. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/clouds_background.rs",
    source: include_str!("../ui/clouds_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::clouds_background::CloudsBackground;

view! {
    <CloudsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </CloudsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Storm Front", "Heavy cover in slate, on a dark sky."),
    ],
    demo_source: include_str!("clouds_background.rs"),
    render,
    api: &[
        (
            "CloudsBackground",
            &[
                ("color", "Option<String>", "#ffffff", "The lit tops' color, any CSS color."),
                ("shade", "Option<String>", "#9fb0c8", "The undersides' color."),
                ("cover", "f64", "0.5", "How much of the sky the clouds take, from 0 to 1."),
                ("scale", "f64", "1.0", "The size of the clouds: higher is finer."),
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
    view! { <CloudsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <CloudsBackground class="min-h-[26rem] w-full bg-slate-900" color="#cbd5e1" cover=0.85 shade="#334155" />
    }
}
// </tuned>
