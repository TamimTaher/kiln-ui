use crate::site::Doc;
use crate::ui::status_pulse_text::{StatusPulseText, StatusTone};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "status-pulse-text",
    group: "Decorative",
    title: "Status Pulse Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A status in a few words behind a colored dot that pulses, the way a live indicator does.",
    intro: "Status Pulse Text is the line at the top of a status page: a small dot in the state's color, a ring rippling out from it, and the words that say what the color means. Green for all systems operational, amber for degraded, red for an outage, blue for maintenance, grey for nothing to report. Use it in a footer, a dashboard header, beside a service's name. The words carry the meaning and the dot only repeats it. The ripple is one CSS keyframe animation. With reduced motion the dot is steady.",
    file: "src/ui/status_pulse_text.rs",
    source: include_str!("../ui/status_pulse_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::status_pulse_text::{StatusPulseText, StatusTone};

view! { <StatusPulseText text=\"All systems operational\" /> }",
    a11y: "The words say the status; the dot is decoration and hidden from screen readers, so color is never the only signal. It isn't a live region by itself: put it inside an element with `role=\"status\"` when a change should be announced.",
    keys: &[],
    demos: &[
        ("tones", "Tones", "`tone` picks the color: Success, the default, then Warning, Error, Info and Neutral. `pulse` false stills the ring, for a state that isn't live; `tint` colors the words as well."),
    ],
    demo_source: include_str!("status_pulse_text.rs"),
    render,
    api: &[
        (
            "StatusPulseText",
            &[
                ("text", "String", "required", "The text."),
                ("tone", "StatusTone", "Success", "The state's color: Success, Warning, Error, Info or Neutral."),
                ("pulse", "bool", "true", "Whether a ring ripples out from the dot."),
                ("tint", "bool", "false", "Colors the words as well as the dot."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, tones);

// <hero>
fn hero() -> impl IntoView {
    view! { <StatusPulseText class="text-xl font-medium" text="All systems operational" /> }
}
// </hero>

// <tones>
fn tones() -> impl IntoView {
    view! {
        <ul class="flex flex-col gap-2 text-sm">
            <li><StatusPulseText text="API: degraded performance" tone=StatusTone::Warning /></li>
            <li><StatusPulseText text="Checkout: major outage" tint=true tone=StatusTone::Error /></li>
            <li><StatusPulseText text="Database: maintenance until 02:00" tone=StatusTone::Info /></li>
            <li><StatusPulseText pulse=false text="Webhooks: no recent events" tone=StatusTone::Neutral /></li>
        </ul>
    }
}
// </tones>
