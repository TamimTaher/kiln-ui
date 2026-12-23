//! Toast notifications: mount a `Toaster`, then call `toast::add` from any
//! handler. Each toast is a non-modal dialog at the bottom of the screen
//! that leaves on its own after five seconds, while focus stays put.

use super::button::{Button, Size, Variant};
use super::spinner::Spinner;
use leptos::ev;
use leptos::html::Div;
use leptos::portal::Portal;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::Arc;

/// What happened, which picks the icon.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum ToastType {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    /// A spinner, and no timeout until you `update` it.
    Loading,
}

impl ToastType {
    fn name(self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Success => Some("success"),
            Self::Info => Some("info"),
            Self::Warning => Some("warning"),
            Self::Error => Some("error"),
            Self::Loading => Some("loading"),
        }
    }
}

/// A button on the toast. It gets the toast's id, to close it or act on it.
#[derive(Clone)]
pub struct ToastAction {
    label: String,
    run: Arc<dyn Fn(u64) + Send + Sync>,
}

impl ToastAction {
    pub fn new(label: impl Into<String>, run: impl Fn(u64) + Send + Sync + 'static) -> Self {
        Self { label: label.into(), run: Arc::new(run) }
    }
}

/// One toast. Fill in what it needs and leave the rest to `Default`.
#[derive(Clone, Default)]
pub struct ToastOptions {
    pub title: Option<String>,
    pub description: Option<String>,
    pub kind: ToastType,
    /// An `alertdialog` that's announced at once, for failures.
    pub high_priority: bool,
    pub action: Option<ToastAction>,
    /// Adds a spring-like entrance, blur, and animated content updates.
    pub animated: bool,
    /// Shows the remaining dismissal time on timed toasts.
    pub progress_bar: bool,
}

#[derive(Clone)]
struct Item {
    id: u64,
    options: ToastOptions,
    ending: bool,
    revision: u64,
}

const TIMEOUT_MS: f64 = 5000.0;
/// How long a closing toast stays, to slide out.
const EXIT_MS: u64 = 500;
const LIMIT: usize = 3;

struct Timer {
    left: f64,
    started: f64,
    handle: Option<TimeoutHandle>,
}

