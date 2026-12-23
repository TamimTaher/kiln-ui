use crate::site::Doc;
use crate::ui::gradient_text::GradientText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "gradient-text",
    group: "Decorative",
    title: "Gradient Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Color flows through the letters in a gradient that loops without a seam, when one word in a headline should catch the eye.",
    intro: "Gradient Text fills a word with color that keeps moving: a gradient flows through the letters and loops without a seam, since it mirrors its colors back to where it started. A soft glow of the same colors can sit behind it. Use it for one word in a headline or a short label, not a paragraph: the eye goes to it first. For light that sweeps across the letters instead, use Shimmering Text; for metal, Chrome Text. It's CSS only: the gradient is clipped to the letters and moved by a keyframe animation the component carries, with no animation library. With reduced motion the gradient holds still.",
    file: "src/ui/gradient_text.rs",
    source: include_str!("../ui/gradient_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::gradient_text::GradientText;

view! {
    <h2>"Ship it " <GradientText text="beautifully" /></h2>
}"#,
    a11y: "The text stays real text, read by screen readers and selectable; the glow is a decorative copy they skip. In forced-colors mode, where backgrounds are removed, the text falls back to the system's text color so it never disappears. Check the contrast of your lightest color against the page.",
    keys: &[],
    demos: &[
        ("pause", "Pause offscreen", "The gradient pauses out of view and resumes from the same point when it returns."),
        ("colors", "Colors", "`colors` takes any CSS colors, start to end, including your theme's variables such as `var(--primary)`. The gradient runs through them and back, so the loop has no seam whatever you pass."),
        ("glow", "Glow", "`glow` adds a blurred copy of the gradient behind the letters, moving with it, for a word on a dark hero."),
        ("duration", "Duration", "`duration` is one pass of the gradient through the text, 3000 ms by default; `animate` false holds it still, for a gradient that never moves."),
    ],
    demo_source: include_str!("gradient_text.rs"),
    render,
    api: &[
        (
            "GradientText",
            &[
                ("text", "String", "required", "The text."),
                ("colors", "Vec<&'static str>", "blue, purple, pink", "The colors the text runs through, any CSS colors, start to end."),
                ("duration", "Option<u32>", "3000", "One pass of the gradient through the text, in milliseconds."),
                ("animate", "bool", "true", "Whether the gradient keeps flowing; false holds it still."),
                ("glow", "bool", "false", "A soft glow of the same colors behind the text."),
                ("pause_offscreen", "bool", "false", "Pauses the sweep offscreen and in a hidden browser tab."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        ("CSS variables", &[("--gradient-text-duration", "time", "3s", "One pass of the gradient.")]),
    ],
};

demos!(hero, pause, colors, glow, duration);

// <pause>
fn pause() -> impl IntoView {
    view! { <p class="text-center text-3xl font-semibold"><GradientText pause_offscreen=true glow=true duration=5_000_u32 text="Color in motion" /></p> }
}
// </pause>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <h2 class="text-4xl font-semibold tracking-tight">"Ship it " <GradientText text="beautifully" /></h2>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-3xl font-semibold tracking-tight">
            <GradientText colors=vec!["oklch(0.75 0.17 75)", "oklch(0.65 0.22 40)", "oklch(0.6 0.24 20)"] text="Sunset gold" />
            <GradientText colors=vec!["var(--primary)", "var(--foreground)"] text="In your theme's colors" />
        </div>
    }
}
// </colors>

// <glow>
fn glow() -> impl IntoView {
    view! {
        <p class="text-5xl font-bold tracking-tight">
            <GradientText glow=true text="Glow" />
        </p>
    }
}
// </glow>

// <duration>
fn duration() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold tracking-tight">
            <GradientText duration=1500u32 text="Quick, at 1.5 seconds" />
            <GradientText duration=8000u32 text="Slow, at 8 seconds" />
            <GradientText animate=false text="Held still" />
        </div>
    }
}
// </duration>
