use crate::site::Doc;
use crate::ui::smallcaps_text::SmallcapsText;
use crate::ui::text_fx::Trigger;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "smallcaps-text",
    group: "Decorative",
    title: "Smallcaps Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A line set in small capitals that gathers itself: the letters start flung wide and soft, and draw together into even tracking.",
    intro: "Smallcaps Text sets a line the way a book sets a chapter opening or a film sets a title card: capitals at lowercase height, evenly spaced. It arrives by tracking in, the letters beginning far apart and out of focus and drawing together until they sit at their spacing. Use it for an eyebrow above a headline, a byline, a section label, a title sequence. The capitals are the font's small-caps feature (drawn by the browser when the font has none), and the arrival is one CSS keyframe animation on letter spacing. With reduced motion the line is simply there.",
    file: "src/ui/smallcaps_text.rs",
    source: include_str!("../ui/smallcaps_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::smallcaps_text::SmallcapsText;

view! { <p><SmallcapsText text=\"Chapter One\" /></p> }",
    a11y: "The text is real text and screen readers read it as written, in its original case: small caps are a style, not a change of letters. Wide tracking slows reading, so keep it to a line.",
    keys: &[],
    demos: &[
        ("all", "All Small", "`all` makes the capitals small too, so the line is one even height. `tracking` is the spacing it settles at, in ems, 0.08 by default."),
    ],
    demo_source: include_str!("smallcaps_text.rs"),
    render,
    api: &[
        (
            "SmallcapsText",
            &[
                ("text", "String", "required", "The text."),
                ("all", "bool", "false", "Makes the capitals small too."),
                ("tracking", "f64", "0.08", "The letter spacing it settles at, in ems."),
                ("duration", "Option<u32>", "1100", "How long it takes to gather, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, all);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-4xl font-medium">
            <SmallcapsText text="A Film by Nobody in Particular" />
        </p>
    }
}
// </hero>

// <all>
fn all() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-sm text-muted-foreground"><SmallcapsText all=true text="Est. 1987 · Printed in Rust" tracking=0.2 trigger=Trigger::Mount /></p>
            <p class="text-2xl"><SmallcapsText duration=2200u32 text="Slowly Gathering Itself" /></p>
        </div>
    }
}
// </all>
