use crate::site::Doc;
use crate::ui::highlight_text::HighlightText;
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "highlight-text",
    group: "Decorative",
    title: "Highlight Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Highlighter color that draws itself across a phrase, when one phrase in a sentence should stand out as people read it.",
    intro: "Highlight Text marks a phrase the way a highlighter pen would: a soft band of color draws across it from where the line starts, once, and stays. Text that wraps gets a rounded mark on each line. It plays as soon as the page shows it, or once it scrolls into view. Use it for the one phrase in a headline or a paragraph the reader should take away. To mark the words that match a search, use Highlight, which finds them for you and draws no motion; for a hand-drawn underline or circle, Annotation Text. The mark is the text's own background, grown from nothing to full width by a CSS keyframe animation the component carries, with no animation library. With reduced motion the mark is simply there.",
    file: "src/ui/highlight_text.rs",
    source: include_str!("../ui/highlight_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: r#"use crate::ui::highlight_text::HighlightText;

view! {
    <h2>"Make it " <HighlightText text="unmistakably yours" /> "."</h2>
}"#,
    a11y: "The phrase stays real text, read once by screen readers and selectable; the mark is only a background. A highlight is visual: when it carries meaning, wrap it in `<mark>` or `<strong>` so screen readers hear it too. In forced-colors mode the mark is removed and the text keeps the system's colors. With reduced motion the mark is drawn from the start.",
    keys: &[],
    demos: &[
        ("replay_on_view", "Replay on view", "Scroll away and return to see the highlight draw again."),
        ("color", "Color", "`highlight_color` takes any CSS color; theme variables mixed with transparent, such as `color-mix(in oklab, var(--warning) 35%, transparent)`, keep the text readable on it, light and dark. `delay` holds a mark back so two draw one after the other."),
        ("view", "View", "`trigger` set to View waits until the phrase scrolls into view, for a highlight in a paragraph further down the page. It wraps with the sentence like any other words, and each line gets its own mark."),
    ],
    demo_source: include_str!("highlight_text.rs"),
    render,
    api: &[
        (
            "HighlightText",
            &[
                ("text", "String", "required", "The text."),
                ("highlight_color", "Option<String>", "primary at 25%", "The marker's color, any CSS color; keep it light enough for the text to read on it."),
                ("duration", "Option<u32>", "1000", "How long the marker takes to cross the text, in milliseconds."),
                ("delay", "Option<u32>", "0", "The wait before the marker starts, in milliseconds."),
                ("trigger", "Trigger", "Mount", "When it draws: on Mount, or once it scrolls into View."),
                ("replay_on_view", "bool", "false", "Draws each time the phrase comes back into view."),
                ("class", "String", "\"\"", "Extra classes for the root span."),
            ],
        ),
        (
            "CSS variables",
            &[
                ("--highlight-text-color", "color", "primary at 25%", "The marker's color."),
                ("--highlight-text-delay", "time", "0ms", "The wait before the marker starts."),
                ("--highlight-text-duration", "time", "1000ms", "The marker's stroke across the text."),
            ],
        ),
    ],
};

demos!(hero, replay_on_view, color, view);

// <replay_on_view>
fn replay_on_view() -> impl IntoView {
    view! { <p class="text-center text-2xl font-semibold"><HighlightText replay_on_view=true text="A detail worth a second look" /></p> }
}
// </replay_on_view>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-balance text-center text-3xl font-semibold tracking-tight">
            "Make it " <HighlightText text="unmistakably yours" /> "."
        </p>
    }
}
// </hero>

// <color>
fn color() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4 text-2xl font-semibold tracking-tight">
            <p>
                <HighlightText highlight_color="color-mix(in oklab, var(--warning) 35%, transparent)" text="A yellow marker" />
            </p>
            <p>
                <HighlightText delay=300u32 highlight_color="color-mix(in oklab, var(--info) 25%, transparent)" text="A blue one, a beat later" />
            </p>
        </div>
    }
}
// </color>

// <view>
fn view() -> impl IntoView {
    view! {
        <p class="max-w-md leading-relaxed text-muted-foreground">
            "Every component ships as source you copy into your project, so "
            <HighlightText class="text-foreground" text="you can change anything, from the markup to the motion," trigger=Trigger::View />
            " without waiting on a release."
        </p>
    }
}
// </view>
