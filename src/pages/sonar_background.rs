use crate::site::Doc;
use crate::ui::sonar_background::SonarBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sonar-background",
    group: "Tech",
    title: "Sonar Background",
    icon: crate::icons::IMAGE,
    summary: "A radar screen: a beam sweeping round a set of range rings, leaving a fading wake and lighting up contacts as it passes them.",
    intro: "The dial is a set of evenly spaced rings with a cross through the middle. A beam turns around it, bright at its leading edge with a wake that fades behind. Scattered over the dial are contacts: each lights up as the beam crosses it and fades until the beam returns. Use it behind a hero about monitoring, security, search or discovery. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/sonar_background.rs",
    source: include_str!("../ui/sonar_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::sonar_background::SonarBackground;

view! {
    <SonarBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </SonarBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Busy Waters", "Eight rings and a dozen contacts, in cyan."),
    ],
    demo_source: include_str!("sonar_background.rs"),
    render,
    api: &[
        (
            "SonarBackground",
            &[
                ("color", "Option<String>", "#22c55e", "The screen's color, any CSS color."),
                ("rings", "f64", "4.0", "How many range rings there are, from 1 to 10."),
                ("contacts", "f64", "6.0", "How many contacts are on the dial, from 0 to 12."),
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
    view! { <SonarBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <SonarBackground class="min-h-[26rem] w-full bg-slate-950" color="#22d3ee" contacts=12.0 rings=8.0 />
    }
}
// </tuned>
