//! A track with a handle to drag from one end to the other, for actions
//! a stray tap must not start: pay, power off, delete an account. Letting
//! go short of the end sends the handle back. The handle is a slider to
//! assistive tech, so the arrow keys move it and End takes it all the
//! way. Pointer capture keeps the drag going outside the track. With
//! reduced motion the handle returns at once.

use super::icon::Icon;
use crate::icons::{CHECK, CHEVRON_RIGHT};
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// The handle's width plus the track's padding on both sides, in px.
const HANDLE_ROOM: f64 = 40.0;
/// Let go past this share of the way and it counts.
const ENOUGH: f64 = 0.92;

#[component]
pub fn SlideToConfirmButton(
    /// Whether it's confirmed, when you hold that. Set it false to send
    /// the handle back for another go.
    #[prop(optional)]
    confirmed: Option<RwSignal<bool>>,
    /// Runs once, when the handle reaches the end.
    #[prop(optional, into)]
    on_confirm: Option<Callback<()>>,
    /// The words on the track; they name the handle too.
    #[prop(default = "Slide to confirm".to_string(), into)]
    label: String,
    /// The words once it's confirmed.
    #[prop(default = "Confirmed".to_string(), into)]
    confirmed_label: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Classes for the track: its width, mostly. 16rem wide by default.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let confirmed = confirmed.unwrap_or_else(|| RwSignal::new(false));
    // How far along the handle is, 0 to 1.
    let ratio = RwSignal::new(0.0);
    let dragging = RwSignal::new(false);
    // The pointer's x and the ratio where the drag began.
    let origin = StoredValue::new((0.0, 0.0));
    let track = NodeRef::<leptos::html::Div>::new();
    let blocked = move || disabled.get().unwrap_or(false) || confirmed.get_untracked();
    // You sent it back: the handle goes home.
    Effect::new(move |_| {
        if !confirmed.get() {
            ratio.set(0.0);
        }
    });
    let settle = move || {
        if ratio.get_untracked() >= ENOUGH {
            ratio.set(1.0);
            confirmed.set(true);
            if let Some(cb) = on_confirm {
                cb.run(());
            }
        } else {
            ratio.set(0.0);
        }
    };
    let pointer_down = move |ev: ev::PointerEvent| {
        if blocked() || ev.button() != 0 {
            return;
        }
        if let Some(handle) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = handle.set_pointer_capture(ev.pointer_id());
        }
        origin.set_value((ev.client_x() as f64, ratio.get_untracked()));
        dragging.set(true);
    };
    let pointer_move = move |ev: ev::PointerEvent| {
        if !dragging.get_untracked() {
            return;
        }
        let Some(track) = track.get_untracked() else { return };
        let travel = (track.client_width() as f64 - HANDLE_ROOM).max(1.0);
        let (x, from) = origin.get_value();
        ratio.set((from + (ev.client_x() as f64 - x) / travel).clamp(0.0, 1.0));
    };
    let pointer_up = move |_: ev::PointerEvent| {
        if dragging.get_untracked() {
            dragging.set(false);
            settle();
        }
    };
    let key_down = move |ev: ev::KeyboardEvent| {
        if blocked() {
            return;
        }
        let now = ratio.get_untracked();
        let next = match ev.key().as_str() {
            "ArrowRight" | "ArrowUp" => now + 0.2,
            "ArrowLeft" | "ArrowDown" => now - 0.2,
            "Home" => 0.0,
            "End" => 1.0,
            _ => return,
        };
        ev.prevent_default();
        ratio.set(next.clamp(0.0, 1.0));
        if next >= ENOUGH {
            settle();
        }
    };
    // Focus moved on with the handle part way: nothing was confirmed.
    let blur = move |_| {
        if !confirmed.get_untracked() {
            ratio.set(0.0);
        }
    };
    let spoken = StoredValue::new((label.clone(), confirmed_label.clone()));
    view! {
        // ponytail: left to right only; mirror the drag and `left` for RTL when a right-to-left app needs it.
        <div
            aria-disabled=move || disabled.get().unwrap_or(false).then_some("true")
            class=format!("group/slide relative h-10 w-64 select-none overflow-hidden rounded-full border border-border bg-muted aria-disabled:pointer-events-none aria-disabled:opacity-50 {class}")
            data-dragging=move || dragging.get().then_some("")
            data-slot="slide-to-confirm-button"
            data-state=move || if confirmed.get() { "confirmed" } else { "idle" }
            dir="ltr"
            node_ref=track
        >
            <span
                aria-hidden="true"
                class="absolute inset-y-0 left-0 rounded-full bg-primary/15 transition-[width,background-color] duration-300 ease-out group-data-dragging/slide:transition-none group-data-[state=confirmed]/slide:bg-primary motion-reduce:transition-none"
                data-slot="slide-to-confirm-button-fill"
                style:width=move || format!("calc({r} * (100% - 2.5rem) + 2.5rem)", r = ratio.get())
            ></span>
            <span
                aria-hidden="true"
                class="pointer-events-none absolute inset-0 grid place-items-center ps-8 text-sm font-medium text-muted-foreground group-data-[state=confirmed]/slide:ps-0 group-data-[state=confirmed]/slide:pe-8 group-data-[state=confirmed]/slide:text-primary-foreground"
                style:opacity=move || if confirmed.get() { "1".to_string() } else { format!("{:.2}", (1.0 - ratio.get() * 1.6).max(0.0)) }
            >
                {move || if confirmed.get() { confirmed_label.clone() } else { label.clone() }}
            </span>
            <div
                aria-disabled=move || blocked().then_some("true")
                aria-label=move || spoken.with_value(|s| s.0.clone())
                aria-valuemax="100"
                aria-valuemin="0"
                aria-valuenow=move || (ratio.get() * 100.0).round() as i32
                aria-valuetext=move || if confirmed.get() { spoken.with_value(|s| s.1.clone()) } else { format!("{:.0}%", ratio.get() * 100.0) }
                class="absolute top-[3px] grid size-8 cursor-grab touch-none place-items-center rounded-full bg-primary text-primary-foreground shadow-sm outline-none transition-[left] duration-300 ease-out focus-visible:ring-3 focus-visible:ring-ring/50 group-data-dragging/slide:cursor-grabbing group-data-dragging/slide:transition-none group-data-[state=confirmed]/slide:cursor-default group-data-[state=confirmed]/slide:bg-background group-data-[state=confirmed]/slide:text-foreground motion-reduce:transition-none [&_svg]:size-4"
                data-slot="slide-to-confirm-button-handle"
                on:blur=blur
                on:keydown=key_down
                on:pointercancel=pointer_up
                on:pointerdown=pointer_down
                on:pointermove=pointer_move
                on:pointerup=pointer_up
                role="slider"
                style:left=move || format!("calc(3px + {r} * (100% - 2.5rem))", r = ratio.get())
                tabindex=move || if disabled.get().unwrap_or(false) { "-1" } else { "0" }
            >
                {move || if confirmed.get() { view! { <Icon d=CHECK /> } } else { view! { <Icon d=CHEVRON_RIGHT /> } }}
            </div>
            <span class="sr-only" data-slot="slide-to-confirm-button-status" role="status">
                {move || confirmed.get().then(|| spoken.with_value(|s| s.1.clone()))}
            </span>
        </div>
    }
}
