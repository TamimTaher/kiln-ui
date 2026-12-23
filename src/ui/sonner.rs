//! Toasts in the style of Sonner: mount one `Toaster`, then call `toast()`
//! from any handler. A notice slides into a corner, stacks with the others,
//! fans out on hover, and clears itself after four seconds.
//!
//! The stacking, sliding and fading are Sonner's own CSS (MIT), carried in
//! `STYLE` below and keyed to the same `data-` attributes.

use leptos::ev;
use leptos::html::Li;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// Where a stack of toasts sits.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash, Debug)]
pub enum ToastPosition {
    TopLeft,
    TopCenter,
    TopRight,
    BottomLeft,
    BottomCenter,
    #[default]
    BottomRight,
}

impl ToastPosition {
    fn y(self) -> &'static str {
        match self {
            Self::TopLeft | Self::TopCenter | Self::TopRight => "top",
            _ => "bottom",
        }
    }

    fn x(self) -> &'static str {
        match self {
            Self::TopLeft | Self::BottomLeft => "left",
            Self::TopCenter | Self::BottomCenter => "center",
            _ => "right",
        }
    }
}

/// What happened, which picks the icon.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    /// Spins and never times out; resolve it with `success` or `error`.
    Loading,
}

impl ToastKind {
    fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Loading => "loading",
        }
    }

    fn icon(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Success => Some("M22 12a10 10 0 1 1-20 0a10 10 0 0 1 20 0zM9 12l2 2 4-4"),
            Self::Info => Some("M22 12a10 10 0 1 1-20 0a10 10 0 0 1 20 0zM12 16v-4M12 8h.01"),
            Self::Warning => Some("m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01"),
            Self::Error => Some("M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586zM15 9l-6 6M9 9l6 6"),
            Self::Loading => Some("M21 12a9 9 0 1 1-6.219-8.56"),
        }
    }
}

type Action = (String, Arc<dyn Fn() + Send + Sync>);

#[derive(Clone)]
struct Item {
    id: u64,
    kind: ToastKind,
    title: String,
    description: Option<String>,
    action: Option<Action>,
    duration: f64,
    position: Option<ToastPosition>,
    removed: bool,
}

/// A running timer: what's left of it, and its handle while it ticks.
struct Timer {
    left: f64,
    started: f64,
    handle: Option<TimeoutHandle>,
}

const DURATION: f64 = 4000.0;
const GAP: f64 = 14.0;
/// How long a removed toast stays to play its exit.
const UNMOUNT_MS: u64 = 200;

