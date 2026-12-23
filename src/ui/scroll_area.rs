//! A box of set height or width that scrolls its own content, with a thin
//! drawn scrollbar in place of the browser's.

use super::class::merge;
use leptos::ev;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum ScrollBarOrientation {
    #[default]
    Vertical,
    Horizontal,
}

/// Scroll position and sizes, read whenever the box scrolls or resizes.
#[derive(Clone, Copy, Default, PartialEq)]
struct Metrics {
    top: f64,
    height: f64,
    view_height: f64,
    left: f64,
    width: f64,
    view_width: f64,
}

#[derive(Clone, Copy)]
struct Ctx {
    viewport: NodeRef<Div>,
    metrics: RwSignal<Metrics>,
}

impl Ctx {
    fn measure(&self) {
        if let Some(v) = self.viewport.get_untracked() {
            self.metrics.set(Metrics {
                top: v.scroll_top() as f64,
                height: v.scroll_height() as f64,
                view_height: v.client_height() as f64,
                left: v.scroll_left() as f64,
                width: v.scroll_width() as f64,
                view_width: v.client_width() as f64,
            });
        }
    }
}

/// The box. It draws a vertical bar by itself; add a `ScrollBar` with
/// `Horizontal` for content wider than it. When its content overflows, the
/// box joins the tab order so the keys can scroll it.
#[component]
pub fn ScrollArea(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = Ctx { viewport: NodeRef::new(), metrics: RwSignal::new(Metrics::default()) };
    provide_context(ctx);
    // Content can grow after the first paint (an image loading), so watch
    // the viewport and what's in it.
    Effect::new(move |_| {
        let Some(viewport) = ctx.viewport.get() else { return };
        ctx.measure();
        let callback = Closure::<dyn Fn()>::new(move || ctx.measure());
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&viewport);
            if let Some(content) = viewport.first_element_child() {
                observer.observe(&content);
            }
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
    });
    let overflowing = move || ctx.metrics.with(|m| m.height > m.view_height + 0.5 || m.width > m.view_width + 0.5);
    view! {
        <div data-slot="scroll-area" class=merge("relative flex flex-col overflow-hidden", &class)>
            <div
                node_ref=ctx.viewport
                data-slot="scroll-area-viewport"
                tabindex=move || overflowing().then_some("0")
                class="size-full min-h-0 overflow-scroll rounded-[inherit] outline-none transition-[color,box-shadow] [scrollbar-width:none] focus-visible:outline-1 focus-visible:ring-[3px] focus-visible:ring-ring/50 [&::-webkit-scrollbar]:hidden"
                on:scroll=move |_| ctx.measure()
            >
                {children()}
            </div>
            <ScrollBar />
        </div>
    }
}

/// A drawn scrollbar along one edge, there only while that way overflows.
/// Its thumb can be dragged.
#[component]
pub fn ScrollBar(#[prop(optional)] orientation: ScrollBarOrientation, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let vertical = orientation == ScrollBarOrientation::Vertical;
    let track = NodeRef::<Div>::new();
    // (scroll, view, content) along this bar's axis.
    let axis = move || ctx.metrics.with(|m| if vertical { (m.top, m.view_height, m.height) } else { (m.left, m.view_width, m.width) });
    let shown = move || {
        let (_, view, content) = axis();
        content > view + 0.5
    };
    let track_len = move || {
        track.get().map_or(0.0, |t| if vertical { t.client_height() as f64 - 2.0 } else { t.client_width() as f64 - 2.0 })
    };
    let thumb_style = move || {
        let (scroll, view, content) = axis();
        let len = track_len();
        let size = (view / content * len).max(16.0);
        // In RTL `scroll_left` runs from 0 down to negative.
        let pos = (scroll.abs() / (content - view).max(1.0)) * (len - size);
        let pos = if !vertical && scroll < 0.0 { -pos } else { pos };
        if vertical {
            format!("height:{size}px;transform:translateY({pos}px)")
        } else {
            format!("width:{size}px;transform:translateX({pos}px)")
        }
    };
    let drag = StoredValue::new(None::<(f64, f64)>);
    let down = move |ev: ev::PointerEvent| {
        ev.prevent_default();
        if let Some(t) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
            let _ = t.set_pointer_capture(ev.pointer_id());
        }
        let at = if vertical { ev.client_y() } else { ev.client_x() } as f64;
        drag.set_value(Some((at, axis().0)));
    };
    let drag_to = move |ev: ev::PointerEvent| {
        let Some((start, from)) = drag.get_value() else { return };
        let (_, view, content) = axis();
        let len = track_len();
        let size = (view / content * len).max(16.0);
        let at = if vertical { ev.client_y() } else { ev.client_x() } as f64;
        let to = from + (at - start) * (content - view) / (len - size).max(1.0);
        if let Some(v) = ctx.viewport.get_untracked() {
            if vertical {
                v.set_scroll_top(to as i32);
            } else {
                v.set_scroll_left(to as i32);
            }
        }
    };
    let up = move |_| drag.set_value(None);
    view! {
        <div
            node_ref=track
            aria-hidden="true"
            data-orientation=if vertical { "vertical" } else { "horizontal" }
            data-slot="scroll-area-scrollbar"
            style:display=move || (!shown()).then_some("none")
            class=merge(
                if vertical {
                    "absolute inset-y-0 end-0 flex h-full w-2.5 touch-none select-none border-s border-s-transparent p-px transition-colors"
                } else {
                    "absolute inset-x-0 bottom-0 flex h-2.5 touch-none select-none flex-col border-t border-t-transparent p-px transition-colors"
                },
                &class,
            )
        >
            <div
                data-slot="scroll-area-thumb"
                class=if vertical { "relative w-full flex-none rounded-full bg-border" } else { "relative h-full flex-none rounded-full bg-border" }
                style=thumb_style
                on:pointerdown=down
                on:pointermove=drag_to
                on:pointerup=up
                on:pointercancel=up
            ></div>
        </div>
    }
}
