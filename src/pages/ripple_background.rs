use crate::site::Doc;
use crate::ui::ripple_background::RippleBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ripple-background",
    group: "Light",
    title: "Ripple Background",
    icon: crate::icons::IMAGE,
    summary: "Soft discs of light stacked around the middle of the box, each swelling a beat after the one inside it; a press sends a ring out from under it.",
    intro: "Picture a stone's rings held still: a small disc in the middle and wider ones around it, each fainter than the last, each with a fine bright edge. They swell and settle in turn from the inside out, which reads as a slow pulse leaving the center. Pressing anywhere in the box sends a single ring out from that spot. Use it behind an avatar, a call button, a logo or a centered call to action. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/ripple_background.rs",
    source: include_str!("../ui/ripple_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::ripple_background::RippleBackground;

view! {
    <RippleBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </RippleBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. A press only adds a ring of light; nothing depends on it.",
    keys: &[],
    demos: &[
        ("tuned", "Sonar Green", "Ten tight discs in green."),
    ],
    demo_source: include_str!("ripple_background.rs"),
    render,
    api: &[
        (
            "RippleBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The discs' color, any CSS color."),
                ("rings", "f64", "6.0", "How many discs there are, from 1 to 12."),
                ("size", "f64", "120.0", "The innermost disc's width, in pixels."),
                ("spacing", "f64", "70.0", "How much wider each disc is than the one inside it, in pixels of radius."),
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
    view! { <RippleBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <RippleBackground class="min-h-[26rem] w-full bg-slate-950" color="#22c55e" rings=10.0 size=60.0 spacing=36.0 />
    }
}
// </tuned>
