//! A walkthrough of a page, one step at a time: a step dims the page,
//! outlines one element and explains it in a small panel with Back and Next.

use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::JsCast;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const X: &str = "M18 6 6 18M6 6l12 12";
/// The space between a highlighted element and its outline.
const PAD: f64 = 10.0;

/// What a step's effect hands back: run when the tour leaves the step.
pub type Cleanup = Option<Box<dyn FnOnce()>>;

/// How a step shows.
#[derive(Clone, Copy, PartialEq)]
pub enum StepKind {
    /// Centered over the dimmed page, about the whole product.
    Dialog,
    /// Beside the element it outlines.
    Tooltip,
    /// In a corner of the window, with the page left usable.
    Floating,
}

/// Where a tooltip step sits against its element, or a floating step in
/// the window.
#[allow(dead_code)] // A library enum: an app is not expected to use every place.
#[derive(Clone, Copy, PartialEq)]
pub enum Placement {
    Top,
    Bottom,
    Left,
    Right,
    TopStart,
    TopEnd,
    BottomStart,
    BottomEnd,
}

/// What one of a step's buttons does.
#[derive(Clone, Copy, PartialEq)]
pub enum TourAction {
    Prev,
    Next,
    /// Ends the tour from wherever it is.
    Dismiss,
}

/// One step. Build it with `dialog`, `tooltip` or `floating`.
#[derive(Clone)]
pub struct TourStep {
    pub id: &'static str,
    pub title: String,
    pub description: String,
    pub kind: StepKind,
    /// A CSS selector for the element a tooltip step outlines.
    pub target: Option<&'static str>,
    pub placement: Placement,
    pub actions: Vec<(TourAction, &'static str)>,
    /// Runs as the tour reaches the step, which then waits for `show`.
    pub effect: Option<Arc<dyn Fn(StepApi) -> Cleanup + Send + Sync>>,
}

impl TourStep {
    fn new(kind: StepKind, id: &'static str, title: &str, description: &str) -> Self {
        TourStep {
            id,
            title: title.into(),
            description: description.into(),
            kind,
            target: None,
            placement: if kind == StepKind::Floating { Placement::BottomEnd } else { Placement::Bottom },
            actions: vec![],
            effect: None,
        }
    }

    pub fn dialog(id: &'static str, title: &str, description: &str) -> Self {
        Self::new(StepKind::Dialog, id, title, description)
    }

    /// A step beside the element `target` selects.
    pub fn tooltip(id: &'static str, target: &'static str, title: &str, description: &str) -> Self {
        TourStep { target: Some(target), ..Self::new(StepKind::Tooltip, id, title, description) }
    }

    /// A step in the bottom end corner of the window, unless `placement`
    /// says another.
    pub fn floating(id: &'static str, title: &str, description: &str) -> Self {
        Self::new(StepKind::Floating, id, title, description)
    }

    pub fn placement(self, placement: Placement) -> Self {
        TourStep { placement, ..self }
    }

    pub fn actions(self, actions: &[(TourAction, &'static str)]) -> Self {
        TourStep { actions: actions.to_vec(), ..self }
    }

    /// Runs `effect` as the tour reaches the step. The step shows once it
    /// calls `show`, and what it returns runs when the tour moves on.
    pub fn effect(self, effect: impl Fn(StepApi) -> Cleanup + Send + Sync + 'static) -> Self {
        TourStep { effect: Some(Arc::new(effect)), ..self }
    }
}

/// Whether the tour is running, as `on_status_change` reports it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TourStatus {
    Started,
    Completed,
    Dismissed,
}

#[derive(Clone, Copy)]
struct TourCtx {
    steps: StoredValue<Vec<TourStep>>,
    /// The step the tour is on.
    index: RwSignal<Option<usize>>,
    /// The step on screen, which lags `index` while an effect waits.
    shown: RwSignal<Option<usize>>,
    /// Titles and descriptions a step's `update` rewrote.
    texts: RwSignal<HashMap<usize, (String, String)>>,
    cleanup: StoredValue<Cleanup, LocalStorage>,
    on_step_change: Option<Callback<&'static str>>,
    on_status_change: Option<Callback<TourStatus>>,
    keyboard_navigation: bool,
    id: StoredValue<String>,
}

/// What a step's effect can do with the tour.
#[derive(Clone, Copy)]
pub struct StepApi {
    tour: TourCtx,
    at: usize,
}

impl StepApi {
    /// Puts the step on screen.
    pub fn show(self) {
        if self.tour.index.get_untracked() == Some(self.at) {
            self.tour.shown.set(Some(self.at));
        }
    }

