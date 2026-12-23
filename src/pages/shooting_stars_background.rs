use crate::site::Doc;
use crate::ui::shooting_stars_background::ShootingStarsBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shooting-stars-background",
    group: "Space",
    title: "Shooting Stars Background",
    icon: crate::icons::IMAGE,
    summary: "A quiet night sky, and now and then one long trail drawn across it and gone.",
    intro: "Most of the time this is only a sky: small stars of different sizes, twinkling slowly. Every few seconds a single shooting star starts somewhere in the upper part of the box, falls on a shallow slant with a long thinning tail, and fades. Never two in the same place or at the same angle. Use it behind a calm hero or a footer, where an occasional event is worth more than constant motion. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/shooting_stars_background.rs",
    source: include_str!("../ui/shooting_stars_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::shooting_stars_background::ShootingStarsBackground;

view! {
    <ShootingStarsBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </ShootingStarsBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "A Busy Night", "Three times as many trails, in gold, over a fainter sky."),
    ],
    demo_source: include_str!("shooting_stars_background.rs"),
    render,
    api: &[
        (
            "ShootingStarsBackground",
            &[
                ("color", "Option<String>", "#c7d2fe", "The trails' color, any CSS color."),
                ("frequency", "f64", "1.0", "How often a star falls: 2 is twice as often."),
                ("stars", "f64", "1.0", "How strongly the sky's own stars show."),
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
    view! { <ShootingStarsBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <ShootingStarsBackground class="min-h-[26rem] w-full bg-slate-950" color="#fde68a" frequency=3.0 stars=0.6 />
    }
}
// </tuned>
