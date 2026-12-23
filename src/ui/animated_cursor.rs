//! Inside one area, a cursor of your own in place of the system pointer: a
//! dot that sits exactly on the pointer, and a label, a ring or a glow that
//! eases after it. Touch screens, reduced motion and forced colors keep the
//! system cursor.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// What the cursor grows over: controls, links, and anything you mark with
/// `data-cursor="interactive"`.
const INTERACTIVE: &str = "a[href], button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), label, summary, [role=\"button\"], [role=\"link\"], [role=\"checkbox\"], [role=\"radio\"], [role=\"switch\"], [role=\"tab\"], [role=\"option\"], [role=\"menuitem\"], [data-cursor=\"interactive\"]";

/// Shown while the pointer is in the area; grows in from nothing and
/// shrinks away on leave. `translate` is the position, so `scale-*` stays yours.
const PART: &str = "pointer-events-none absolute left-0 top-0 hidden opacity-0 [transform:scale(0)] transition-discrete starting:opacity-0 starting:[transform:scale(0)] group-data-active/animated-cursor:block group-data-active/animated-cursor:opacity-100 group-data-active/animated-cursor:[transform:none] motion-reduce:hidden! forced-colors:hidden!";

/// Keeps a part inside the area's box, so a label near an edge never widens the page.
const LAYER: &str = "pointer-events-none absolute inset-0 overflow-hidden rounded-[inherit]";

/// The area the custom cursor lives in. The pointer is written as two CSS
/// variables, `--animated-cursor-x` and `--animated-cursor-y`, so a move
/// redraws nothing but them.
#[component]
pub fn AnimatedCursor(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let active = RwSignal::new(false);
    let interactive = RwSignal::new(false);
    let place = |ev: &ev::PointerEvent| {
        let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
        let r = el.get_bounding_client_rect();
        let _ = el.style().set_property("--animated-cursor-x", &format!("{}px", ev.client_x() as f64 - r.left()));
        let _ = el.style().set_property("--animated-cursor-y", &format!("{}px", ev.client_y() as f64 - r.top()));
    };
    let track = move |ev: ev::PointerEvent| {
        if ev.pointer_type() == "touch" {
            return;
        }
        place(&ev);
        active.set(true);
    };
    view! {
        <div
            class=merge(
                "group/animated-cursor relative isolate motion-safe:not-forced-colors:data-active:cursor-none motion-safe:not-forced-colors:data-active:**:cursor-none",
                &class,
            )
            data-active=move || active.get().then_some("")
            data-interactive=move || interactive.get().then_some("")
            data-slot="animated-cursor"
            on:pointerenter=track
            on:pointermove=track
            on:pointerover=move |ev| {
                if ev.pointer_type() == "touch" {
                    return;
                }
                let area = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                let hit = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest(INTERACTIVE).ok().flatten());
                interactive.set(hit.zip(area).is_some_and(|(h, a)| a.contains(Some(&h))));
            }
            on:pointerleave=move |_| {
                active.set(false);
                interactive.set(false);
            }
        >
            {children()}
        </div>
    }
}

/// The cursor itself: centered on the pointer, with no lag. With no
/// children it draws a dot in the primary color. It grows over interactive
/// elements.
#[component]
pub fn Cursor(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let dot = if children.is_none() { "size-4 rounded-full bg-primary" } else { "" };
    view! {
        <div aria-hidden="true" class=LAYER data-slot="cursor-layer">
            <div
                class=merge(
                    &format!(
                        "{PART} z-20 [translate:calc(var(--animated-cursor-x,0px)_-_50%)_calc(var(--animated-cursor-y,0px)_-_50%)] transition-[opacity,transform,scale,display] duration-200 ease-out group-data-interactive/animated-cursor:scale-150 {dot}"
                    ),
                    &class,
                )
                data-slot="cursor"
            >
                {children.map(|c| c())}
            </div>
        </div>
    }
}

/// Where a follower sits around the pointer. Start and end follow the
/// reading direction.
#[allow(dead_code)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CursorAlign {
    Center,
    Top,
    TopStart,
    TopEnd,
    Bottom,
    BottomStart,
    #[default]
    BottomEnd,
    Start,
    End,
}

impl CursorAlign {
    /// The side across and down: -1 before, 0 centered, 1 after.
    fn vars(self) -> &'static str {
        match self {
            CursorAlign::Bottom => "[--cursor-follow-sx:0] [--cursor-follow-sy:1]",
            CursorAlign::BottomEnd => "[--cursor-follow-sx:1] [--cursor-follow-sy:1]",
            CursorAlign::BottomStart => "[--cursor-follow-sx:-1] [--cursor-follow-sy:1]",
            CursorAlign::Center => "[--cursor-follow-sx:0] [--cursor-follow-sy:0]",
            CursorAlign::End => "[--cursor-follow-sx:1] [--cursor-follow-sy:0]",
            CursorAlign::Start => "[--cursor-follow-sx:-1] [--cursor-follow-sy:0]",
            CursorAlign::Top => "[--cursor-follow-sx:0] [--cursor-follow-sy:-1]",
            CursorAlign::TopEnd => "[--cursor-follow-sx:1] [--cursor-follow-sy:-1]",
            CursorAlign::TopStart => "[--cursor-follow-sx:-1] [--cursor-follow-sy:-1]",
        }
    }
}

/// Trails the pointer: each move restarts an ease-out transition from where
/// it is now, so it catches up smoothly and settles when the pointer stops.
/// Set `--cursor-follow-duration` (400ms by default) for a looser or tighter trail.
#[component]
pub fn CursorFollow(
    #[prop(optional)] align: CursorAlign,
    /// The gap between the pointer and the follower's nearest edge, in pixels.
    #[prop(optional)]
    side_offset: Option<f64>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div aria-hidden="true" class=LAYER data-slot="cursor-layer">
            <div
                class=merge(
                    &format!(
                        "{PART} z-10 rtl:[--cursor-follow-dir:-1] {} [translate:calc(var(--animated-cursor-x,0px)_+_var(--cursor-follow-dir,1)_*_var(--cursor-follow-sx)_*_(50%_+_var(--cursor-follow-offset,16px))_-_50%)_calc(var(--animated-cursor-y,0px)_+_var(--cursor-follow-sy)_*_(50%_+_var(--cursor-follow-offset,16px))_-_50%)] transition-[translate,opacity,transform,scale,display] duration-[var(--cursor-follow-duration,400ms)] ease-[cubic-bezier(0.22,1,0.36,1)]",
                        align.vars()
                    ),
                    &class,
                )
                data-slot="cursor-follow"
                style=side_offset.map(|o| format!("--cursor-follow-offset:{o}px"))
            >
                {children.map(|c| c())}
            </div>
        </div>
    }
}
