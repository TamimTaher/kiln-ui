use crate::site::Doc;
use crate::ui::background_canvas::Fade;
use crate::ui::matrix_background::MatrixBackground;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "matrix-background",
    group: "Tech",
    title: "Matrix Background",
    icon: crate::icons::IMAGE,
    summary: "Columns of glyphs fall with bright heads and fading tails, in three depths, when a security page wants code rain.",
    intro: "Matrix fills a box with digital rain: columns of katakana and digits fall at their own speeds, each led by a bright glyph with a tail that fades out behind it, over two smaller, softer layers of rain for depth. It's a GLSL scene on Background Canvas; the glyphs are drawn once into a texture and stay sharp at any pixel ratio. On a dark surface the rain is light, on a light one a darker ink of the same hue. The pointer shows the glyphs around it. Use it behind a security hero, a sign-in screen or a terminal-style card. For cells that blink in place instead of falling, use Flickering Grid; for a field of light drawn in characters, ASCII; for falling streaks that read as weather, not code, Rain.",
    file: "src/ui/matrix_background.rs",
    source: include_str!("../ui/matrix_background.rs"),
    depends: &["background-canvas"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::matrix_background::MatrixBackground;

view! {
    <MatrixBackground class=\"flex min-h-96 items-center justify-center\">
        <h1 class=\"text-5xl font-semibold\">\"Your headline\"</h1>
    </MatrixBackground>
}",
    a11y: "The scene is decoration: it's hidden from assistive tech and lets every click through to your content. With reduced motion it draws one still frame and ignores the pointer. `clearing` dims the rain behind the middle band of the box, where copy sits, and cools the bright heads there.",
    keys: &[],
    demos: &[
        ("colors", "Colors", "Binary rain in blue on a dark surface: the `glyphs` are 0 and 1, most of them swap as they fall, the tails are shorter and the columns throw more light. `clearing` at 0 lets it rain evenly."),
        ("card", "In a Card", "Smaller glyphs, fewer columns and a slower fall in a small box, with the bottom edge faded out under the copy."),
    ],
    demo_source: include_str!("matrix_background.rs"),
    render,
    api: &[
        (
            "MatrixBackground",
            &[
                ("clearing", "f64", "0.5", "How much the rain dims behind the middle band of the box, where copy sits, from 0 to 1."),
                ("color", "Option<String>", "#2fe38a", "The rain's color, any CSS color. On a light surface the same hue is drawn as a darker ink."),
                ("density", "f64", "0.75", "The share of columns that rain at any moment, from 0.1 to 1."),
                ("depth", "f64", "0.6", "How strongly the smaller, softer rain behind the front columns shows, from 0 to 1."),
                ("glow", "f64", "0.5", "The soft light each column throws around its glyphs, from 0 to 1."),
                ("head_color", "Option<String>", "#e6fff0", "The color of the glyph that leads each column, any CSS color."),
                ("intensity", "f64", "1.0", "How bright the rain is."),
                ("shuffle", "f64", "0.35", "The share of glyphs that swap for another now and then, from 0 to 1."),
                ("size", "f64", "16.0", "The size of a glyph's cell, and so the width of a column, in pixels, from 8 to 32."),
                ("trail", "f64", "1.0", "How long the fading tail behind each head is: 1 is 10 to 24 glyphs."),
                ("glyphs", "&'static str", "katakana and digits", "The characters the rain draws from, up to 64."),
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

demos!(hero, colors, card);

// <hero>
fn hero() -> impl IntoView {
    view! { <MatrixBackground class="min-h-[26rem] w-full" /> }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <MatrixBackground class="min-h-[26rem] w-full bg-slate-950" clearing=0.0 color="#5cc8ff" glow=0.8 glyphs="01" head_color="#f0f9ff" shuffle=0.8 size=14.0 trail=0.7 />
    }
}
// </colors>

// <card>
fn card() -> impl IntoView {
    view! {
        <MatrixBackground class="flex min-h-80 w-full max-w-sm flex-col justify-end gap-1 rounded-xl border border-border p-6" clearing=0.0 density=0.6 fade=Fade::Bottom size=12.0 speed=0.7>
            <p class="text-lg font-semibold">"Audit log"</p>
            <p class="text-sm text-foreground/80">"Every read, write and key rotation, kept for 400 days."</p>
        </MatrixBackground>
    }
}
// </card>