thread_local! {
    // One queue for the page: every Toaster shows every toast.
    static TOASTS: ArcRwSignal<Vec<Item>> = ArcRwSignal::new(Vec::new());
    static TIMERS: RefCell<HashMap<u64, Timer>> = RefCell::new(HashMap::new());
    /// Hovered or focused viewports, and a window without focus.
    static PAUSED: ArcRwSignal<u32> = ArcRwSignal::new(0);
    static NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

fn store() -> ArcRwSignal<Vec<Item>> {
    TOASTS.with(Clone::clone)
}

fn now() -> f64 {
    web_sys::js_sys::Date::now()
}

fn schedule(id: u64, timer: &mut Timer) {
    timer.started = now();
    timer.handle = set_timeout_with_handle(move || close(id), std::time::Duration::from_millis(timer.left.max(0.0) as u64)).ok();
}

fn start_timer(id: u64, kind: ToastType) {
    TIMERS.with(|timers| {
        let mut timers = timers.borrow_mut();
        if let Some(handle) = timers.remove(&id).and_then(|t| t.handle) {
            handle.clear();
        }
        if kind == ToastType::Loading {
            return;
        }
        let mut timer = Timer { left: TIMEOUT_MS, started: now(), handle: None };
        if PAUSED.with(|paused| paused.get_untracked()) == 0 {
            schedule(id, &mut timer);
        }
        timers.insert(id, timer);
    });
}

fn pause() {
    let was_paused = PAUSED.with(|paused| {
        let count = paused.get_untracked();
        paused.set(count + 1);
        count > 0
    });
    if !was_paused {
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
    let resumed = PAUSED.with(|paused| {
        let count = paused.get_untracked();
        paused.set(count.saturating_sub(1));
        count == 1
    });
    if resumed {
        TIMERS.with(|timers| {
            for (id, timer) in timers.borrow_mut().iter_mut() {
                schedule(*id, timer);
            }
        });
    }
}

/// Shows a toast and returns its id.
pub fn add(options: ToastOptions) -> u64 {
    let id = NEXT_ID.with(|n| n.replace(n.get() + 1));
    let kind = options.kind;
    // Newest first: index 0 is the toast in front.
    store().update(|list| list.insert(0, Item { id, options, ending: false, revision: 0 }));
    start_timer(id, kind);
    id
}

/// Replaces a toast's content in place, such as a loading toast's result,
/// and starts its timer again.
pub fn update(id: u64, options: ToastOptions) {
    let kind = options.kind;
    let updated = store().try_update(|list| {
        if let Some(item) = list.iter_mut().find(|t| t.id == id && !t.ending) {
            item.options = options;
            item.revision += 1;
            return true;
        }
        false
    });
    if updated == Some(true) {
        start_timer(id, kind);
    }
}

/// Slides a toast out and drops it.
pub fn close(id: u64) {
    TIMERS.with(|timers| {
        if let Some(handle) = timers.borrow_mut().remove(&id).and_then(|t| t.handle) {
            handle.clear();
        }
    });
    store().update(|list| {
        if let Some(item) = list.iter_mut().find(|t| t.id == id) {
            item.ending = true;
        }
    });
    set_timeout(move || store().update(|list| list.retain(|t| t.id != id)), std::time::Duration::from_millis(EXIT_MS));
}

/// Where toasts show: a region at the bottom end of the screen, mounted in
/// the page body. Mount one; every `toast::add` lands in it.
#[component]
pub fn Toaster() -> impl IntoView {
    let expanded = RwSignal::new(false);
    let hovered = RwSignal::new(false);
    let focused = RwSignal::new(false);
    let heights = RwSignal::new(HashMap::<u64, f64>::new());
    let viewport = NodeRef::<Div>::new();

    Effect::new(move |_| expanded.set(hovered.get() || focused.get()));
    // Expanded, the timers wait.
    Effect::new(move |was: Option<bool>| {
        let now = expanded.get();
        match (was.unwrap_or(false), now) {
            (false, true) => pause(),
            (true, false) => resume(),
            _ => {}
        }
        now
    });
    // So do they while the window is in the background.
    let away = RwSignal::new(false);
    let blur = window_event_listener(ev::blur, move |_| {
        if !away.get_untracked() {
            away.set(true);
            pause();
        }
    });
    let focus = window_event_listener(ev::focus, move |_| {
        if away.get_untracked() {
            away.set(false);
            resume();
        }
    });
    // F6 moves focus to the toasts.
    let f6 = window_event_listener(ev::keydown, move |ev| {
        if ev.key() == "F6" && !toasts_empty() {
            if let Some(viewport) = viewport.get_untracked() {
                ev.prevent_default();
                let _ = viewport.focus();
            }
        }
    });
    on_cleanup(move || {
        blur.remove();
        focus.remove();
        f6.remove();
        if expanded.get_untracked() {
            resume();
        }
        if away.get_untracked() {
            resume();
        }
    });

    let ids = move || store().with(|list| list.iter().map(|t| t.id).collect::<Vec<_>>());
    let front_height = move || {
        let front = store().with(|list| list.iter().find(|t| !t.ending).map(|t| t.id));
        front.and_then(|id| heights.with(|h| h.get(&id).copied())).unwrap_or(0.0)
    };
    view! {
        <Portal>
            <div
                node_ref=viewport
                tabindex="-1"
                role="region"
                aria-live="polite"
                aria-atomic="false"
                aria-relevant="additions text"
                aria-label="Notifications"
                data-slot="toast-viewport"
                class="pointer-events-none fixed inset-x-4 bottom-4 z-50 mx-auto w-auto max-w-sm outline-none sm:start-auto sm:end-4 sm:mx-0 sm:w-full"
                style=move || format!("--toast-frontmost-height:{}px", front_height())
                on:mouseenter=move |_| hovered.set(true)
                on:mouseleave=move |_| hovered.set(false)
                on:focusin=move |_| focused.set(true)
                on:focusout=move |ev: ev::FocusEvent| {
                    let inside = ev
                        .related_target()
                        .and_then(|t| t.dyn_into::<web_sys::Node>().ok())
                        .zip(viewport.get_untracked())
                        .is_some_and(|(next, viewport)| viewport.contains(Some(&next)));
                    if !inside {
                        focused.set(false);
                    }
                }
            >
                <For each=ids key=|id| *id children=move |id| item(id, store(), expanded, heights) />
            </div>
        </Portal>
    }
}

fn toasts_empty() -> bool {
    store().with(Vec::is_empty)
}

fn item(id: u64, toasts: ArcRwSignal<Vec<Item>>, expanded: RwSignal<bool>, heights: RwSignal<HashMap<u64, f64>>) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let starting = RwSignal::new(true);
    let data = {
        let toasts = toasts.clone();
        Memo::new(move |_| {
            toasts.with(|list| {
                list.iter().find(|t| t.id == id).map(|t| {
                    let o = &t.options;
                    (o.kind, o.title.clone(), o.description.clone(), o.action.as_ref().map(|a| a.label.clone()), o.high_priority, t.ending, o.animated, o.progress_bar, t.revision)
                })
            })
        })
    };
    let order = {
        let toasts = toasts.clone();
        Memo::new(move |_| toasts.with(|list| list.iter().map(|t| (t.id, t.ending)).collect::<Vec<_>>()))
    };
    let index = move || order.with(|o| o.iter().position(|(i, _)| *i == id).unwrap_or(0));
    let ending = move || data.with(|d| d.as_ref().is_none_or(|d| d.5));
    // The heights of the live toasts in front of it.
    let offset = move || {
        order.with(|o| {
            let before = o.iter().take_while(|(i, _)| *i != id).filter(|(_, ending)| !ending);
            heights.with(|h| before.map(|(i, _)| h.get(i).copied().unwrap_or(0.0)).sum::<f64>())
        })
    };

    // Measures its own height whenever its content changes, then slides in.
    Effect::new(move |_| {
        data.track();
        let Some(el) = node.get() else { return };
        let style = web_sys::HtmlElement::style(&el);
        let set = style.get_property_value("height").unwrap_or_default();
        let _ = style.set_property("height", "auto");
        let height = el.get_bounding_client_rect().height();
        let _ = style.set_property("height", &set);
        heights.update(|h| {
            h.insert(id, height);
        });
        if starting.get_untracked() {
            request_animation_frame(move || starting.set(false));
        }
    });
    on_cleanup(move || {
        heights.update(|h| {
            h.remove(&id);
        });
    });

    let kind = move || data.with(|d| d.as_ref().map(|d| d.0).unwrap_or_default());
    let run_action = move |_| {
        let action = toasts.with(|list| list.iter().find(|t| t.id == id).and_then(|t| t.options.action.as_ref().map(|a| a.run.clone())));
        if let Some(action) = action {
            action(id);
        }
    };
    let behind = move || (index() > 0 && !expanded.get()).then_some("");
    let progress = Memo::new(move |_| data.with(|d| {
        d.as_ref().filter(|d| d.7 && d.0 != ToastType::Loading).map(|d| d.8)
    }));
    let progress_state = move || if PAUSED.with(|paused| paused.get()) > 0 { "paused" } else { "running" };

    view! {
        <div
            node_ref=node
            role=move || if data.with(|d| d.as_ref().is_some_and(|d| d.4)) { "alertdialog" } else { "dialog" }
            tabindex="0"
            aria-modal="false"
            aria-labelledby=move || data.with(|d| d.as_ref().and_then(|d| d.1.as_ref()).map(|_| format!("toast-title-{id}")))
            aria-describedby=move || data.with(|d| d.as_ref().and_then(|d| d.2.as_ref()).map(|_| format!("toast-description-{id}")))
            data-slot="toast"
            data-type=move || kind().name()
            data-animated=move || data.with(|d| d.as_ref().is_some_and(|d| d.6)).then_some("")
            data-expanded=move || expanded.get().then_some("")
            data-limited=move || (index() >= LIMIT).then_some("")
            data-starting-style=move || starting.get().then_some("")
            data-ending-style=move || ending().then_some("")
            style=move || {
                let h = heights.with(|h| h.get(&id).copied().unwrap_or(0.0));
                format!("--toast-swipe-movement-x:0px;--toast-swipe-movement-y:0px;--toast-index:{};--toast-offset-y:{}px;--toast-height:{h}px", index(), offset())
            }
            class="group/toast pointer-events-auto absolute end-0 bottom-0 z-[calc(1000-var(--toast-index))] h-(--height) w-full origin-bottom select-none rounded-[18px] border bg-card text-foreground shadow-lg outline-none will-change-transform [--gap:0.75rem] [--height:var(--toast-frontmost-height,var(--toast-height))] [--offset-y:calc(var(--toast-offset-y)*-1+calc(var(--toast-index)*var(--gap)*-1)+var(--toast-swipe-movement-y))] [--peek:0.75rem] [--scale:calc(max(0,1-(var(--toast-index)*0.1)))] [--shrink:calc(1-var(--scale))] [transform:translateX(var(--toast-swipe-movement-x))_translateY(calc(var(--toast-swipe-movement-y)-(var(--toast-index)*var(--peek))-(var(--shrink)*var(--height))))_scale(var(--scale))] [transition:transform_500ms_cubic-bezier(0.22,1,0.36,1),opacity_500ms,height_150ms] after:absolute after:start-0 after:top-full after:h-[calc(var(--gap)+1px)] after:w-full after:content-[''] focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 data-expanded:h-(--toast-height) data-expanded:[transform:translateX(var(--toast-swipe-movement-x))_translateY(var(--offset-y))] data-limited:opacity-0 data-starting-style:[transform:translateY(150%)] [&[data-ending-style]:not([data-limited])]:[transform:translateY(150%)] motion-reduce:transition-none! motion-safe:data-animated:transition-[transform,opacity,filter,height] motion-safe:data-animated:duration-500 motion-safe:data-animated:ease-[cubic-bezier(.2,1.18,.35,1)] motion-safe:data-animated:data-ending-style:duration-200 motion-safe:data-animated:data-ending-style:ease-in motion-safe:data-animated:data-starting-style:blur-[4px] motion-safe:data-animated:data-ending-style:blur-[4px] data-animated:data-starting-style:opacity-0 data-animated:data-ending-style:opacity-0"
            on:keydown=move |ev| {
                if ev.key() == "Escape" {
                    close(id);
                }
            }
        >
            <div
                data-slot="toast-content"
                data-behind=behind
                data-expanded=move || expanded.get().then_some("")
                class="flex h-full items-center gap-3 overflow-hidden p-4 transition-opacity duration-250 ease-[cubic-bezier(0.22,1,0.36,1)] data-behind:opacity-0 data-expanded:opacity-100 motion-reduce:transition-none"
            >
                {move || icon(kind()).map(|icon| {
                    if data.with_untracked(|d| d.as_ref().is_some_and(|d| d.6)) {
                        view! { <span data-slot="toast-icon-motion" class="inline-flex shrink-0 transition-opacity duration-200 starting:opacity-0 motion-safe:transition-[scale,filter,opacity] motion-safe:starting:scale-50 motion-safe:starting:blur-[2px]">{icon}</span> }.into_any()
                    } else { icon }
                })}
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                    {move || data.with(|d| d.as_ref().and_then(|d| d.1.clone())).map(|title| {
                        view! { <div id=format!("toast-title-{id}") data-slot="toast-title" class=if data.with_untracked(|d| d.as_ref().is_some_and(|d| d.6)) { "text-sm font-medium transition-opacity duration-150 starting:opacity-0 motion-safe:transition-[opacity,filter] motion-safe:starting:blur-[2px]" } else { "text-sm font-medium" }>{title}</div> }
                    })}
                    {move || data.with(|d| d.as_ref().and_then(|d| d.2.clone())).map(|text| {
                        view! { <p id=format!("toast-description-{id}") data-slot="toast-description" class="text-sm text-muted-foreground">{text}</p> }
                    })}
                </div>
                {move || data.with(|d| d.as_ref().and_then(|d| d.3.clone())).map(|label| {
                    let run_action = run_action.clone();
                    view! {
                        <Button size=Size::Sm variant=Variant::Outline class="shrink-0" attr:data-slot="toast-action-trigger" on:click=run_action>
                            {label}
                        </Button>
                    }
                })}
                <Button
                    size=Size::IconSm
                    variant=Variant::Ghost
                    class="relative shrink-0 text-muted-foreground after:absolute after:-inset-2 after:content-[''] hover:text-foreground"
                    attr:aria-label="Close toast"
                    attr:data-slot="toast-close-trigger"
                    on:click=move |_| close(id)
                >
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                        <path d="M18 6 6 18M6 6l12 12" />
                    </svg>
                </Button>
            </div>
            {move || progress.get().map(|revision| view! {
                <div
                    aria-hidden="true"
                    data-slot="toast-progress"
                    data-revision=revision
                    class="pointer-events-none absolute inset-x-4 bottom-1.5 h-0.5 overflow-hidden rounded-full bg-muted motion-reduce:hidden"
                >
                    <div
                        data-slot="toast-progress-indicator"
                        class="h-full origin-left rounded-full bg-muted-foreground rtl:origin-right motion-safe:animate-[kiln-toast-progress_var(--toast-timeout)_linear_forwards]"
                        style:--toast-timeout=format!("{TIMEOUT_MS}ms")
                        style:animation-play-state=progress_state
                    />
                </div>
            })}
        </div>
    }
}

/// The icon for a toast's type, or nothing for a plain one.
fn icon(kind: ToastType) -> Option<AnyView> {
    let path = match kind {
        ToastType::Default => return None,
        ToastType::Loading => {
            return Some(view! { <span data-slot="toast-icon" class="shrink-0 [&_svg]:pointer-events-none"><Spinner decorative=true /></span> }.into_any())
        }
        ToastType::Success => "M22 12a10 10 0 1 1-20 0a10 10 0 0 1 20 0zM9 12l2 2 4-4",
        ToastType::Info => "M22 12a10 10 0 1 1-20 0a10 10 0 0 1 20 0zM12 16v-4M12 8h.01",
        ToastType::Warning => "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3M12 9v4M12 17h.01",
        ToastType::Error => "M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586zM15 9l-6 6M9 9l6 6",
    };
    let color = if kind == ToastType::Error { "size-4 text-destructive" } else { "size-4" };
    Some(
        view! {
            <span data-slot="toast-icon" class="shrink-0 [&_svg]:pointer-events-none">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=color>
                    <path d=path />
                </svg>
            </span>
        }
        .into_any(),
    )
}
