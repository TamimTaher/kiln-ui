use crate::site::Doc;
use crate::ui::topography_background::TopographyBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "topography-background",
    group: "Generative",
    title: "Topography Background",
    icon: crate::icons::IMAGE,
    summary: "The contour lines of an imaginary landscape, every fifth one heavier, slowly redrawing themselves as the land shifts.",
    intro: "A contour line joins points of equal height, so a map of them shows the shape of the land: close together where it is steep, far apart where it is flat, in closed rings around every hill and hollow. The land here is noise that drifts, and every fifth line is drawn heavier, as on a printed map. The pointer raises a hill under itself. Use it behind a hero about travel, the outdoors, maps or planning. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/topography_background.rs",
    source: include_str!("../ui/topography_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::topography_background::TopographyBackground;

view! {
    <TopographyBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </TopographyBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("relief_waves", "Relief and Waves", "The terrain rises from flat ground. Hover for a peak or tap to send an expanding crest and trough."),
        ("quiet_contours", "Quiet Contours", "A tighter map without the peak or the press wave."),
        ("tuned", "Survey", "Many fine lines over smaller hills, in amber."),
    ],
    demo_source: include_str!("topography_background.rs"),
    render,
    api: &[
        (
            "TopographyBackground",
            &[
                ("color", "Option<String>", "var(--foreground)", "The lines' color, any CSS color."),
                ("lines", "f64", "12.0", "How many contour lines there are between the lowest ground and the highest."),
                ("peak", "f64", "1.0", "Height of the hill that rises below the pointer."),
                ("scale", "f64", "1.0", "The size of the landscape: higher is more hills."),
                ("relief", "bool", "false", "Raises the terrain on entry and adds a wave from a press, including touch."),
                ("intensity", "f64", "0.5", "How strongly it shows over the surface."),
                ("fade", "Fade", "None", "Which edge fades out to the surface: None, Radial, Top, Bottom, Left or Right."),
                ("grain", "f64", "0.0", "Film grain over the scene, from 0 to 1."),
                ("interactive", "bool", "true", "Whether the scene answers the pointer. Touch never moves it."),
                ("spring", "PointerSpring", "120 stiffness, 20 damping", "How the opt-in peak follows the pointer."),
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

demos!(hero, tuned, relief_waves, quiet_contours);

// <hero>
fn hero() -> impl IntoView {
    view! { <TopographyBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <TopographyBackground class="min-h-[26rem] w-full bg-slate-950" color="#f59e0b" intensity=0.8 lines=24.0 scale=1.6 />
    }
}
// </tuned>

// <relief_waves>
fn relief_waves() -> impl IntoView {
    view! { <TopographyBackground class="min-h-72 w-full" relief=true lines=16.0 peak=1.25 color="var(--muted-foreground)" /> }
}
// </relief_waves>

// <quiet_contours>
fn quiet_contours() -> impl IntoView {
    view! { <TopographyBackground class="min-h-72 w-full" relief=true lines=25.0 scale=1.45 speed=0.55 interactive=false color="var(--chart-2)" /> }
}
// </quiet_contours>