    pub fn next(self) {
        self.tour.go(Some(self.at + 1));
    }

    #[allow(dead_code)] // Library API: no demo steps back from an effect.
    pub fn prev(self) {
        self.tour.go(self.at.checked_sub(1));
    }

    pub fn dismiss(self) {
        self.tour.end(TourStatus::Dismissed);
    }

    /// Rewrites the step's title and description.
    pub fn update(self, title: &str, description: &str) {
        self.tour.texts.update(|t| {
            t.insert(self.at, (title.into(), description.into()));
        });
    }

    /// The element the step outlines.
    pub fn target(self) -> Option<web_sys::Element> {
        let selector = self.tour.steps.with_value(|s| s[self.at].target)?;
        document().query_selector(selector).ok().flatten()
    }
}

impl TourCtx {
    fn len(self) -> usize {
        self.steps.with_value(Vec::len)
    }

    fn go(self, to: Option<usize>) {
        if let Some(cleanup) = self.cleanup.try_update_value(Option::take).flatten() {
            cleanup();
        }
        let Some(at) = to else { return self.end(TourStatus::Dismissed) };
        if at >= self.len() {
            return self.end(TourStatus::Completed);
        }
        self.index.set(Some(at));
        let (id, effect) = self.steps.with_value(|s| (s[at].id, s[at].effect.clone()));
        if let Some(on_step_change) = self.on_step_change {
            on_step_change.run(id);
        }
        match effect {
            Some(effect) => {
                let cleanup = effect(StepApi { tour: self, at });
                self.cleanup.set_value(cleanup);
            }
            None => self.shown.set(Some(at)),
        }
    }

    fn start(self) {
        self.texts.set(HashMap::new());
        if let Some(on_status_change) = self.on_status_change {
            on_status_change.run(TourStatus::Started);
        }
        self.go(Some(0));
    }

    fn end(self, status: TourStatus) {
        if let Some(cleanup) = self.cleanup.try_update_value(Option::take).flatten() {
            cleanup();
        }
        if self.index.get_untracked().is_none() {
            return;
        }
        self.index.set(None);
        self.shown.set(None);
        if let Some(on_status_change) = self.on_status_change {
            on_status_change.run(status);
        }
    }

    fn step<T>(self, f: impl FnOnce(&TourStep) -> T) -> Option<T> {
        let at = self.shown.get()?;
        self.steps.with_value(|s| s.get(at).map(f))
    }

