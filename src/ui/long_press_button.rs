//! A Button that only acts when it's held down: a fill grows across it
//! for as long as it's pressed, and letting go early takes the fill back
//! and does nothing. For actions that shouldn't happen by accident:
//! delete, send, end a call. The fill is the clock: its keyframes run for
//! `duration` and their end is the confirmation. Holding Enter or Space
//! works the same. The fill stays with reduced motion, since it's the
//! only sign of progress.

use super::button::{Button, Size, Variant};
use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;

const STYLE: &str = "@keyframes long-press-button{from{scale:0 1}to{scale:1 1}}";

/// Use `on_confirm` for the action, not `on:click`: a click is only the
/// start of a hold.
#[component]
pub fn LongPressButton(
    /// How long it must be held, in milliseconds.
    #[prop(default = 1500)]
    duration: u32,
    /// Runs once the hold is complete.
    #[prop(optional, into)]
    on_confirm: Option<Callback<()>>,
    /// What screen readers hear when the hold completes.
    #[prop(default = "Confirmed".to_string(), into)]
    confirmed_label: String,
    #[prop(default = Variant::Destructive)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    /// The label. Say that it's held: "Hold to delete".
    children: Children,
) -> impl IntoView {
    let holding = RwSignal::new(false);
    let confirmed = RwSignal::new(false);
    let release = move || holding.set(false);
    let pointer_down = move |ev: ev::PointerEvent| {
        if ev.button() == 0 {
            holding.set(true);
        }
    };
    let key_down = move |ev: ev::KeyboardEvent| {
        if matches!(ev.key().as_str(), "Enter" | " ") && !ev.repeat() {
            holding.set(true);
        }
    };
    // The fill reached the far side: the hold is complete.
    let finish = move |_| {
        if !holding.get_untracked() {
            return;
        }
        holding.set(false);
        if let Some(cb) = on_confirm {
            cb.run(());
        }
        confirmed.set(true);
        set_timeout(move || { let _ = confirmed.try_set(false); }, Duration::from_secs(2));
    };
    view! {
        <Button
            attr:data-holding=move || holding.get().then_some("")
            attr:style=format!("--long-press-button-duration:{duration}ms")
            class=format!("touch-none overflow-hidden [&>span]:rounded-[inherit] {class}")
            disabled=disabled
            on:blur=move |_| release()
            // A long touch must not open the browser's menu over the button.
            on:contextmenu=move |ev: ev::MouseEvent| ev.prevent_default()
            on:keydown=key_down
            on:keyup=move |_| release()
            on:pointercancel=move |_| release()
            on:pointerdown=pointer_down
            on:pointerleave=move |_| release()
            on:pointerup=move |_| release()
            size=size
            variant=variant
        >
            <style>{STYLE}</style>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute -inset-px origin-left scale-x-0 bg-current/20 transition-[scale] duration-200 ease-out group-data-holding/button:animate-[long-press-button_var(--long-press-button-duration,1500ms)_linear_forwards] rtl:origin-right"
                data-slot="long-press-button-progress"
                on:animationend=finish
            ></span>
            <span class="relative inline-flex items-center gap-[inherit]">{children()}</span>
            <span class="sr-only" data-slot="long-press-button-status" role="status">
                {move || confirmed.get().then(|| confirmed_label.clone())}
            </span>
        </Button>
    }
}
