use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::progress_text::ProgressText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "progress-text",
    group: "Numbers",
    title: "Progress Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A label that is its own progress bar: color fills its letters from the start as the number beside it climbs.",
    intro: "Progress Text shows progress without a bar. The label's letters fill with color from the start of the line, as far as the work has got, and the percentage after it counts up in step. Give it a number from 0 to 100 and change it when you know more. Use it for an upload, an import or a setup step where a bar would be one more shape on a busy screen. The fill and the count are one registered CSS property on a transition, so both ease to each new value with no script. With reduced motion they jump.",
    file: "src/ui/progress_text.rs",
    source: include_str!("../ui/progress_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::progress_text::ProgressText;

let done = RwSignal::new(40.0);
view! { <ProgressText text=\"Uploading\" value=done /> }",
    a11y: "It is a progress bar to assistive technology, named by its label, with the value in `aria-valuenow`; the painted label and number are hidden from screen readers so the value isn't read twice. In forced-colors mode the fill is dropped and the label is plain text, so the number carries the progress.",
    keys: &[],
    demos: &[
        ("colors", "Colors", "`fill_color` is the part that's done and `track_color` the part still to do, any CSS colors. `show_value` false leaves the percentage out, when the label says enough."),
    ],
    demo_source: include_str!("progress_text.rs"),
    render,
    api: &[
        (
            "ProgressText",
            &[
                ("text", "String", "required", "The label that fills."),
                ("value", "Signal<f64>", "required", "How far along, from 0 to 100."),
                ("show_value", "bool", "true", "Whether the percentage shows after the label."),
                ("fill_color", "Option<String>", "var(--foreground)", "The color of the part that's done."),
                ("track_color", "Option<String>", "foreground at 25%", "The color of the part still to do."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, colors);

// <hero>
fn hero() -> impl IntoView {
    let done = RwSignal::new(35.0);
    view! {
        <div class="flex flex-col items-center gap-4">
            <ProgressText class="text-4xl font-semibold tracking-tight" text="Uploading" value=done />
            <Button variant=Variant::Outline on:click=move |_| done.update(|done| *done = if *done >= 100.0 { 0.0 } else { (*done + 17.0).min(100.0) })>
                "Send another chunk"
            </Button>
        </div>
    }
}
// </hero>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-3 text-2xl font-semibold">
            <ProgressText fill_color="var(--success)" text="Synced" value=82.0 />
            <ProgressText fill_color="var(--warning)" show_value=false text="Storage almost full" value=91.0 />
        </div>
    }
}
// </colors>
