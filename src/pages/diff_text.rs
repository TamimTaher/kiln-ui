use crate::site::Doc;
use crate::ui::diff_text::DiffText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "diff-text",
    group: "Entrance",
    title: "Diff Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Shows an edit happening: the words that changed are struck out and close up while their replacements open in beside them.",
    intro: "Diff Text takes a sentence before and after an edit and plays the change. Words both versions share stay put; the ones removed are struck through in red, then close up and vanish, while the new ones open in on a green mark that fades once they've landed. Use it for a changelog line, a price that was corrected, or copy that wants to show its own revision. The comparison is by whole words, with a longest-common-subsequence pass, and the motion is two CSS keyframe animations. With reduced motion only the new sentence shows.",
    file: "src/ui/diff_text.rs",
    source: include_str!("../ui/diff_text.rs"),
    depends: &[],
    extra_files: &[("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::TEXT_WEB],
    usage: "use crate::ui::diff_text::DiffText;

view! { <DiffText from=\"Ships in two weeks\" to=\"Ships in two days\" /> }",
    a11y: "Screen readers read the new sentence once, from a visually hidden copy; the struck and inserted words are hidden from them. Color isn't the only cue: removed words are struck through as well as red.",
    keys: &[],
    demos: &[
        ("timing", "Timing", "`duration` is how long one word takes to leave or arrive, 1200 ms by default, and `stagger` the time between one change and the next. Several changes in one sentence play in reading order."),
    ],
    demo_source: include_str!("diff_text.rs"),
    render,
    api: &[
        (
            "DiffText",
            &[
                ("from", "String", "required", "The sentence before the edit."),
                ("to", "String", "required", "The sentence after it."),
                ("duration", "Option<u32>", "1200", "How long one word takes to leave or arrive, in milliseconds."),
                ("stagger", "Option<u32>", "250", "The time between one change and the next, in milliseconds."),
                ("trigger", "Trigger", "View", "When it plays: on Mount, or once it scrolls into View."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "diff",
            &[
                ("from, to", "&str", "required", "Returns the words of both, each marked Keep, Remove or Add."),
            ],
        ),
    ],
};

demos!(hero, timing);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="text-center text-2xl font-semibold tracking-tight">
            <DiffText from="We ship fast and break things" to="We ship fast and fix things" />
        </p>
    }
}
// </hero>

// <timing>
fn timing() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-lg">
            <DiffText duration=800u32 from="The free plan includes three projects and community support" stagger=400u32 to="The free plan includes ten projects and email support" />
        </p>
    }
}
// </timing>
