use crate::site::Doc;
use crate::ui::bokeh_background::BokehBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "bokeh-background",
    group: "Particles",
    title: "Bokeh Background",
    icon: crate::icons::IMAGE,
    summary: "Large soft discs of light, out of focus, drifting and breathing like city lights behind a rain-wet window.",
    intro: "Two layers of wide, flat discs float across the box, the far ones smaller and fainter. Each is evenly lit with a slightly brighter rim, as a point of light looks through a lens that is out of focus, and each swells and dims on its own slow beat. The layers slide apart with the pointer. Use it behind a hero or a testimonial where you want warmth and no detail. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/bokeh_background.rs",
    source: include_str!("../ui/bokeh_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::bokeh_background::BokehBackground;

view! {
    <BokehBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </BokehBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "City at Night", "More, smaller lights in amber and white on a dark surface."),
    ],
    demo_source: include_str!("bokeh_background.rs"),
    render,
    api: &[
        (
            "BokehBackground",
            &[
                ("colors", "Vec<&'static str>", "#fbbf24, #fb7185, #a78bfa, #38bdf8", "Two to eight CSS colors the lights take."),
                ("count", "f64", "1.0", "How many discs there are: 2 packs twice as many in."),
                ("size", "f64", "1.0", "The discs' size."),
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
    view! { <BokehBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <BokehBackground class="min-h-[26rem] w-full bg-slate-950" colors=vec!["#fde68a", "#fb923c", "#ffffff"] count=2.2 size=0.7 />
    }
}
// </tuned>
