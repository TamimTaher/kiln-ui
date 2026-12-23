use crate::site::Doc;
use crate::ui::shimmering_text::ShimmeringText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "shimmering-text",
    group: "Decorative",
    title: "Shimmering Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Light runs through the text, each character brightening in turn, when a status is working or a headline should glint.",
    intro: "Shimmering Text runs a band of light through a line: each character brightens to the light's color and back as it passes, start to end, then the light rests a moment and passes again. Characters can also lift a little in step, so the light seems to ripple through them. Use it for a status that's still working, \"Thinking…\" or \"Reading 12 files…\", or for a short headline that should catch the eye without moving. For color that keeps flowing as a gradient, use Gradient Text; for each letter cycling through colors of its own, Colourful Text; for metal, Chrome Text. The light is a CSS color keyframe animation the component carries, run on each character and delayed by its share of the text, with no animation library. With reduced motion the text rests in its base color.",
    file: "src/ui/shimmering_text.rs",
    source: include_str!("../ui/shimmering_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::shimmering_text::ShimmeringText;

view! {
    <p><ShimmeringText text="Thinking it through…" /></p>
}"#,
    a11y: "Screen readers read the text once, as plain text, from a visually hidden copy; the characters the light runs through are hidden from them. Words wrap whole, and the line keeps its direction on a right-to-left page. Between passes the text is in its base color, so check that color's contrast against the page: the default, the theme's muted foreground, is made for text. With reduced motion the light doesn't run.",
    keys: &[],
    demos: &[
        ("pause", "Pause offscreen", "The wave waits when the line is outside the viewport and resumes from the same point."),
        ("wave", "Wave", "`wave` lifts each character a little as the light reaches it, and sets it down as the light moves on, for a headline that should feel alive."),
        ("colors", "Colors", "`base_color` is the text where the light isn't, and `shimmer_color` the light itself: any CSS colors, your theme's variables included. By default they're `var(--muted-foreground)` and `var(--foreground)`, so the light is brighter than the text in light and dark mode alike."),
        ("duration", "Duration", "`duration` is one pass of the light across the text and the short rest before the next, 2000 ms by default. A quick pass suits a small status; a slow one, a quiet hero."),
    ],
    demo_source: include_str!("shimmering_text.rs"),
    render,
    api: &[
        (
            "ShimmeringText",
            &[
                ("text", "String", "required", "The text. Its line breaks are kept."),
                ("base_color", "Option<String>", "var(--muted-foreground)", "The text's color where the light isn't, any CSS color."),
                ("shimmer_color", "Option<String>", "var(--foreground)", "The color of the light as it passes each character."),
                ("duration", "Option<u32>", "2000", "One pass of the light across the text, the short rest before the next one included, in milliseconds."),
                ("wave", "bool", "false", "Each character also lifts a little as the light passes it."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--shimmering-text-color", "color", "var(--muted-foreground)", "The text's color where the light isn't."),
                ("--shimmering-text-shimmer-color", "color", "var(--foreground)", "The light's color."),
                ("--shimmering-text-duration", "time", "2s", "One pass of the light and its rest."),
            ],
        ),
    ],
};

demos!(hero, pause, wave, colors, duration);

// <pause>
fn pause() -> impl IntoView {
    view! { <p class="text-center text-3xl font-semibold"><ShimmeringText wave=true pause_offscreen=true text="Scanning pages" /></p> }
}
// </pause>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-3xl font-semibold tracking-tight">
            <ShimmeringText text="Thinking it through…" />
        </p>
    }
}
// </hero>

// <wave>
fn wave() -> impl IntoView {
    view! {
        <p class="text-4xl font-semibold tracking-tight">
            <ShimmeringText text="Catch the light" wave=true />
        </p>
    }
}
// </wave>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold tracking-tight">
            <ShimmeringText shimmer_color="var(--primary)" text="A light in your brand color" />
            <ShimmeringText base_color="oklch(0.62 0.12 70)" shimmer_color="oklch(0.86 0.16 88)" text="Gold, for the premium plan" />
        </div>
    }
}
// </colors>

// <duration>
fn duration() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-center">
            <p class="text-sm">
                <ShimmeringText duration=1200u32 text="Reading 12 files…" />
            </p>
            <p class="text-2xl font-semibold tracking-tight">
                <ShimmeringText duration=4000u32 text="Slow light for a quiet hero" />
            </p>
        </div>
    }
}
// </duration>
