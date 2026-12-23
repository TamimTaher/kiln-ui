//! A record and stop button: a red dot at rest; pressed, the dot squares
//! off into a stop sign, a red fill grows in behind it and a ring keeps
//! leaving the button's edge. The state is one `data-state` on a slot
//! around the parts; CSS transitions clip the dot and fade the fill, and
//! the ring is a keyframe animation. With reduced motion the ring is left
//! out and the rest only fades. Its name says the action, Start recording
//! or Stop recording, then the label.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

const STYLE: &str = "@keyframes record-button{from{opacity:.6;scale:1}to{opacity:0;scale:1.3}}";

#[component]
pub fn RecordButton(
    /// Whether it's recording, when you hold that.
    #[prop(optional)]
    recording: Option<RwSignal<bool>>,
    /// Whether it starts out recording, when it keeps its own state.
    #[prop(optional)]
    default_recording: bool,
    /// Called with the new state on each press: start or stop the recorder here.
    #[prop(optional, into)]
    on_recording_change: Option<Callback<bool>>,
    /// What it says it does at rest, for screen readers, before the label.
    #[prop(default = "Start recording".to_string(), into)]
    start_label: String,
    /// What it says it does while recording.
    #[prop(default = "Stop recording".to_string(), into)]
    stop_label: String,
    #[prop(default = Variant::Secondary)] variant: Variant,
    /// Lg with a label, IconLg without, unless you set it.
    #[prop(optional)]
    size: Option<Size>,
    #[prop(optional)] pill: bool,
    #[prop(optional, into)] class: String,
    /// Text beside the dot, such as the elapsed time, in tabular digits.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let on = recording.unwrap_or_else(|| RwSignal::new(default_recording));
    let press = move |_| {
        let next = !on.get_untracked();
        on.set(next);
        if let Some(cb) = on_recording_change {
            cb.run(next);
        }
    };
    let size = size.unwrap_or(if children.is_some() { Size::Lg } else { Size::IconLg });
    view! {
        // The wrappers pass the button's corners down to the fill and the ring.
        <Button class=format!("[&>span]:rounded-[inherit] {class}") on:click=press pill=pill size=size variant=variant>
            <span class="group/record contents rounded-[inherit]" data-slot="record-button-state" data-state=move || if on.get() { "recording" } else { "idle" }>
                <style>{STYLE}</style>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute -inset-px scale-75 rounded-[inherit] bg-destructive opacity-0 transition-[opacity,scale] duration-300 ease-out group-data-[state=recording]/record:scale-100 group-data-[state=recording]/record:opacity-100 motion-reduce:scale-none"
                    data-slot="record-button-fill"
                ></span>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute -inset-px rounded-[inherit] border-2 border-destructive opacity-0 group-data-[state=recording]/record:motion-safe:animate-[record-button_1.5s_ease-out_infinite]"
                    data-slot="record-button-ring"
                ></span>
                <span
                    aria-hidden="true"
                    class="relative size-3.5 shrink-0 bg-current text-destructive transition-[clip-path,color] duration-300 ease-out [clip-path:inset(0_round_50%)] group-data-[state=recording]/record:text-background group-data-[state=recording]/record:[clip-path:inset(1px_round_2px)] motion-reduce:transition-colors"
                    data-slot="record-button-dot"
                ></span>
                <span class="sr-only" data-slot="record-button-action">
                    {move || if on.get() { stop_label.clone() } else { start_label.clone() }}
                </span>
                {children.map(|c| view! {
                    <span class="relative tabular-nums transition-colors duration-300 group-data-[state=recording]/record:text-background" data-slot="record-button-label">
                        {c()}
                    </span>
                })}
            </span>
        </Button>
    }
}
