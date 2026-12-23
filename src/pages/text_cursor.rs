use crate::site::Doc;
use crate::ui::text_cursor::TextCursor;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "text-cursor",
    group: "Interactive",
    title: "Text Cursor",
    icon: crate::icons::NAV_PROSE,
    summary: "A trail of words or emoji that the pointer leaves behind as it crosses an area, each one drifting up and fading.",
    intro: "Text Cursor makes the pointer write. Wrap an area in it and, as the pointer moves across, it drops a copy of your text every so many pixels, a word, a star, a heart; each copy pops in, tilts a little, floats upward and fades. Stop moving and the trail finishes and is gone. Use it over a hero, a card, a thank-you panel. The copies are small elements placed where the pointer was, each removing itself when its CSS animation ends, and only a handful exist at a time. It ignores the pointer with reduced motion.",
    file: "src/ui/text_cursor.rs",
    source: include_str!("../ui/text_cursor.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::text_cursor::TextCursor;

view! {
    <TextCursor text=\"✦\">
        <p>\"Move across me.\"</p>
    </TextCursor>
}",
    a11y: "The trail is decoration and hidden from screen readers; what's inside the area is untouched and stays fully usable, since the copies ignore the pointer. It needs a pointer that hovers, so nothing happens on touch.",
    keys: &[],
    demos: &[
        ("words", "Words and Spacing", "`text` can be a word. `spacing` is how far the pointer travels between copies, in pixels, 60 by default, and `max` how many can be on screen at once."),
    ],
    demo_source: include_str!("text_cursor.rs"),
    render,
    api: &[
        (
            "TextCursor",
            &[
                ("text", "String", "required", "What the pointer leaves behind: a word, a symbol, an emoji."),
                ("spacing", "f64", "60.0", "How far the pointer travels between copies, in pixels."),
                ("max", "usize", "12", "How many copies can be on screen at once."),
                ("children", "Children", "required", "What the area holds."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, words);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <TextCursor class="grid h-56 w-full max-w-lg place-items-center rounded-xl border border-dashed border-border" text="✦">
            <p class="text-muted-foreground">"Move your pointer across this area"</p>
        </TextCursor>
    }
}
// </hero>

// <words>
fn words() -> impl IntoView {
    view! {
        <TextCursor class="grid h-44 w-full max-w-lg place-items-center rounded-xl bg-muted text-sm font-semibold" max=20 spacing=34.0 text="thanks!">
            <p class="text-base font-normal text-muted-foreground">"A closer, wordier trail"</p>
        </TextCursor>
    }
}
// </words>
