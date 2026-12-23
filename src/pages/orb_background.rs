use crate::site::Doc;
use crate::ui::orb_background::OrbBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "orb-background",
    group: "Light",
    title: "Orb Background",
    icon: crate::icons::IMAGE,
    summary: "A glowing sphere in the middle of the box, with color turning slowly inside it, a bright rim and a halo around it.",
    intro: "The orb is drawn as a ball: its inside is a slow swirl of your palette, wrapped so it bulges toward you, its edge catches the light as glass does, and a highlight sits up and to the left. Outside, a halo fades into the surface. It breathes slightly, and swells when the pointer is over the box. Use it as the centerpiece of an AI product hero, a voice interface or a loading state. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/orb_background.rs",
    source: include_str!("../ui/orb_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::orb_background::OrbBackground;

view! {
    <OrbBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </OrbBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Ember", "A smaller orb in reds and gold."),
    ],
    demo_source: include_str!("orb_background.rs"),
    render,
    api: &[
        (
            "OrbBackground",
            &[
                ("colors", "Vec<&'static str>", "#4f46e5, #c026d3, #22d3ee", "Two to eight CSS colors that swirl inside the orb."),
                ("size", "f64", "1.0", "How large the orb is."),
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
    view! { <OrbBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <OrbBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#7f1d1d", "#ea580c", "#fde047"] size=0.7 />
    }
}
// </tuned>
