//! A quantity stepper in one button-shaped control: minus, the number,
//! plus. The number rolls up or down as it changes: a change swaps the
//! number's slot between two names of the same keyframes, which restarts
//! them. Each end stops at `min` and `max`. With reduced motion the number
//! just changes.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use crate::icons::{MINUS, PLUS};
use leptos::prelude::*;

const STYLE: &str = "@keyframes counter-button-up{from{opacity:0;translate:0 60%}}@keyframes counter-button-up-again{from{opacity:0;translate:0 60%}}@keyframes counter-button-down{from{opacity:0;translate:0 -60%}}@keyframes counter-button-down-again{from{opacity:0;translate:0 -60%}}";

#[component]
pub fn CounterButton(
    /// The number, when you hold it.
    #[prop(optional)]
    value: Option<RwSignal<i32>>,
    /// Where it starts, when it keeps its own number.
    #[prop(default = 1)]
    default_value: i32,
    #[prop(default = 0)] min: i32,
    #[prop(default = 99)] max: i32,
    /// How much one press adds or takes.
    #[prop(default = 1)]
    step: i32,
    /// Called with the new number on each change.
    #[prop(optional, into)]
    on_value_change: Option<Callback<i32>>,
    /// What the control counts, for screen readers: Quantity, Guests.
    #[prop(default = "Quantity".to_string(), into)]
    label: String,
    /// Sm, Md or Lg.
    #[prop(optional)]
    size: Size,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value.clamp(min, max)));
    let roll = RwSignal::new(None::<&'static str>);
    let change = move |by: i32| {
        let now = value.get_untracked();
        let next = (now + by).clamp(min, max);
        if next == now {
            return;
        }
        roll.update(|r| {
            *r = Some(match (by > 0, *r) {
                (true, Some("up-a")) => "up-b",
                (true, _) => "up-a",
                (false, Some("down-a")) => "down-b",
                (false, _) => "down-a",
            })
        });
        value.set(next);
        if let Some(cb) = on_value_change {
            cb.run(next);
        }
    };
    let (button, text) = match size {
        Size::Xs | Size::Sm | Size::IconXs | Size::IconSm => (Size::IconSm, "min-w-6 text-[0.8rem]"),
        Size::Lg | Size::Xl | Size::IconLg | Size::IconXl => (Size::IconLg, "min-w-9 text-sm"),
        _ => (Size::Icon, "min-w-8 text-sm"),
    };
    view! {
        <div
            aria-label=label
            class=format!("inline-flex items-center rounded-control border border-border bg-background dark:border-input dark:bg-input/30 {class}")
            data-slot="counter-button"
            role="group"
        >
            <Button attr:aria-label="Decrease" disabled=Signal::derive(move || value.get() <= min) on:click=move |_| change(-step) size=button variant=Variant::Ghost>
                <Icon d=MINUS />
            </Button>
            <span
                aria-atomic="true"
                aria-live="polite"
                class=format!("group/counter grid overflow-hidden px-1 text-center font-medium tabular-nums {text}")
                data-roll=move || roll.get()
                data-slot="counter-button-value"
            >
                <style>{STYLE}</style>
                <span class="motion-safe:group-data-[roll=down-a]/counter:animate-[counter-button-down_180ms_ease-out] motion-safe:group-data-[roll=down-b]/counter:animate-[counter-button-down-again_180ms_ease-out] motion-safe:group-data-[roll=up-a]/counter:animate-[counter-button-up_180ms_ease-out] motion-safe:group-data-[roll=up-b]/counter:animate-[counter-button-up-again_180ms_ease-out]">
                    {move || value.get()}
                </span>
            </span>
            <Button attr:aria-label="Increase" disabled=Signal::derive(move || value.get() >= max) on:click=move |_| change(step) size=button variant=Variant::Ghost>
                <Icon d=PLUS />
            </Button>
        </div>
    }
}
