//! A Button that runs your handler, then waits: its label counts the
//! seconds down while presses do nothing (focus stays), and a fill drains
//! behind it. The fill is the clock: its keyframes run for `seconds` and
//! their end is the count's end, so it never drifts; the digits tick from
//! a one-second interval. The widest label is laid out unseen, so the
//! width holds. With reduced motion the fill is hidden and the labels
//! only fade.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "@keyframes countdown-button{from{scale:1 1}to{scale:0 1}}";

/// The labels share one grid cell; each fades and slides in when the state is its own.
const LAYER: &str = "invisible col-start-1 row-start-1 inline-flex items-center justify-center gap-[inherit] opacity-0 transition-[opacity,translate,visibility] duration-200 ease-out motion-reduce:translate-none";

/// Use `on_press` for the action, not `on:click`: it isn't called while
/// the button counts.
#[component]
pub fn CountdownButton(
    /// How long it waits before it can be pressed again, in seconds.
    #[prop(default = 30)]
    seconds: u32,
    /// Starts counting when pressed. Turn it off to start it with `running`.
    #[prop(default = true)]
    auto_start: bool,
    /// The label while it counts, from the seconds left. "Wait 30s" by default.
    #[prop(optional, into)]
    counting_label: Option<Callback<u32, String>>,
    /// Whether it's counting, when you hold that (a server's retry-after,
    /// say). Set it back to false in `on_complete`.
    #[prop(optional, into)]
    running: Option<Signal<bool>>,
    /// Runs on a press, unless it's counting.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
    /// Called when the count reaches zero and the button works again.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    /// A fill behind the label that drains as the time runs out.
    #[prop(default = true)]
    show_progress: bool,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label at rest; it names the button while it counts too.
    children: ChildrenFn,
) -> impl IntoView {
    let label = move |left: u32| match counting_label {
        Some(cb) => cb.run(left),
        None => format!("Wait {left}s"),
    };
    let started = RwSignal::new(false);
    let remaining = RwSignal::new(seconds);
    let counting = Memo::new(move |_| running.map_or_else(|| started.get(), |r| r.get()));
    // The digits: from `seconds`, one less each second.
    Effect::new(move |_| {
        if !counting.get() {
            return;
        }
        remaining.set(seconds);
        if let Ok(tick) = set_interval_with_handle(move || remaining.update(|left| *left = left.saturating_sub(1)), Duration::from_secs(1)) {
            on_cleanup(move || tick.clear());
        }
    });
    let press = move |ev: ev::MouseEvent| {
        if counting.get_untracked() {
            ev.prevent_default();
            return;
        }
        if let Some(cb) = on_press {
            cb.run(());
        }
        if auto_start && running.is_none() {
            started.set(true);
        }
    };
    // The fill has drained: the count is over.
    let finish = move |_| {
        started.set(false);
        if let Some(cb) = on_complete {
            cb.run(());
        }
    };
    let state = move || if counting.get() { "counting" } else { "idle" };
    view! {
        <Button
            attr:aria-disabled=move || counting.get().then_some("true")
            // Waiting, not broken: the count stays at full strength.
            class=format!("overflow-hidden tabular-nums aria-disabled:opacity-100 {class}")
            on:click=press
            size=size
            variant=variant
        >
            <span class="group/countdown contents" data-slot="countdown-button-state" data-state=state style=format!("--countdown-button-duration:{seconds}s")>
                <style>{STYLE}</style>
                <span
                    aria-hidden="true"
                    class="pointer-events-none absolute inset-0 origin-left scale-x-0 bg-current/15 group-data-[state=counting]/countdown:animate-[countdown-button_var(--countdown-button-duration,30s)_linear_both] motion-reduce:opacity-0 rtl:origin-right"
                    class:opacity-0=!show_progress
                    data-slot="countdown-button-progress"
                    on:animationend=finish
                ></span>
                // The name stays the idle label while counting; the status says the wait.
                <span class="sr-only">{children()}</span>
                <span class="relative grid">
                    <span
                        aria-hidden="true"
                        class=format!("{LAYER} -translate-y-2 group-data-[state=idle]/countdown:visible group-data-[state=idle]/countdown:translate-y-0 group-data-[state=idle]/countdown:opacity-100")
                    >
                        {children()}
                    </span>
                    <span
                        aria-hidden="true"
                        class=format!("{LAYER} translate-y-2 group-data-[state=counting]/countdown:visible group-data-[state=counting]/countdown:translate-y-0 group-data-[state=counting]/countdown:opacity-100")
                    >
                        {move || label(remaining.get())}
                    </span>
                    <span aria-hidden="true" class="invisible col-start-1 row-start-1">{label(seconds)}</span>
                </span>
                <span class="sr-only" data-slot="countdown-button-status" role="status">
                    {move || counting.get().then(|| label(seconds))}
                </span>
            </span>
        </Button>
    }
}
