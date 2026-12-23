use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::record_button::RecordButton;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "record-button",
    group: BUTTONS_SECTION,
    title: "Record Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A red dot that squares off into a stop sign, with a ring that pulses while recording, for voice memos, video and screen capture.",
    intro: "At rest it's a red dot on a quiet button. Press it and the dot squares off into a stop sign, a red fill grows in behind it and a ring keeps leaving the button's edge. Press again to stop. The pulse runs only while recording, so it says something is happening rather than asking for attention. Use it for voice notes, video or screen recording, or a voice assistant's talk button. It keeps its own state; pass `recording` and `on_recording_change` to start and stop a real recorder. With reduced motion the ring is left out and the rest only fades.",
    file: "src/ui/record_button.rs",
    source: include_str!("../ui/record_button.rs"),
    depends: &["button"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::record_button::RecordButton;

view! {
    <RecordButton on_recording_change=move |on: bool| toggle_recorder(on) pill=true recording=recording>
        {move || elapsed.get()}
    </RecordButton>
}"#,
    a11y: "Its name says what a press does, then the visible label: Start recording 0:00 at rest, Stop recording 0:12 while it records. Change the words with `start_label` and `stop_label`, not with an aria-label, which would hide them and the label. The dot, the fill and the ring are hidden from assistive tech. The label and the stop sign are drawn in the page's background color on the red fill, readable in light and dark.",
    keys: &[("Enter", "Starts or stops recording."), ("Space", "Starts or stops recording.")],
    demos: &[
        ("variant", "Variant", "The red fill covers any variant while it records, so pick the one that suits the button at rest: here Secondary, the default, then Outline, Destructive and Ghost, the last one recording from the start with `default_recording`. Each icon-only button says what it records with `start_label`."),
        ("controlled", "Controlled", "`recording` and `on_recording_change` keep the state outside the button, where a real app starts and stops its recorder. This one counts the time while it records and lists the last clips."),
    ],
    demo_source: include_str!("record_button.rs"),
    render,
    api: &[(
        "RecordButton",
        &[
            ("recording", "Option<RwSignal<bool>>", "None", "Whether it's recording, when you hold that."),
            ("default_recording", "bool", "false", "Whether it starts out recording."),
            ("on_recording_change", "Option<Callback<bool>>", "None", "Called with the new state on each press."),
            ("start_label", "String", "\"Start recording\"", "Its name at rest, before the label."),
            ("stop_label", "String", "\"Stop recording\"", "Its name while recording."),
            ("variant", "Variant", "Secondary", "The Button's variant."),
            ("size", "Option<Size>", "Lg or IconLg", "Lg with a label, IconLg without."),
            ("pill", "bool", "false", "Fully rounded."),
            ("children", "Children", "none", "Text beside the dot."),
        ],
    )],
};

demos!(hero, variant, controlled);

/// Seconds as m:ss.
fn clock(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// Counts `elapsed` up once a second while `recording` is on.
fn tick_while(recording: RwSignal<bool>, elapsed: RwSignal<u32>) {
    Effect::new(move |_| {
        if !recording.get() {
            return;
        }
        if let Ok(timer) = set_interval_with_handle(move || elapsed.update(|s| *s += 1), Duration::from_secs(1)) {
            on_cleanup(move || timer.clear());
        }
    });
}

// <hero>
fn hero() -> impl IntoView {
    let recording = RwSignal::new(false);
    let elapsed = RwSignal::new(0);
    tick_while(recording, elapsed);
    view! {
        // Each recording starts its clock again.
        <RecordButton on_recording_change=move |on: bool| if on { elapsed.set(0) } pill=true recording=recording>
            {move || clock(elapsed.get())}
        </RecordButton>
    }
}
// </hero>

// <variant>
fn variant() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <RecordButton pill=true start_label="Record audio" />
            <RecordButton pill=true start_label="Record video" variant=Variant::Outline />
            <RecordButton pill=true start_label="Record screen" variant=Variant::Destructive />
            <RecordButton default_recording=true pill=true start_label="Record call" variant=Variant::Ghost />
        </div>
    }
}
// </variant>

// <controlled>
fn controlled() -> impl IntoView {
    let recording = RwSignal::new(false);
    let elapsed = RwSignal::new(0);
    let clips = RwSignal::new(Vec::<(u32, u32)>::new());
    let next_id = StoredValue::new(0);
    tick_while(recording, elapsed);
    // Where a real app starts and stops its recorder.
    let change = move |on: bool| {
        if on {
            elapsed.set(0);
        } else {
            let id = next_id.get_value();
            next_id.set_value(id + 1);
            clips.update(|list| {
                list.push((id, elapsed.get_untracked()));
                if list.len() > 3 {
                    list.remove(0);
                }
            });
        }
    };
    view! {
        <div class="flex flex-col items-center gap-3">
            <RecordButton on_recording_change=change pill=true recording=recording size=Size::IconXl />
            <p class="text-sm tabular-nums text-muted-foreground">
                {move || if recording.get() { format!("Recording {}", clock(elapsed.get())) } else { "Press to record".to_string() }}
            </p>
            <Show when=move || !clips.with(Vec::is_empty)>
                <ul class="flex gap-2 text-sm tabular-nums">
                    <For each=move || clips.get() key=|clip| clip.0 let:clip>
                        <li class="rounded-[8px] border px-2 py-0.5">{clock(clip.1)}</li>
                    </For>
                </ul>
            </Show>
        </div>
    }
}
// </controlled>