thread_local! {
    // One queue for the page: every Toaster shows every toast.
    static TOASTS: ArcRwSignal<Vec<Item>> = ArcRwSignal::new(Vec::new());
    static TIMERS: RefCell<HashMap<u64, Timer>> = RefCell::new(HashMap::new());
    /// Hovered or expanded toasters, plus a hidden tab. Timers run at 0.
    static PAUSED: Cell<u32> = const { Cell::new(0) };
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

fn store() -> ArcRwSignal<Vec<Item>> {
    TOASTS.with(Clone::clone)
}

fn now() -> f64 {
    web_sys::js_sys::Date::now()
}

fn edit(id: u64, f: impl FnOnce(&mut Item)) {
    store().update(|list| {
        if let Some(item) = list.iter_mut().find(|t| t.id == id) {
            f(item);
        }
    });
}

fn schedule(id: u64, timer: &mut Timer) {
    timer.started = now();
    timer.handle = set_timeout_with_handle(move || dismiss(id), std::time::Duration::from_millis(timer.left.max(0.0) as u64)).ok();
}

/// (Re)starts a toast's timer, unless it's loading.
fn start_timer(id: u64, ms: f64) {
    TIMERS.with(|timers| {
        let mut timers = timers.borrow_mut();
        if let Some(handle) = timers.remove(&id).and_then(|t| t.handle) {
            handle.clear();
        }
        let mut timer = Timer { left: ms, started: now(), handle: None };
        if PAUSED.with(Cell::get) == 0 {
            schedule(id, &mut timer);
        }
        timers.insert(id, timer);
    });
}

fn pause() {
    let was = PAUSED.with(|p| p.replace(p.get() + 1));
    if was == 0 {
        TIMERS.with(|timers| {
            for timer in timers.borrow_mut().values_mut() {
                if let Some(handle) = timer.handle.take() {
                    handle.clear();
                    timer.left -= now() - timer.started;
                }
            }
        });
    }
}

fn resume() {
    let left = PAUSED.with(|p| {
        p.set(p.get().saturating_sub(1));
        p.get()
    });
    if left == 0 {
        TIMERS.with(|timers| {
            for (id, timer) in timers.borrow_mut().iter_mut() {
                schedule(*id, timer);
            }
        });
    }
}

/// Slides a toast out and drops it.
pub fn dismiss(id: u64) {
    TIMERS.with(|timers| {
        if let Some(handle) = timers.borrow_mut().remove(&id).and_then(|t| t.handle) {
            handle.clear();
        }
    });
    edit(id, |item| item.removed = true);
    set_timeout(move || store().update(|list| list.retain(|t| t.id != id)), std::time::Duration::from_millis(UNMOUNT_MS));
}

fn push(kind: ToastKind, title: String) -> ToastHandle {
    let id = NEXT_ID.with(|n| n.replace(n.get() + 1));
    // Newest first: index 0 is the toast in front.
    store().update(|list| {
        list.insert(0, Item { id, kind, title, description: None, action: None, duration: DURATION, position: None, removed: false })
    });
    if kind != ToastKind::Loading {
        start_timer(id, DURATION);
    }
    ToastHandle(id)
}

/// Shows a toast with a title and no icon.
pub fn toast(title: impl Into<String>) -> ToastHandle {
    push(ToastKind::Default, title.into())
}

/// Typed toasts, each with the icon for its outcome: `toast::success("Saved")`.
pub mod toast {
    use super::{push, ToastHandle, ToastKind};

    pub fn success(title: impl Into<String>) -> ToastHandle {
        push(ToastKind::Success, title.into())
    }
    pub fn info(title: impl Into<String>) -> ToastHandle {
        push(ToastKind::Info, title.into())
    }
    pub fn warning(title: impl Into<String>) -> ToastHandle {
        push(ToastKind::Warning, title.into())
    }
    pub fn error(title: impl Into<String>) -> ToastHandle {
        push(ToastKind::Error, title.into())
    }
    /// A spinning toast that stays until you resolve it.
    pub fn loading(title: impl Into<String>) -> ToastHandle {
        push(ToastKind::Loading, title.into())
    }
}

/// A toast on screen. Its methods change it in place.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ToastHandle(pub u64);

// A library API: an app is not expected to call every method.
#[allow(dead_code)]
impl ToastHandle {
    /// A quieter line under the title.
    pub fn description(self, text: impl Into<String>) -> Self {
        let text = text.into();
        edit(self.0, |item| item.description = Some(text));
        self
    }

    /// A button at the end. Pressing it runs `f` and closes the toast.
    pub fn action(self, label: impl Into<String>, f: impl Fn() + Send + Sync + 'static) -> Self {
        let label = label.into();
        edit(self.0, |item| item.action = Some((label, Arc::new(f))));
        self
    }

    /// How long it stays, in milliseconds. 4000 unless set.
    pub fn duration(self, ms: u32) -> Self {
        edit(self.0, |item| item.duration = ms.into());
        start_timer(self.0, ms.into());
        self
    }

    /// Opens its own stack in another corner.
    pub fn position(self, position: ToastPosition) -> Self {
        edit(self.0, |item| item.position = Some(position));
        self
    }

    /// Turns a loading toast into a success.
    pub fn success(self, title: impl Into<String>) -> Self {
        self.resolve(ToastKind::Success, title.into())
    }

    /// Turns a loading toast into an error.
    pub fn error(self, title: impl Into<String>) -> Self {
        self.resolve(ToastKind::Error, title.into())
    }

    fn resolve(self, kind: ToastKind, title: String) -> Self {
        let mut duration = DURATION;
        edit(self.0, |item| {
            item.kind = kind;
            item.title = title;
            duration = item.duration;
        });
        start_timer(self.0, duration);
        self
    }

    pub fn dismiss(self) {
        dismiss(self.0);
    }
}

/// Where toasts show. Mount one near the root; every `toast()` call lands
/// in it, in `position` unless the toast picks its own.
#[component]
pub fn Toaster(
    #[prop(optional)] position: ToastPosition,
    /// How many stay visible in the stack.
    #[prop(default = 3)]
    visible_toasts: usize,
) -> impl IntoView {
    let toasts = store();
    let expanded = RwSignal::new(false);
    // Each toast's own height, measured once it renders.
    let heights = RwSignal::new(HashMap::<u64, f64>::new());
    let section = NodeRef::<leptos::html::Section>::new();

    // Hovered or expanded, the timers wait.
    Effect::new(move |was: Option<bool>| {
        let now = expanded.get();
        match (was.unwrap_or(false), now) {
            (false, true) => pause(),
            (true, false) => resume(),
            _ => {}
        }
        now
    });
    on_cleanup(move || {
        if expanded.get_untracked() {
            resume();
        }
    });

    // Alt+T opens the stack and moves focus into it; Escape folds it back.
    let keys = window_event_listener(ev::keydown, move |ev| {
        let Some(section) = section.get_untracked() else { return };
        if ev.alt_key() && ev.code() == "KeyT" {
            if let Ok(Some(list)) = section.query_selector("ol") {
                ev.prevent_default();
                expanded.set(true);
                let _ = list.unchecked_into::<web_sys::HtmlElement>().focus();
            }
        } else if ev.key() == "Escape" {
            let inside = document().active_element().is_some_and(|el| section.contains(Some(el.as_ref())));
            if inside {
                expanded.set(false);
            }
        }
    });
    // A hidden tab holds the timers too.
    let hidden = RwSignal::new(false);
    let visibility = window_event_listener_untyped("visibilitychange", move |_| {
        let now = document().hidden();
        if now != hidden.get_untracked() {
            hidden.set(now);
            if now {
                pause()
            } else {
                resume()
            }
        }
    });
    on_cleanup(move || {
        keys.remove();
        visibility.remove();
        if hidden.get_untracked() {
            resume();
        }
    });

    let positions = {
        let toasts = toasts.clone();
        move || {
            let mut found: Vec<ToastPosition> = Vec::new();
            for item in toasts.get().iter() {
                let at = item.position.unwrap_or(position);
                if !found.contains(&at) {
                    found.push(at);
                }
            }
            found
        }
    };

    view! {
        <style>{STYLE}</style>
        // Out of the flow, so it takes no room (or gap) beside its siblings;
        // the stacks inside are `fixed`.
        <section
            node_ref=section
            class="absolute"
            aria-label="Notifications alt+T"
            tabindex="-1"
            aria-live="polite"
            aria-relevant="additions text"
            aria-atomic="false"
        >
            <For each=positions key=|at| *at children=move |at| stack(at, position, toasts.clone(), expanded, heights, visible_toasts) />
        </section>
    }
}

/// The ids in one stack, newest first, with whether each is leaving.
fn ids_at(toasts: &ArcRwSignal<Vec<Item>>, at: ToastPosition, default: ToastPosition) -> Vec<(u64, bool)> {
    toasts.with(|list| list.iter().filter(|t| t.position.unwrap_or(default) == at).map(|t| (t.id, t.removed)).collect())
}

fn stack(
    at: ToastPosition,
    default: ToastPosition,
    toasts: ArcRwSignal<Vec<Item>>,
    expanded: RwSignal<bool>,
    heights: RwSignal<HashMap<u64, f64>>,
    visible: usize,
) -> impl IntoView {
    let front_height = {
        let toasts = toasts.clone();
        move || {
            let front = ids_at(&toasts, at, default).into_iter().find(|(_, removed)| !removed);
            front.and_then(|(id, _)| heights.with(|h| h.get(&id).copied())).unwrap_or(0.0)
        }
    };
    let ids = {
        let toasts = toasts.clone();
        move || ids_at(&toasts, at, default).into_iter().map(|(id, _)| id).collect::<Vec<_>>()
    };
    view! {
        <ol
            dir="ltr"
            tabindex="-1"
            class="toaster group"
            data-sonner-toaster="true"
            data-y-position=at.y()
            data-x-position=at.x()
            style=move || format!(
                "--front-toast-height:{}px;--width:356px;--gap:{GAP}px;--border-radius:var(--radius);--normal-bg:var(--card);--normal-border:var(--border);--normal-text:var(--foreground);--offset-top:24px;--offset-right:24px;--offset-bottom:24px;--offset-left:24px;--mobile-offset-top:16px;--mobile-offset-right:16px;--mobile-offset-bottom:16px;--mobile-offset-left:16px",
                front_height(),
            )
            on:mousemove=move |_| if !expanded.get_untracked() { expanded.set(true) }
            on:mouseleave=move |_| expanded.set(false)
        >
            <For each=ids key=|id| *id children=move |id| item(id, at, default, toasts.clone(), expanded, heights, visible) />
        </ol>
    }
}

fn item(
    id: u64,
    at: ToastPosition,
    default: ToastPosition,
    toasts: ArcRwSignal<Vec<Item>>,
    expanded: RwSignal<bool>,
    heights: RwSignal<HashMap<u64, f64>>,
    visible: usize,
) -> impl IntoView {
    let node = NodeRef::<Li>::new();
    let mounted = RwSignal::new(false);
    let data = {
        let toasts = toasts.clone();
        Memo::new(move |_| {
            toasts.with(|list| {
                list.iter().find(|t| t.id == id).map(|t| (t.kind, t.title.clone(), t.description.clone(), t.action.as_ref().map(|(label, _)| label.clone()), t.removed))
            })
        })
    };
    let list = {
        let toasts = toasts.clone();
        Memo::new(move |_| ids_at(&toasts, at, default))
    };
    let index = move || list.with(|l| l.iter().position(|(i, _)| *i == id).unwrap_or(0));
    let removed = move || data.with(|d| d.as_ref().is_none_or(|d| d.4));
    // How far up the stack it sits when fanned out: the toasts in front of
    // it, which stop counting once they're leaving.
    let last_offset = StoredValue::new(0.0);
    let offset = move || {
        if removed() {
            return last_offset.get_value();
        }
        let live: Vec<u64> = list.with(|l| l.iter().filter(|(_, r)| !r).map(|(i, _)| *i).collect());
        let at = live.iter().position(|i| *i == id).unwrap_or(0);
        let before: f64 = heights.with(|h| live[..at].iter().map(|i| h.get(i).copied().unwrap_or(0.0)).sum());
        let offset = at as f64 * GAP + before;
        last_offset.set_value(offset);
        offset
    };

    // Measures its natural height whenever its text changes, then slides in.
    Effect::new(move |_| {
        data.track();
        let Some(li) = node.get() else { return };
        let style = web_sys::HtmlElement::style(&li);
        let set = style.get_property_value("height").unwrap_or_default();
        let _ = style.set_property("height", "auto");
        let height = li.get_bounding_client_rect().height();
        let _ = style.set_property("height", &set);
        heights.update(|h| {
            h.insert(id, height);
        });
        if !mounted.get_untracked() {
            request_animation_frame(move || mounted.set(true));
        }
    });
    on_cleanup(move || {
        heights.update(|h| {
            h.remove(&id);
        });
    });

    let run_action = move |_| {
        let action = toasts.with(|list| list.iter().find(|t| t.id == id).and_then(|t| t.action.as_ref().map(|(_, f)| f.clone())));
        if let Some(action) = action {
            action();
        }
        dismiss(id);
    };
    let kind = move || data.with(|d| d.as_ref().map(|d| d.0).unwrap_or_default());

    view! {
        <li
            node_ref=node
            tabindex="0"
            data-sonner-toast=""
            data-styled="true"
            data-swiping="false"
            data-swipe-out="false"
            data-type=move || kind().name()
            data-mounted=move || mounted.get().to_string()
            data-promise=move || (kind() == ToastKind::Loading).to_string()
            data-removed=move || removed().to_string()
            data-visible=move || (index() < visible).to_string()
            data-y-position=at.y()
            data-x-position=at.x()
            data-index=index
            data-front=move || (index() == 0).to_string()
            data-expanded=move || expanded.get().to_string()
            style=move || {
                let i = index();
                let h = heights.with(|h| h.get(&id).copied().unwrap_or(0.0));
                format!("--index:{i};--toasts-before:{i};--z-index:{};--offset:{}px;--initial-height:{h}px", list.with(Vec::len) - i, offset())
            }
        >
            {move || kind().icon().map(|d| {
                let spin = kind() == ToastKind::Loading;
                view! {
                    <div data-icon="">
                        <svg
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="2"
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            aria-hidden="true"
                            class=if spin { "size-4 animate-spin motion-reduce:animate-none" } else { "size-4" }
                        >
                            <path d=d />
                        </svg>
                    </div>
                }
            })}
            <div data-content="">
                <div data-title="">{move || data.with(|d| d.as_ref().map(|d| d.1.clone()))}</div>
                {move || data.with(|d| d.as_ref().and_then(|d| d.2.clone())).map(|text| view! { <div data-description="">{text}</div> })}
            </div>
            {move || data.with(|d| d.as_ref().and_then(|d| d.3.clone())).map(|label| {
                let run_action = run_action.clone();
                view! { <button data-button="true" data-action="true" on:click=run_action>{label}</button> }
            })}
        </li>
    }
}

const STYLE: &str = r#"
[data-sonner-toaster][dir=ltr]{--toast-icon-margin-start:-3px;--toast-icon-margin-end:4px;--toast-svg-margin-start:-1px;--toast-svg-margin-end:0px;--toast-button-margin-start:auto;--toast-button-margin-end:0}
[data-sonner-toaster][dir=rtl]{--toast-icon-margin-start:4px;--toast-icon-margin-end:-3px;--toast-svg-margin-start:0px;--toast-svg-margin-end:-1px;--toast-button-margin-start:0;--toast-button-margin-end:auto}
[data-sonner-toaster]{position:fixed;width:var(--width);font-family:ui-sans-serif,system-ui,-apple-system,BlinkMacSystemFont,Segoe UI,Roboto,Helvetica Neue,Arial,Noto Sans,sans-serif,Apple Color Emoji,Segoe UI Emoji,Segoe UI Symbol,Noto Color Emoji;box-sizing:border-box;padding:0;margin:0;list-style:none;outline:0;z-index:999999999;transition:transform .4s ease}
[data-sonner-toaster][data-x-position=right]{right:var(--offset-right)}
[data-sonner-toaster][data-x-position=left]{left:var(--offset-left)}
[data-sonner-toaster][data-x-position=center]{left:50%;transform:translateX(-50%)}
[data-sonner-toaster][data-y-position=top]{top:var(--offset-top)}
[data-sonner-toaster][data-y-position=bottom]{bottom:var(--offset-bottom)}
[data-sonner-toast]{--y:translateY(100%);--lift-amount:calc(var(--lift) * var(--gap));z-index:var(--z-index);position:absolute;opacity:0;transform:var(--y);touch-action:none;transition:transform .4s,opacity .4s,height .4s,box-shadow .2s;box-sizing:border-box;outline:0;overflow-wrap:anywhere}
[data-sonner-toast][data-styled=true]{padding:16px;background:var(--normal-bg);border:1px solid var(--normal-border);color:var(--normal-text);border-radius:var(--border-radius);box-shadow:0 4px 12px rgba(0,0,0,.1);width:var(--width);font-size:13px;display:flex;align-items:center;gap:6px}
[data-sonner-toast]:focus-visible{box-shadow:0 4px 12px rgba(0,0,0,.1),0 0 0 2px rgba(0,0,0,.2)}
[data-sonner-toast][data-y-position=top]{top:0;--y:translateY(-100%);--lift:1;--lift-amount:calc(1 * var(--gap))}
[data-sonner-toast][data-y-position=bottom]{bottom:0;--y:translateY(100%);--lift:-1;--lift-amount:calc(var(--lift) * var(--gap))}
[data-sonner-toast][data-styled=true] [data-description]{font-weight:400;line-height:1.4;color:#3f3f3f}
.dark [data-sonner-toaster] [data-description]{color:#e8e8e8}
[data-sonner-toast][data-styled=true] [data-title]{font-weight:500;line-height:1.5;color:inherit}
[data-sonner-toast][data-styled=true] [data-icon]{display:flex;height:16px;width:16px;position:relative;justify-content:flex-start;align-items:center;flex-shrink:0;margin-left:var(--toast-icon-margin-start);margin-right:var(--toast-icon-margin-end)}
[data-sonner-toast][data-promise=true] [data-icon]>svg{opacity:0;transform:scale(.8);transform-origin:center;animation:sonner-fade-in .3s ease forwards}
[data-sonner-toast][data-styled=true] [data-icon]>*{flex-shrink:0}
[data-sonner-toast][data-styled=true] [data-icon] svg{margin-left:var(--toast-svg-margin-start);margin-right:var(--toast-svg-margin-end)}
[data-sonner-toast][data-styled=true] [data-content]{display:flex;flex-direction:column;gap:2px;flex:1;min-width:0}
[data-sonner-toast][data-styled=true] [data-button]{border-radius:4px;padding-left:8px;padding-right:8px;height:24px;font-size:12px;color:var(--normal-bg);background:var(--normal-text);margin-left:var(--toast-button-margin-start);margin-right:var(--toast-button-margin-end);border:none;font-weight:500;cursor:pointer;outline:0;display:flex;align-items:center;flex-shrink:0;transition:opacity .4s,box-shadow .2s}
[data-sonner-toast][data-styled=true] [data-button]:focus-visible{box-shadow:0 0 0 2px rgba(0,0,0,.4)}
[data-sonner-toast][data-swiping=false][data-removed=true]::before{content:'';position:absolute;inset:0;transform:scaleY(2)}
[data-sonner-toast][data-expanded=true]::after{content:'';position:absolute;left:0;height:calc(var(--gap) + 1px);bottom:100%;width:100%}
[data-sonner-toast][data-mounted=true]{--y:translateY(0);opacity:1}
[data-sonner-toast][data-expanded=false][data-front=false]{--scale:var(--toasts-before) * 0.05 + 1;--y:translateY(calc(var(--lift-amount) * var(--toasts-before))) scale(calc(-1 * var(--scale)));height:var(--front-toast-height)}
[data-sonner-toast]>*{transition:opacity .4s}
[data-sonner-toast][data-x-position=right]{right:0}
[data-sonner-toast][data-x-position=left]{left:0}
[data-sonner-toast][data-expanded=false][data-front=false][data-styled=true]>*{opacity:0}
[data-sonner-toast][data-visible=false]{opacity:0;pointer-events:none}
[data-sonner-toast][data-mounted=true][data-expanded=true]{--y:translateY(calc(var(--lift) * var(--offset)));height:var(--initial-height)}
[data-sonner-toast][data-removed=true][data-front=true]{--y:translateY(calc(var(--lift) * -100%));opacity:0}
[data-sonner-toast][data-removed=true][data-front=false][data-expanded=true]{--y:translateY(calc(var(--lift) * var(--offset) + var(--lift) * -100%));opacity:0}
[data-sonner-toast][data-removed=true][data-front=false][data-expanded=false]{--y:translateY(40%);opacity:0;transition:transform .5s,opacity .2s}
[data-sonner-toast][data-removed=true][data-front=false]::before{height:calc(var(--initial-height) + 20%)}
@media (max-width:600px){[data-sonner-toaster]{position:fixed;right:var(--mobile-offset-right);left:var(--mobile-offset-left);width:100%}[data-sonner-toaster] [data-sonner-toast]{left:0;right:0;width:calc(100% - var(--mobile-offset-left) * 2)}[data-sonner-toaster][data-x-position=left]{left:var(--mobile-offset-left)}[data-sonner-toaster][data-y-position=bottom]{bottom:var(--mobile-offset-bottom)}[data-sonner-toaster][data-y-position=top]{top:var(--mobile-offset-top)}[data-sonner-toaster][data-x-position=center]{left:var(--mobile-offset-left);right:var(--mobile-offset-right);transform:none}}
@keyframes sonner-fade-in{0%{opacity:0;transform:scale(.8)}100%{opacity:1;transform:scale(1)}}
@media (prefers-reduced-motion){[data-sonner-toast],[data-sonner-toast]>*{transition:none!important;animation:none!important}}
"#;
