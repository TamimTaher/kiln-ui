use crate::site::Doc;
use crate::ui::lightning_background::LightningBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "lightning-background",
    group: "Weather",
    title: "Lightning Background",
    icon: crate::icons::IMAGE,
    summary: "A storm at night: every few seconds a forked bolt drops from the top of the box, lights the clouds, flickers once and is gone.",
    intro: "Between strikes there is only a faint cloud glow. Then a bolt follows a jagged path from the top edge down, with a branch or two splitting off it; the sky above flashes, the bolt pulses a second time and the light dies away over a few tenths of a second. Each strike takes a new path. Use it sparingly, behind a dramatic hero or a product about power, speed or outages. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/lightning_background.rs",
    source: include_str!("../ui/lightning_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::lightning_background::LightningBackground;

view! {
    <LightningBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </LightningBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. Each strike is two quick pulses of light a few seconds apart from the next: at the default frequency that is far under three flashes a second, but keep `frequency` low, and remember some readers are sensitive to any flashing. With reduced motion it holds one frame of a bolt.",
    keys: &[],
    demos: &[
        ("tuned", "Dry Storm", "Amber bolts with three branches, twice as often."),
    ],
    demo_source: include_str!("lightning_background.rs"),
    render,
    api: &[
        (
            "LightningBackground",
            &[
                ("color", "Option<String>", "#c7d2fe", "The bolt's color, any CSS color."),
                ("frequency", "f64", "1.0", "How often lightning strikes: 2 is twice as often."),
                ("branches", "f64", "2.0", "How many branches split off the bolt, from 0 to 3."),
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
    view! { <LightningBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <LightningBackground class="min-h-[26rem] w-full bg-neutral-950" branches=3.0 color="#fdba74" frequency=2.0 />
    }
}
// </tuned>
