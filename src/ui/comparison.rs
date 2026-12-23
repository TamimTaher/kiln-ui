//! Two layers stacked in one frame, split by a divider people drag, hover or
//! move with the arrow keys. The position is one CSS variable on the frame;
//! the layers clip to it.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// How a pointer moves the divider.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ComparisonMode {
    /// While pressed: a click jumps it there.
    #[default]
    Drag,
    /// Following a mouse with no press. Touch still drags.
    Hover,
}

#[derive(Clone, Copy)]
struct Ctx {
    value: RwSignal<f64>,
    mode: ComparisonMode,
    step: f64,
}

fn rtl(el: &web_sys::Element) -> bool {
    el.matches(":dir(rtl)").unwrap_or(false)
}

/// The frame. The start item shows on the divider's start side, the end
/// item on its end side.
#[component]
pub fn Comparison(
    /// The divider's position, in percent from the start edge. Pass your own
    /// signal to read or set it.
    #[prop(optional, into)]
    value: Option<RwSignal<f64>>,
    /// Where the divider starts, when `value` isn't given.
    #[prop(default = 50.0)]
    default_value: f64,
    #[prop(optional)] mode: ComparisonMode,
    /// How far an arrow key moves the divider, in percent; Shift, Page Up and
    /// Page Down move ten times as far.
    #[prop(default = 1.0)]
    step: f64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    provide_context(Ctx { value, mode, step });
    let pressed = RwSignal::new(false);
    let follow = move |ev: &ev::PointerEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let r = el.get_bounding_client_rect();
        let x = ev.client_x() as f64;
        let at = if rtl(&el) { r.right() - x } else { x - r.left() };
        value.set((at / r.width().max(1.0) * 100.0).clamp(0.0, 100.0));
    };
    let hover = move |ev: &ev::PointerEvent| mode == ComparisonMode::Hover && ev.pointer_type() == "mouse";
    view! {
        <div
            class=merge("group/comparison relative isolate aspect-video w-full touch-pan-y select-none overflow-hidden data-dragging:cursor-grabbing", &class)
            data-dragging=move || pressed.get().then_some("")
            data-mode=if mode == ComparisonMode::Hover { "hover" } else { "drag" }
            data-slot="comparison"
            style=move || format!("--comparison-position:{}%", value.get().clamp(0.0, 100.0))
            on:pointerdown=move |ev| {
                if ev.button() != 0 || hover(&ev) {
                    return;
                }
                if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                    let _ = el.set_pointer_capture(ev.pointer_id());
                }
                pressed.set(true);
                follow(&ev);
            }
            on:pointermove=move |ev| {
                if pressed.get_untracked() || hover(&ev) {
                    follow(&ev);
                }
            }
            on:pointerup=move |_| pressed.set(false)
            on:lostpointercapture=move |_| pressed.set(false)
        >
            {children()}
        </div>
    }
}

/// The divider's side a layer shows on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ComparisonSide {
    Start,
    End,
}

/// One layer, clipped to its side of the divider.
#[component]
pub fn ComparisonItem(position: ComparisonSide, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let clip = match position {
        ComparisonSide::End => "[clip-path:inset(0_0_0_var(--comparison-position))] rtl:[clip-path:inset(0_var(--comparison-position)_0_0)]",
        ComparisonSide::Start => "[clip-path:inset(0_calc(100%-var(--comparison-position))_0_0)] rtl:[clip-path:inset(0_0_0_calc(100%-var(--comparison-position)))]",
    };
    view! {
        <div
            class=merge(&format!("pointer-events-none absolute inset-0 {clip}"), &class)
            data-position=if position == ComparisonSide::Start { "start" } else { "end" }
            data-slot="comparison-item"
        >
            {children()}
        </div>
    }
}

/// The divider and the slider that moves it. Without children it draws a
/// line with a grip, the grip shown in hover mode only while focused.
#[component]
pub fn ComparisonHandle(
    /// Its name: what the two layers are.
    #[prop(into, default = "Divider position".to_string())]
    label: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let key = move |ev: ev::KeyboardEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let v = ctx.value.get_untracked();
        let by = if ev.shift_key() { ctx.step * 10.0 } else { ctx.step };
        let flip = if rtl(&el) { -1.0 } else { 1.0 };
        let next = match ev.key().as_str() {
            "ArrowDown" => v - by,
            "ArrowUp" => v + by,
            "ArrowLeft" => v - by * flip,
            "ArrowRight" => v + by * flip,
            "PageDown" => v - ctx.step * 10.0,
            "PageUp" => v + ctx.step * 10.0,
            "Home" => 0.0,
            "End" => 100.0,
            _ => return,
        };
        ev.prevent_default();
        ctx.value.set(next.clamp(0.0, 100.0));
    };
    let drag = if ctx.mode == ComparisonMode::Drag { "cursor-grab group-data-dragging/comparison:cursor-grabbing" } else { "" };
    view! {
        <div
            aria-label=label
            aria-orientation="horizontal"
            aria-valuemax="100"
            aria-valuemin="0"
            aria-valuenow=move || ctx.value.get().round()
            aria-valuetext=move || format!("{}%", ctx.value.get().round())
            class=merge(
                &format!("group/comparison-handle absolute inset-y-0 start-(--comparison-position) z-10 flex w-10 -translate-x-1/2 items-center justify-center outline-none rtl:translate-x-1/2 {drag}"),
                &class,
            )
            data-slot="comparison-handle"
            role="slider"
            tabindex="0"
            on:keydown=key
        >
            {match children {
                Some(c) => c(),
                None => view! {
                    <span aria-hidden="true" class="absolute inset-0 mx-auto w-1 bg-background shadow-xs ring-1 ring-foreground/10" data-slot="comparison-handle-line"></span>
                    <span
                        aria-hidden="true"
                        class="relative z-10 flex items-center justify-center rounded-sm bg-background px-0.5 py-1 shadow-sm group-focus-visible/comparison-handle:flex! group-focus-visible/comparison-handle:ring-[3px] group-focus-visible/comparison-handle:ring-ring/50 group-data-[mode=hover]/comparison:hidden"
                        data-slot="comparison-handle-grip"
                    >
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4 text-muted-foreground">
                            <path d="M8 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0M8 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0M8 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0M14 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0M14 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0M14 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0" />
                        </svg>
                    </span>
                }
                .into_any(),
            }}
        </div>
    }
}
