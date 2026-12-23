use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::button_group::*;
use crate::ui::circular_progress::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "circular-progress",
    group: "Feedback",
    title: "Circular Progress",
    icon: crate::icons::NAV_CIRCULAR_PROGRESS,
    summary: "A circular progress ring sized in pixels for buttons and table cells, with the percent inside and a spinning indeterminate state.",
    intro: "Circular Progress draws a known amount of work as a ring that fills clockwise from the top, small enough for a button, an avatar or a table cell. It can print the percent inside, and it spins while the amount is still unknown. A transfer with room to span the page reads better as a Progress bar, and work with no amount at all is a job for a Spinner.",
    file: "src/ui/circular_progress.rs",
    source: include_str!("../ui/circular_progress.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::circular_progress::*;

view! { <CircularProgress value=72.0 /> }"#,
    a11y: "The ring is an svg with the progressbar role, carrying `aria-valuenow`, `aria-valuemin` and `aria-valuemax`. A CircularProgressLabel names it through `aria-labelledby`, and `aria_label` on CircularProgress names it directly. With neither, the ring is named by its value text, 72% or, while indeterminate, loading..., which says nothing about the task when several rings share a page. CircularProgressValue is a polite live region, read again each time the number changes. Under reduced motion, new values jump instead of sliding, and the indeterminate ring holds still.",
    keys: &[],
    demos: &[
        ("controlled", "Controlled", "A minus and a plus button step the ring by 10 between 0 and 100, starting at 55, and the arc slides to each new number over 300 milliseconds. Pass `value` from your own signal like this whenever something on the page changes the amount, which covers nearly every real use."),
        ("indeterminate", "Indeterminate", "The ring has `indeterminate` set and a label above it reading Establishing connection…, so a short arc, 30% of the circle, spins in place. Show it while the size of the job is unknown, then pass a number the moment one arrives. The label is what tells this wait apart from any other on the page."),
        ("min_max", "Min max", "The scale runs from 10 to 30 with the value at 20, so the ring is half full and CircularProgressValue prints 50%, the share of the range rather than the raw number. Set `min` and `max` when the work is counted in pages or steps. To print the count itself, give CircularProgressValue your own text as its children."),
        ("root_provider", "Root provider", "The value lives in a signal the demo owns, starting at 50. A Set to max button outside the ring sets it to the maximum, and a line above prints the current value. Keep the signal outside like this when a sibling has to read the value or change it, and pass a plain number when nothing outside the ring touches it."),
        ("size", "Size", "Three rings 24, 32 and 40 pixels across, filled to 35, 62 and 84. `size` sets the diameter in pixels, 32 by default, while the stroke stays at its default of 4 on all three. Use 24 inside a dense table row or beside small text, and grow the ring once a number has to fit inside it."),
        ("thickness", "Thickness", "Three pairs of size and thickness: 24 with 2, 66 with 6, and 100 with 8. The stroke is set apart from the diameter, so a small ring can stay a hairline while a large one carries a heavy arc. Grow them together, because the default 4-pixel stroke turns a 100-pixel ring into a thin outline."),
        ("view", "View", "Two buttons drive a ring that starts at 40: Complete sets it to 100 and Indeterminate sets it to `None`. Three CircularProgressView parts, one per state, print Loading, Done or Wait above the ring, and only the one matching the current state shows. Use views when finishing should change the words as well as the arc."),
        ("with_label", "With label", "A ring at 42 with CircularProgressLabel reading Uploading above it and CircularProgressValue printing 42% inside, at a size of 66 so the digits clear the stroke. Use a label when several rings share a screen and each needs a caption. The label also becomes the ring's name for screen readers."),
        ("with_value", "With value", "Only the percent, centered inside a 66-pixel ring with a 5-pixel stroke and no caption. Pick it when a file name or a heading beside the ring already says what is loading. CircularProgressValue prints a whole percent, and children in its place print anything else."),
    ],
    demo_source: include_str!("circular_progress.rs"),
    render,
    api: &[
        (
            "CircularProgress",
            &[
                ("value", "MaybeProp<f64>", "None", "The amount done, from `min` to `max`. `None` spins."),
                ("indeterminate", "Signal<bool>", "false", "Spins whatever the value."),
                ("min", "f64", "0.0", "The start of the scale."),
                ("max", "f64", "100.0", "The end of the scale."),
                ("size", "f64", "32.0", "Width and height of the ring, in pixels."),
                ("thickness", "f64", "4.0", "Stroke width of the ring, in pixels."),
                ("aria_label", "Option<String>", "None", "Names the ring for screen readers."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("CircularProgressValue", &[("class", "String", "\"\"", "Extra classes."), ("children", "Option<Children>", "None", "Text in place of the percent.")]),
        ("CircularProgressLabel", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CircularProgressView", &[("state", "ProgressState", "—", "`Loading`, `Complete` or `Indeterminate`."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, controlled, indeterminate, min_max, root_provider, size, thickness, view, with_label, with_value);

// <hero>
fn hero() -> impl IntoView {
    let progress = RwSignal::new(24.0);
    set_timeout(move || progress.set(72.0), std::time::Duration::from_millis(500));
    view! { <CircularProgress value=progress /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let value = RwSignal::new(55.0_f64);
    view! {
        <div class="flex w-full max-w-xs flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Adjust progress">
                <Button attr:aria-label="Decrease" size=Size::IconSm variant=Variant::Outline on:click=move |_| value.update(|v| *v = (*v - 10.0).max(0.0))>
                    <Icon d=MINUS />
                </Button>
                <Button attr:aria-label="Increase" size=Size::IconSm variant=Variant::Outline on:click=move |_| value.update(|v| *v = (*v + 10.0).min(100.0))>
                    <Icon d=PLUS />
                </Button>
            </ButtonGroup>
            <CircularProgress value=value />
        </div>
    }
}
// </controlled>

// <indeterminate>
fn indeterminate() -> impl IntoView {
    view! {
        <CircularProgress indeterminate=true>
            <CircularProgressLabel>"Establishing connection…"</CircularProgressLabel>
        </CircularProgress>
    }
}
// </indeterminate>

// <min_max>
fn min_max() -> impl IntoView {
    view! {
        <CircularProgress value=20.0 min=10.0 max=30.0 size=66.0>
            <CircularProgressValue />
        </CircularProgress>
    }
}
// </min_max>

// <root_provider>
fn root_provider() -> impl IntoView {
    let value = RwSignal::new(50.0);
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-sm text-muted-foreground">"Value: " {move || value.get()}</p>
            <Button size=Size::Sm variant=Variant::Outline on:click=move |_| value.set(100.0)>"Set to max"</Button>
            <CircularProgress value=value size=66.0>
                <CircularProgressValue />
            </CircularProgress>
        </div>
    }
}
// </root_provider>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-6">
            <CircularProgress size=24.0 value=35.0 />
            <CircularProgress size=32.0 value=62.0 />
            <CircularProgress size=40.0 value=84.0 />
        </div>
    }
}
// </size>

// <thickness>
fn thickness() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center gap-6">
            <CircularProgress size=24.0 thickness=2.0 value=35.0 />
            <CircularProgress size=66.0 thickness=6.0 value=62.0 />
            <CircularProgress size=100.0 thickness=8.0 value=84.0 />
        </div>
    }
}
// </thickness>

// <view>
fn view() -> impl IntoView {
    let value = RwSignal::new(Some(40.0));
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="flex gap-2">
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| value.set(Some(100.0))>"Complete"</Button>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| value.set(None)>"Indeterminate"</Button>
            </div>
            <CircularProgress size=66.0 value=value>
                <CircularProgressView state=ProgressState::Loading>"Loading"</CircularProgressView>
                <CircularProgressView state=ProgressState::Complete>"Done"</CircularProgressView>
                <CircularProgressView state=ProgressState::Indeterminate>"Wait"</CircularProgressView>
            </CircularProgress>
        </div>
    }
}
// </view>

// <with_label>
fn with_label() -> impl IntoView {
    view! {
        <CircularProgress value=42.0 size=66.0>
            <CircularProgressLabel>"Uploading"</CircularProgressLabel>
            <CircularProgressValue />
        </CircularProgress>
    }
}
// </with_label>

// <with_value>
fn with_value() -> impl IntoView {
    view! {
        <CircularProgress size=66.0 thickness=5.0 value=66.0>
            <CircularProgressValue />
        </CircularProgress>
    }
}
// </with_value>
