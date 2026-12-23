use crate::site::Doc;
use crate::ui::interactive_grid_pattern_background::InteractiveGridPatternBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "interactive-grid-pattern-background",
    group: "Grids",
    title: "Interactive Grid Pattern Background",
    icon: crate::icons::IMAGE,
    summary: "A square grid whose cells light under the pointer and fade behind it, so moving across the box leaves a trail; a press sends a ring of lit cells outward.",
    intro: "This grid remembers. A small simulation keeps a brightness for every cell: the cell under the pointer is set to full, and every cell loses a little each frame, so a trail follows the pointer and dies away. A press sends a ring through the cells around it. Without a pointer it is a plain, even grid. Use it behind a hero where you want visitors to play, and keep the content above it clickable as usual. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/interactive_grid_pattern_background.rs",
    source: include_str!("../ui/interactive_grid_pattern_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::interactive_grid_pattern_background::InteractiveGridPatternBackground;

view! {
    <InteractiveGridPatternBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </InteractiveGridPatternBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. The trail and the press ring are decoration; nothing depends on them.",
    keys: &[],
    demos: &[
        ("tuned", "Long Trail", "Smaller cells in pink that fade slowly."),
    ],
    demo_source: include_str!("interactive_grid_pattern_background.rs"),
    render,
    api: &[
        (
            "InteractiveGridPatternBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The color cells light up in, any CSS color."),
                ("line", "Option<String>", "var(--foreground)", "The color of the grid's lines; they are drawn faintly."),
                ("size", "f64", "40.0", "The width of a cell, in pixels."),
                ("decay", "f64", "1.0", "How quickly the trail dies away: higher is quicker."),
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
    view! { <InteractiveGridPatternBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <InteractiveGridPatternBackground class="min-h-[26rem] w-full" color="#ec4899" decay=0.3 size=28.0 />
    }
}
// </tuned>
