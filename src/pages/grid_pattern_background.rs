use crate::site::Doc;
use crate::ui::grid_pattern_background::{GridFade, GridPatternBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "grid-pattern-background",
    group: "Grids",
    title: "Grid Pattern Background",
    icon: crate::icons::IMAGE,
    summary: "A square grid with dashes, heavier lines and cells that light up, in CSS, when a hero needs quiet structure.",
    intro: "A square grid of thin lines sits behind your content, like graph paper. It's drawn in CSS, with no canvas and no WebGL: the lines are hard-edged gradients placed on whole pixels, so they stay sharp at any size and screen ratio, and a cell is centered in the box so the grid crops the same on both sides. A few cells light up and fade in turn, every nth line can be heavier, and the lines near the pointer take the accent color. The colors are theme tokens, so it follows light and dark. Use it behind a hero, a pricing section, a card header or an editor canvas, where a page needs structure and very little motion. For dots in place of lines, use Dot Pattern; for cells that fill under the pointer and leave a trail, Interactive Grid Pattern; for a grid in perspective running to a horizon, Retro Grid. With reduced motion the lit cells hold still.",
    file: "src/ui/grid_pattern_background.rs",
    source: include_str!("../ui/grid_pattern_background.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::grid_pattern_background::GridPatternBackground;

view! {
    <GridPatternBackground class="flex min-h-96 items-center justify-center">
        <h1 class="text-5xl font-semibold">"Your headline"</h1>
    </GridPatternBackground>
}"#,
    a11y: "The pattern is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion the lit cells hold still where they are, and the pointer's light moves without gliding. Nothing flashes: a cell takes seconds to light and to fade. The lines are a pixel of the border color and a lit cell is the accent at 12%, so copy in the foreground color reads over all of it.",
    keys: &[],
    demos: &[
        ("blueprint", "Blueprint", "White lines at 16% on a blue surface, a 20-pixel cell with every fifth line heavier (`major_every` at 5), twelve cells lighting up in white."),
        ("card", "In a Card", "`dashed` draws the lines as dashes. A 24-pixel cell and four lit cells suit a small box, and the bottom fades out under the copy."),
    ],
    demo_source: include_str!("grid_pattern_background.rs"),
    render,
    api: &[(
        "GridPatternBackground",
        &[
            ("accent_color", "Option<String>", "var(--foreground)", "The color the lit cells and the lines near the pointer take."),
            ("color", "Option<String>", "var(--border)", "The lines' color, any CSS color."),
            ("dashed", "bool", "false", "Draws the lines as dashes."),
            ("fade", "GridFade", "None", "Which edges fade out to the surface: None, Radial, Top, Bottom, Left or Right."),
            ("interactive", "bool", "true", "Whether the lines near the pointer light up. Touch never lights them."),
            ("line_width", "Option<f64>", "1", "A line's width, in pixels."),
            ("major_every", "Option<u32>", "None", "Makes every nth line heavier, from 2 up."),
            ("radius", "Option<f64>", "180", "How far the light under the pointer reaches, in pixels."),
            ("seed", "u32", "0", "Another layout of the lit cells."),
            ("size", "Option<f64>", "40", "A cell's size, in pixels."),
            ("speed", "Option<f64>", "1", "How fast the cells light up and fade; 0 holds them."),
            ("squares_count", "u32", "8", "How many cells take turns lighting up, from 0 to 24."),
            ("class", "String", "\"\"", "Extra classes for the root: give it a height."),
            ("children", "Option<Children>", "None", "What sits on top of the pattern, in normal flow."),
        ],
    )],
};

demos!(hero, blueprint, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <GridPatternBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <blueprint>
fn blueprint() -> impl IntoView {
    view! {
        <GridPatternBackground
            accent_color="#ffffff"
            class="flex min-h-[26rem] w-full items-end bg-blue-800 p-6 text-white"
            color="rgb(255 255 255 / 0.16)"
            major_every=5u32
            size=20.0
            squares_count=12
        >
            <p class="font-mono text-xs">"Level 2, east wing · 1:50"</p>
        </GridPatternBackground>
    }
}
// </blueprint>

// <card>
fn card() -> impl IntoView {
    view! {
        <GridPatternBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" dashed=true fade=GridFade::Bottom size=24.0 squares_count=4>
            <p class="text-lg font-semibold">"Team plan"</p>
            <p class="text-sm text-foreground/80">"Shared boards, version history and as many guests as you like."</p>
        </GridPatternBackground>
    }
}
// </card>