    fn text(self) -> Option<(String, String)> {
        let at = self.shown.get()?;
        self.texts
            .with(|t| t.get(&at).cloned())
            .or_else(|| self.steps.with_value(|s| s.get(at).map(|s| (s.title.clone(), s.description.clone()))))
    }
}

/// Holds the steps and where the tour is.
#[component]
pub fn Tour(
    steps: Vec<TourStep>,
    /// Gets each step's id as the tour reaches it.
    #[prop(optional, into)]
    on_step_change: Option<Callback<&'static str>>,
    /// Hears the tour start, and end by finishing or being dismissed.
    #[prop(optional, into)]
    on_status_change: Option<Callback<TourStatus>>,
    /// The arrow keys move between steps while focus is in the panel.
    #[prop(default = true)]
    keyboard_navigation: bool,
    /// Escape ends the tour.
    #[prop(default = true)]
    close_on_escape: bool,
    children: Children,
) -> impl IntoView {
    let tour = TourCtx {
        steps: StoredValue::new(steps),
        index: RwSignal::new(None),
        shown: RwSignal::new(None),
        texts: RwSignal::new(HashMap::new()),
        cleanup: StoredValue::new_local(None),
        on_step_change,
        on_status_change,
        keyboard_navigation,
        id: StoredValue::new(format!("tour-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))),
    };
    if close_on_escape {
        let escape = window_event_listener(ev::keydown, move |ev| {
            if ev.key() == "Escape" && tour.index.get_untracked().is_some() {
                tour.end(TourStatus::Dismissed);
            }
        });
        on_cleanup(move || escape.remove());
    }
    provide_context(tour);
    children()
}

/// The button that starts the tour.
#[component]
pub fn TourTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    view! {
        <Button variant=variant size=size class=class attr:data-slot="tour-trigger" on:click=move |_| tour.start()>
            {children()}
        </Button>
    }
}

/// The step on screen: the dimmed page, the outline around the step's
/// element and the panel. It sits in the top layer, above the page.
#[component]
pub fn TourContent(
    /// The X in the corner, named "close tour".
    #[prop(default = true)]
    show_close_button: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    let layer = NodeRef::<html::Div>::new();
    let panel = NodeRef::<html::Div>::new();
    let id = tour.id.get_value();
    // The outlined element, in viewport pixels.
    let rect = RwSignal::new(None::<(f64, f64, f64, f64)>);
    let measure = move || {
        let target = tour.shown.get_untracked().and_then(|at| tour.steps.with_value(|s| s[at].target));
        let el = target.and_then(|t| document().query_selector(t).ok().flatten());
        rect.set(el.map(|el| {
            let r = el.get_bounding_client_rect();
            (r.x() - PAD, r.y() - PAD, r.width() + 2.0 * PAD, r.height() + 2.0 * PAD)
        }));
    };
    let resize = window_event_listener(ev::resize, move |_| measure());
    let scroll = window_event_listener(ev::scroll, move |_| measure());
    on_cleanup(move || {
        resize.remove();
        scroll.remove();
    });
    Effect::new(move |_| {
        let shown = tour.shown.get();
        let Some(el) = layer.get() else { return };
        if shown.is_none() {
            let _ = el.hide_popover();
            return;
        }
        let target = shown.and_then(|at| tour.steps.with_value(|s| s[at].target));
        if let Some(target) = target.and_then(|t| document().query_selector(t).ok().flatten()) {
            let options = web_sys::ScrollIntoViewOptions::new();
            options.set_block(web_sys::ScrollLogicalPosition::Center);
            target.scroll_into_view_with_scroll_into_view_options(&options);
        }
        measure();
        let _ = el.show_popover();
        if let Some(panel) = panel.get_untracked() {
            let _ = panel.focus();
        }
    });

    let kind = move || tour.step(|s| s.kind).unwrap_or(StepKind::Dialog);
    // The dim with a hole the outlined element shows and takes clicks through.
    let overlay = move || {
        let clip = match (kind(), rect.get()) {
            (StepKind::Tooltip, Some((x, y, w, h))) => format!(
                "clip-path: path(evenodd, 'M0 0H{vw}V{vh}H0Z M{x} {y}h{w}v{h}h{nw}Z')",
                vw = 100_000,
                vh = 100_000,
                nw = -w,
            ),
            _ => String::new(),
        };
        (kind() != StepKind::Floating).then(|| {
            view! { <div data-slot="tour-overlay" class="pointer-events-auto fixed inset-0 bg-black/10" style=clip /> }
        })
    };
    let spot_name = format!("--{id}-spot");
    let spot_style = {
        let spot_name = spot_name.clone();
        move || {
            rect.get().map(|(x, y, w, h)| format!("left: {x}px; top: {y}px; width: {w}px; height: {h}px; anchor-name: {spot_name}"))
        }
    };
    let spotlight = move || {
        (kind() == StepKind::Tooltip && rect.get().is_some()).then(|| {
            view! {
                <div
                    data-slot="tour-spotlight"
                    class="pointer-events-none fixed z-50 rounded-[4px] border-2 border-primary"
                    style=spot_style.clone()
                />
            }
        })
    };
    // Where the panel's box sits for each kind of step.
    let positioner = move || match (kind(), tour.step(|s| s.placement)) {
        (StepKind::Tooltip, Some(placement)) if rect.get().is_some() => {
            let area = match placement {
                Placement::Top | Placement::TopStart | Placement::TopEnd => "mb-2.5 [position-area:top] [position-try-fallbacks:flip-block]",
                Placement::Left => "mr-2.5 [position-area:left] [position-try-fallbacks:flip-inline]",
                Placement::Right => "ml-2.5 [position-area:right] [position-try-fallbacks:flip-inline]",
                _ => "mt-2.5 [position-area:bottom] [position-try-fallbacks:flip-block]",
            };
            format!("fixed pointer-events-none flex {area}")
        }
        (StepKind::Floating, Some(placement)) => {
            let at = match placement {
                Placement::Top => "items-start justify-center",
                Placement::TopStart => "items-start justify-start",
                Placement::TopEnd => "items-start justify-end",
                Placement::Bottom => "items-end justify-center",
                Placement::BottomStart => "items-end justify-start",
                Placement::Left => "items-center justify-start",
                Placement::Right => "items-center justify-end",
                Placement::BottomEnd => "items-end justify-end",
            };
            format!("pointer-events-none fixed inset-4 flex {at}")
        }
        _ => "pointer-events-none fixed inset-0 flex items-center justify-center p-4".into(),
    };
    let keydown = move |ev: ev::KeyboardEvent| {
        let Some(at) = tour.index.get_untracked() else { return };
        if !tour.keyboard_navigation {
            return;
        }
        match ev.key().as_str() {
            "ArrowRight" if at + 1 < tour.len() => tour.go(Some(at + 1)),
            "ArrowLeft" if at > 0 => tour.go(Some(at - 1)),
            _ => return,
        }
        ev.prevent_default();
    };

    view! {
        <div
            node_ref=layer
            popover="manual"
            data-slot="tour"
            class="pointer-events-none inset-0 m-0 h-dvh max-h-none w-dvw max-w-none overflow-visible border-0 bg-transparent p-0 text-foreground"
        >
            {overlay}
            {spotlight}
            <div class=positioner style=format!("position-anchor: {spot_name}")>
                <div
                    node_ref=panel
                    role="alertdialog"
                    aria-live="polite"
                    aria-labelledby=format!("{id}-title")
                    aria-describedby=format!("{id}-description")
                    tabindex="-1"
                    data-slot="tour-content"
                    data-type=move || match kind() {
                        StepKind::Dialog => "dialog",
                        StepKind::Tooltip => "tooltip",
                        StepKind::Floating => "floating",
                    }
                    class=format!(
                        "pointer-events-auto relative flex w-[min(calc(100vw-2rem),24rem)] max-w-md flex-col gap-4 rounded-[10px] border border-border bg-background p-(--space) text-foreground shadow-lg outline-none [--space:--spacing(4)] {class}",
                    )
                    on:keydown=keydown
                >
                    {children()}
                    {show_close_button.then(|| view! {
                        <Button
                            variant=Variant::Ghost
                            size=Size::Icon
                            class="absolute! end-4 top-4 opacity-70 hover:opacity-100"
                            attr:aria-label="close tour"
                            attr:data-slot="tour-close-trigger"
                            on:click=move |_| tour.end(TourStatus::Dismissed)
                        >
                            <Icon d=X />
                        </Button>
                    })}
                </div>
            </div>
        </div>
    }
}

/// The progress, title and description.
#[component]
pub fn TourHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="tour-header" class=format!("flex flex-col gap-2 pe-8 {class}")>{children()}</div> }
}

/// "2 of 4".
#[component]
pub fn TourProgressText(#[prop(optional, into)] class: String) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    view! {
        <p data-slot="tour-progress-text" class=format!("text-sm text-muted-foreground {class}")>
            {move || tour.shown.get().map(|at| format!("{} of {}", at + 1, tour.len()))}
        </p>
    }
}

