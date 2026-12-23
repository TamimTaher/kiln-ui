use crate::site::Doc;
use crate::ui::ascii_background::{AsciiBackground, GlyphBackground};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "ascii-background",
    group: "Tech",
    title: "Ascii Background",
    icon: crate::icons::IMAGE,
    summary: "A screen full of characters, heavier ones where a slow field of noise is bright and lighter ones where it is dim, so shapes drift through the text.",
    intro: "The box is a grid of character cells. Under it moves a slow field of noise, and each cell shows the character whose weight matches the field there: a space or a dot where it is dim, up to an at sign where it is bright. The characters are drawn once into a texture, so you can supply your own set, ordered from lightest to heaviest. The field brightens around the pointer. Use it behind a developer tool's hero, a terminal product or a changelog. It is a GLSL scene on Background Canvas, drawn only while it's on screen; with reduced motion it holds one still frame.",
    file: "src/ui/ascii_background.rs",
    source: include_str!("../ui/ascii_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::ascii_background::AsciiBackground;

view! {
    <AsciiBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </AsciiBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer.",
    keys: &[],
    demos: &[
        ("glyph_field", "Glyph Background", "Move the pointer to reveal letters and press to send two colored waves."),
        ("tuned", "Blocks", "Block characters in green, in bigger cells."),
    ],
    demo_source: include_str!("ascii_background.rs"),
    render,
    api: &[
        (
            "AsciiBackground",
            &[
                ("color", "Option<String>", "var(--primary)", "The characters' color, any CSS color."),
                ("size", "f64", "14.0", "The height of a character cell, in pixels."),
                ("scale", "f64", "1.0", "The size of the shapes that drift through the text: higher is finer."),
                ("intensity", "f64", "1.0", "How strongly it shows over the surface."),
                ("glyphs", "&'static str", " .:-=+*#%@", "The characters to draw with, from lightest to heaviest, up to 64."),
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
        (
            "GlyphBackground",
            &[
                ("glow_color", "Option<String>", "currentColor", "Color of the drifting light and pointer trail."),
                ("wave_color", "Option<String>", "currentColor", "Color of the two waves emitted on a press."),
                ("font_size", "f64", "10.0", "Glyph cell height in pixels."),
                ("interactive", "bool", "true", "Enables the pointer trail and press waves."),
                ("class", "String", "empty", "Give the background size or change its surface."),
                ("children", "Option<Children>", "None", "Foreground content."),
            ],
        ),
    ],
};

demos!(hero, tuned, glyph_field);

// <hero>
fn hero() -> impl IntoView {
    view! { <AsciiBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <tuned>
fn tuned() -> impl IntoView {
    view! {
        <AsciiBackground class="min-h-[26rem] w-full bg-slate-950" color="#22c55e" glyphs=" ░▒▓█" size=20.0 />
    }
}
// </tuned>

// <glyph_field>
fn glyph_field() -> impl IntoView {
    view! { <GlyphBackground class="min-h-72 w-full text-foreground" wave_color="var(--chart-2)" /> }
}
// </glyph_field>
