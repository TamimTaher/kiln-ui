//! Logos, cards or short quotes that loop across a frame on their own, hold
//! still under the pointer and stay put for reduced motion. The copies that
//! close the loop are made for you, hidden from screen readers and inert.

use super::class::merge;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

/// The loop: one set of items slides by its own length plus the gap, then
/// starts again where the next copy took over.
const STYLE: &str = "@keyframes marquee-x{to{transform:translateX(calc((100% + var(--marquee-spacing)) * var(--marquee-dir)))}}@keyframes marquee-y{from{transform:translateY(calc(-100% - var(--marquee-spacing)))}to{transform:translateY(0)}}";

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum MarqueeOrientation {
    /// Side to side, toward the start edge.
    #[default]
    Horizontal,
    /// Downward.
    Vertical,
}

#[derive(Clone, Copy)]
struct Ctx {
    vertical: bool,
    reverse: bool,
    auto_fill: bool,
    speed: f64,
}

/// The frame, a region described as a marquee. Its ends fade out by a mask.
#[component]
pub fn Marquee(
    #[prop(optional)] orientation: MarqueeOrientation,
    /// Pixels a second.
    #[prop(default = 50.0)]
    speed: f64,
    /// The gap between items and between the copies, as a CSS length.
    #[prop(into, default = "16px".to_string())]
    spacing: String,
    /// Runs the other way.
    #[prop(optional)]
    reverse: bool,
    /// Adds copies whenever the frame is wider than one set, so no gap opens.
    #[prop(optional)]
    auto_fill: bool,
    /// Whether the ends fade out.
    #[prop(default = true)]
    show_edges: bool,
    /// Whether hover and focus hold the loop.
    #[prop(default = true)]
    pause_on_interaction: bool,
    /// Holds the loop, from your own control.
    #[prop(optional, into)]
    paused: Signal<bool>,
    /// What scrolls, such as Customer logos.
    #[prop(into, default = "Marquee content".to_string())]
    label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let vertical = orientation == MarqueeOrientation::Vertical;
    provide_context(Ctx { vertical, reverse, auto_fill, speed });
    let edges = match (show_edges, vertical) {
        (false, _) => "",
        (true, false) => "mask-x-from-75% motion-reduce:mask-none",
        (true, true) => "mask-y-from-75% motion-reduce:mask-none",
    };
    view! {
        <div
            aria-label=label
            aria-live="off"
            aria-roledescription="marquee"
            class=merge(&format!("group/marquee relative isolate w-full max-w-full [--marquee-dir:-1] rtl:[--marquee-dir:1] {edges}"), &class)
            data-orientation=if vertical { "vertical" } else { "horizontal" }
            data-pause-on-interaction=pause_on_interaction.then_some("")
            data-paused=move || paused.get().then_some("")
            data-slot="marquee"
            role="region"
            style=format!("--marquee-spacing:{spacing}")
        >
            <style>{STYLE}</style>
            {children()}
        </div>
    }
}

/// The viewport and the items, with the copies that close the loop.
#[component]
pub fn MarqueeContent(#[prop(optional, into)] class: String, children: ChildrenFn) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let viewport = NodeRef::<Div>::new();
    // One set's length with its trailing gap, and how many copies follow it.
    let length = RwSignal::new(0.0);
    let copies = RwSignal::new(1usize);
    Effect::new(move |_| {
        let Some(view) = viewport.get() else { return };
        let measure = {
            let view = view.clone();
            move || {
                let Some(first) = view.first_element_child().and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
                let (one, frame) = if ctx.vertical {
                    (first.offset_height() as f64, view.client_height() as f64)
                } else {
                    (first.offset_width() as f64, view.client_width() as f64)
                };
                length.set(one);
                copies.set(if ctx.auto_fill && one > 0.0 { (frame / one).ceil().max(1.0) as usize } else { 1 });
            }
        };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&view);
            if let Some(first) = view.first_element_child() {
                observer.observe(&first);
            }
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
    });
    let class = StoredValue::new(class);
    let set = move |clone: bool| {
        let style = move || {
            let seconds = (length.get() / ctx.speed.max(1.0)).max(0.1);
            let name = if ctx.vertical { "marquee-y" } else { "marquee-x" };
            format!("animation:{name} {seconds}s linear infinite{}", if ctx.reverse { " reverse" } else { "" })
        };
        view! {
            <div
                aria-hidden=clone.then_some("true")
                class=merge(
                    "flex min-w-max shrink-0 gap-(--marquee-spacing) data-[orientation=horizontal]:flex-row data-[orientation=horizontal]:pe-(--marquee-spacing) data-[orientation=vertical]:flex-col data-[orientation=vertical]:pb-(--marquee-spacing) [backface-visibility:hidden] [will-change:transform] group-data-paused/marquee:[animation-play-state:paused]! group-data-pause-on-interaction/marquee:group-hover/marquee:[animation-play-state:paused]! group-data-pause-on-interaction/marquee:group-focus-within/marquee:[animation-play-state:paused]! motion-reduce:[animation:none]! motion-reduce:data-clone:hidden!",
                    &class.get_value(),
                )
                data-clone=clone.then_some("")
                data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
                data-slot="marquee-content"
                inert=clone
                style=style
            >
                {children()}
            </div>
        }
    };
    let set_copy = set.clone();
    view! {
        <div
            node_ref=viewport
            class=if ctx.vertical { "flex max-h-[inherit] flex-col overflow-hidden motion-reduce:overflow-auto" } else { "flex overflow-hidden motion-reduce:overflow-auto" }
            data-slot="marquee-viewport"
        >
            {set(false)}
            {move || (0..copies.get()).map(|_| set_copy(true)).collect_view()}
        </div>
    }
}

/// One logo, card or quote.
#[component]
pub fn MarqueeItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div class=merge("w-full text-nowrap", &class) data-slot="marquee-item">{children()}</div> }
}