/// The step's title, an `<h2>`.
#[component]
pub fn TourTitle(#[prop(optional, into)] class: String) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    view! {
        <h2
            id=format!("{}-title", tour.id.get_value())
            data-slot="tour-title"
            class=format!("text-base font-semibold leading-none tracking-tight {class}")
        >
            {move || tour.text().map(|t| t.0)}
        </h2>
    }
}

/// The step's description.
#[component]
pub fn TourDescription(#[prop(optional, into)] class: String) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    view! {
        <p id=format!("{}-description", tour.id.get_value()) data-slot="tour-description" class=format!("text-sm text-muted-foreground {class}")>
            {move || tour.text().map(|t| t.1)}
        </p>
    }
}

const FOOTER: &str = "-mx-(--space) -mb-(--space) flex flex-col-reverse gap-2 rounded-b-[10px] border-t border-border bg-muted/50 p-(--space) sm:flex-row sm:justify-end";

/// The buttons, on a muted strip along the bottom.
#[component]
pub fn TourFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="tour-footer" class=format!("{FOOTER} {class}")>{children()}</div> }
}

fn act(tour: TourCtx, action: TourAction) {
    let Some(at) = tour.index.get_untracked() else { return };
    match action {
        TourAction::Prev => tour.go(at.checked_sub(1)),
        TourAction::Next => tour.go(Some(at + 1)),
        TourAction::Dismiss => tour.end(TourStatus::Dismissed),
    }
}

