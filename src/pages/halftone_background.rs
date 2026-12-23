use crate::site::Doc;
use crate::ui::halftone_background::HalftoneBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "halftone-background",
    group: "Texture",
    title: "Halftone Background",
    icon: crate::icons::IMAGE,
    summary: "Rows of dots on a slanted screen, large where the picture under them is dark and small where it is light, as newspapers print photographs.",
    intro: "A halftone turns shades into dot sizes: the eye blurs big dots into dark and small ones into light. The dots sit on a grid turned to an angle, as a printer's screen is, and the picture they carry here is slow, drifting noise, heavier toward the bottom of the box. Dots grow around the pointer. Use it behind a hero for a print, comic-book or pop-art look. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/halftone_background.rs",
    source: include_str!("../ui/halftone_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::halftone_background::HalftoneBackground;

view! {
    <HalftoneBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </HalftoneBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("tuned", "Pop Art", "Big magenta dots on an upright screen."),
    ],
    demo_source: include_str!("halftone_background.rs"),
    render,
    api: &[
        (
            "HalftoneBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The dots' color, any CSS color."),
                ("size", "f64", "10.0", "The distance from one dot to the next, in pixels."),
                ("angle", "f64", "45.0", "The angle of the screen, in degrees."),
                ("scale", "f64", "1.0", "The size of the shapes the dots carry: higher is finer."),
                ("intensity", "f64", "0.6", "How strongly it shows over the surface."),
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
    view! { <HalftoneBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <HalftoneBackground class="min-h-[26rem] w-full" angle=0.0 color="#db2777" intensity=1.0 size=18.0 />
    }
}
// </tuned>