fn action_button(tour: TourCtx, action: TourAction, label: &'static str, variant: Variant) -> impl IntoView {
    view! {
        <Button variant=variant size=Size::Sm on:click=move |_| act(tour, action)>
            {label}
        </Button>
    }
}

/// Every button the step's `actions` name, the last one filled.
#[component]
pub fn TourActions(#[prop(optional, into)] class: String) -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    let buttons = move || {
        let actions = tour.step(|s| s.actions.clone()).unwrap_or_default();
        let last = actions.len().saturating_sub(1);
        (!actions.is_empty()).then(|| {
            view! {
                <div data-slot="tour-actions" class=format!("{FOOTER} flex-wrap {class}")>
                    {actions
                        .into_iter()
                        .enumerate()
                        .map(|(i, (action, label))| {
                            let variant = if i == last { Variant::Default } else { Variant::Outline };
                            action_button(tour, action, label, variant)
                        })
                        .collect_view()}
                </div>
            }
        })
    };
    view! { {buttons} }
}

/// The step's Back button, when it has a `Prev` action.
#[component]
pub fn TourPreviousStep() -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    move || {
        let prev = tour.step(|s| s.actions.iter().find(|a| a.0 == TourAction::Prev).copied()).flatten();
        prev.map(|(action, label)| action_button(tour, action, label, Variant::Outline))
    }
}

/// The step's Next, or the Done that ends the tour.
#[component]
pub fn TourNextStep() -> impl IntoView {
    let tour = expect_context::<TourCtx>();
    move || {
        let next = tour.step(|s| s.actions.iter().find(|a| a.0 != TourAction::Prev).copied()).flatten();
        next.map(|(action, label)| action_button(tour, action, label, Variant::Default))
    }
}

/// How far along the tour is, from 0 to 100.
pub fn use_tour_progress() -> Signal<f64> {
    let tour = expect_context::<TourCtx>();
    Signal::derive(move || tour.shown.get().map_or(0.0, |at| (at + 1) as f64 * 100.0 / tour.len() as f64))
}

/// Runs `then` each time `event` fires on `target` while `ready` holds for
/// it, until the step's cleanup stops listening.
pub fn wait_for_event(
    target: Option<web_sys::Element>,
    event: &'static str,
    ready: impl Fn(&web_sys::Element) -> bool + 'static,
    then: impl Fn() + 'static,
) -> Cleanup {
    let target = target?;
    let el = target.clone();
    let listener = Closure::<dyn Fn()>::new(move || {
        if ready(&el) {
            then();
        }
    });
    let _ = target.add_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
    Some(Box::new(move || {
        let _ = target.remove_event_listener_with_callback(event, listener.as_ref().unchecked_ref());
        // The listener may be the one running this: drop it afterwards.
        set_timeout(move || drop(listener), Duration::ZERO);
    }))
}

/// Runs `found` once `selector` matches an element, or `missing` after
/// `timeout` without one.
// ponytail: polls every 100ms; a MutationObserver if steps wait on busy pages.
pub fn wait_for_element(selector: &'static str, timeout: Duration, found: impl Fn() + 'static, missing: impl Fn() + 'static) -> Cleanup {
    let waited = std::cell::Cell::new(Duration::ZERO);
    let handle = std::rc::Rc::new(std::cell::Cell::new(None::<IntervalHandle>));
    let stop = handle.clone();
    let poll = move || {
        let step = Duration::from_millis(100);
        waited.set(waited.get() + step);
        let here = document().query_selector(selector).ok().flatten().is_some();
        if here || waited.get() >= timeout {
            if let Some(h) = stop.take() {
                h.clear();
            }
            if here { found() } else { missing() }
        }
    };
    handle.set(set_interval_with_handle(poll, Duration::from_millis(100)).ok());
    Some(Box::new(move || {
        if let Some(h) = handle.take() {
            h.clear();
        }
    }))
}
