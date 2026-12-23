//! A few views of one subject in the same spot, one shown at a time.

use super::class::merge;
use super::dialog::scoped;
use super::motion_highlight::{observe_motion_surface, SELECTION_SURFACE};
use super::dropdown_menu::next_id;
use super::panel_size::MeasuredPanels;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::time::Duration;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum TabsVariant {
    /// A filled list with a raised selected tab.
    #[default]
    Default,
    /// No fill; a 2px line marks the selected tab.
    Line,
}

#[derive(Clone, Copy)]
struct TabsCtx {
    value: RwSignal<String>,
    displayed: RwSignal<String>,
    vertical: bool,
    animated: bool,
    backward: RwSignal<bool>,
    sliding_track: StoredValue<bool>,
    id: StoredValue<String>,
}

#[derive(Clone, Copy)]
struct TrackPanel(bool);

impl TabsCtx {
    fn part(self, part: &str, value: &str) -> String {
        format!("{}-{part}-{value}", self.id.get_value())
    }
}

/// Holds which tab is selected.
#[component]
pub fn Tabs(
    /// The selected tab's value, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    /// The tab selected at first, when you don't keep `value`.
    #[prop(optional, into)]
    default_value: String,
    #[prop(optional)] orientation: Orientation,
    /// Glides the selection and fades each panel out before showing the next.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let value = value.unwrap_or_else(|| RwSignal::new(default_value));
    let displayed = if animated { RwSignal::new(value.get_untracked()) } else { value };
    let root = NodeRef::<html::Div>::new();
    let ctx = TabsCtx {
        value,
        displayed,
        vertical: orientation == Orientation::Vertical,
        animated,
        backward: RwSignal::new(false),
        sliding_track: StoredValue::new(false),
        id: StoredValue::new(next_id("tabs")),
    };
    if animated {
        let pending = StoredValue::new(None::<TimeoutHandle>);
        let clear = move || {
            if let Some(handle) = pending.try_update_value(Option::take).flatten() {
                handle.clear();
            }
        };
        Effect::new(move |_| {
            let target = value.get();
            if target == displayed.get_untracked() {
                clear();
                return;
            }
            if let Some(list) = root.get_untracked().and_then(|root| root.query_selector_all("[role=tab]").ok()) {
                let preceding = ctx.part("tab", &displayed.get_untracked());
                let next = ctx.part("tab", &target);
                let mut old_index = None;
                let mut new_index = None;
                for index in 0..list.length() {
                    let Some(tab) = list.item(index).and_then(|node| node.dyn_into::<web_sys::Element>().ok()) else { continue };
                    let id = tab.id();
                    if id == preceding { old_index = Some(index); }
                    if id == next { new_index = Some(index); }
                }
                if let (Some(old), Some(new)) = (old_index, new_index) { ctx.backward.set(new < old); }
            }
            let reduce = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches());
            if reduce || ctx.sliding_track.get_value() {
                clear();
                displayed.set(target);
            } else if pending.with_value(Option::is_none) {
                let finish = move || {
                    pending.set_value(None);
                    displayed.set(value.get_untracked());
                };
                match set_timeout_with_handle(finish, Duration::from_millis(150)) {
                    Ok(handle) => pending.set_value(Some(handle)),
                    Err(_) => finish(),
                }
            }
        });
        on_cleanup(clear);
    }
    view! {
        <div
            node_ref=root
            data-slot="tabs"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            class=merge("group/tabs flex min-w-0 gap-2 data-[orientation=horizontal]:flex-col", &class)
        >
            {scoped(move || { provide_context(ctx); provide_context(TrackPanel(false)); }, children)}
        </div>
    }
}

/// The row (or column) of tabs. The arrow keys move between them and select
/// the one they reach.
#[component]
pub fn TabsList(#[prop(optional)] variant: TabsVariant, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<TabsCtx>();
    let node = NodeRef::<html::Div>::new();
    if ctx.animated {
        Effect::new(move |_| {
            if let Some(root) = node.get() {
                observe_motion_surface(root.into(), "[data-slot=tabs-trigger][data-active]", "data-active");
            }
        });
    }
    let surface = match (variant, ctx.vertical) {
        (TabsVariant::Default, _) => "bg-background shadow-sm dark:border dark:border-input dark:bg-input/30",
        (TabsVariant::Line, false) => "after:absolute after:-bottom-[5px] after:inset-x-0 after:h-0.5 after:bg-foreground",
        (TabsVariant::Line, true) => "after:absolute after:-end-1 after:inset-y-0 after:w-0.5 after:bg-foreground",
    };
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(list) = node.get_untracked() else { return };
        let Ok(found) = list.query_selector_all("[role='tab']") else { return };
        let tabs: Vec<web_sys::HtmlElement> = (0..found.length()).filter_map(|i| found.item(i)?.dyn_into().ok()).collect();
        let Some(at) = tabs.iter().position(|t| document().active_element().as_ref() == Some(t)) else { return };
        let (next, prev) = match (ctx.vertical, is_rtl(&list)) {
            (true, _) => ("ArrowDown", "ArrowUp"),
            (false, false) => ("ArrowRight", "ArrowLeft"),
            (false, true) => ("ArrowLeft", "ArrowRight"),
        };
        let last = tabs.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let tab = &tabs[to];
        let _ = tab.focus();
        // Focus selects, except on a disabled tab.
        if tab.get_attribute("aria-disabled").is_none() {
            tab.click();
        }
    };
    view! {
        <div
            node_ref=node
            data-animated=ctx.animated.then_some("")
            role="tablist"
            aria-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            data-slot="tabs-list"
            data-variant=match variant {
                TabsVariant::Default => "default",
                TabsVariant::Line => "line",
            }
            class=merge(
                &format!(
                    "group/tabs-list inline-flex w-fit max-w-full items-center justify-center rounded-lg p-[3px] text-muted-foreground group-data-[orientation=horizontal]/tabs:min-h-8 group-data-[orientation=horizontal]/tabs:flex-wrap group-data-[orientation=horizontal]/tabs:gap-y-2 group-data-[orientation=vertical]/tabs:h-fit group-data-[orientation=vertical]/tabs:flex-col {} {}",
                    match variant {
                        TabsVariant::Default => "bg-muted",
                        TabsVariant::Line => "gap-1 rounded-none bg-transparent",
                    },
                    if ctx.animated { "relative isolate" } else { "" },
                ),
                &class,
            )
            on:keydown=keydown
        >
            {ctx.animated.then(|| view! {
                <span aria-hidden="true" data-slot="selection-surface" class=format!("{SELECTION_SURFACE} {surface}") />
            })}
            {children()}
        </div>
    }
}

/// One tab. `value` ties it to its TabsContent.
#[component]
pub fn TabsTrigger(
    #[prop(into)] value: String,
    /// It takes focus but can't be selected.
    #[prop(optional)]
    disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsCtx>();
    let value = StoredValue::new(value);
    let active = move || ctx.value.with(|v| value.with_value(|mine| v == mine));
    view! {
        <button
            type="button"
            role="tab"
            id=ctx.part("tab", &value.get_value())
            aria-controls=ctx.part("panel", &value.get_value())
            aria-selected=move || active().to_string()
            aria-disabled=disabled.then_some("true")
            tabindex=move || if active() { "0" } else { "-1" }
            data-slot="tabs-trigger"
            data-active=move || active().then_some("")
            class=merge(
                "relative inline-flex h-[calc(100%-1px)] flex-1 items-center justify-center gap-1.5 whitespace-nowrap rounded-md border border-transparent px-1.5 py-0.5 text-sm font-medium text-foreground/70 hover:text-foreground focus-visible:border-ring focus-visible:outline-1 focus-visible:outline-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-disabled:pointer-events-none aria-disabled:opacity-50 group-data-[orientation=horizontal]/tabs:min-h-[25px] group-data-[orientation=vertical]/tabs:w-full group-data-[orientation=vertical]/tabs:justify-start dark:text-muted-foreground dark:hover:text-foreground [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0 data-active:bg-background data-active:text-foreground dark:data-active:border-input dark:data-active:bg-input/30 dark:data-active:text-foreground group-data-[variant=default]/tabs-list:data-active:shadow-sm group-data-[variant=line]/tabs-list:bg-transparent group-data-[variant=line]/tabs-list:data-active:bg-transparent group-data-[variant=line]/tabs-list:data-active:shadow-none dark:group-data-[variant=line]/tabs-list:data-active:border-transparent dark:group-data-[variant=line]/tabs-list:data-active:bg-transparent after:absolute after:bg-foreground after:opacity-0 group-data-[orientation=horizontal]/tabs:after:inset-x-0 group-data-[orientation=horizontal]/tabs:after:-bottom-[5px] group-data-[orientation=horizontal]/tabs:after:h-0.5 group-data-[orientation=vertical]/tabs:after:inset-y-0 group-data-[orientation=vertical]/tabs:after:-end-1 group-data-[orientation=vertical]/tabs:after:w-0.5 group-data-[variant=line]/tabs-list:data-active:after:opacity-100 group-data-animated/tabs-list:data-active:bg-transparent! group-data-animated/tabs-list:data-active:shadow-none! group-data-animated/tabs-list:data-active:after:opacity-0! group-data-animated/tabs-list:data-active:not-focus-visible:border-transparent!",
                &class,
            )
            on:click=move |_| {
                if !disabled {
                    ctx.value.set(value.get_value());
                }
            }
        >
            {children()}
        </button>
    }
}

/// Optional region that eases the height when the active panel changes.
#[component]
pub fn TabsPanels(
    /// Uses a continuous row or column of panels with inert, blurred neighbors.
    #[prop(optional)] sliding_track: bool,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<TabsCtx>();
    if !sliding_track {
        return view! { <MeasuredPanels animated=ctx.animated>{children()}</MeasuredPanels> }.into_any();
    }

    ctx.sliding_track.set_value(true);
    let track = NodeRef::<html::Div>::new();
    let layout = RwSignal::new(None::<(f64, String)>);
    let ready = RwSignal::new(false);
    let measure = move || {
        let Some(track) = track.try_get_untracked().flatten() else { return };
        let Ok(panels) = track.query_selector_all(":scope > [data-slot=tabs-content]") else { return };
        let active = ctx.part("panel", &ctx.value.get_untracked());
        for index in 0..panels.length() {
            let Some(panel) = panels.item(index).and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()) else { continue };
            if panel.id() != active { continue; }
            let offset = if ctx.vertical { format!("{}px", panel.offset_top()) } else { format!("{}%", index * 100) };
            let height = panel.get_bounding_client_rect().height();
            layout.set(Some((height, offset)));
            if !ready.get_untracked() && height > 0.0 {
                request_animation_frame(move || { let _ = ready.try_set(true); });
            }
            break;
        }
    };
    Effect::new(move |_| {
        let Some(element) = track.get() else { return };
        measure();
        let callback = Closure::<dyn Fn()>::new(measure);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&element);
            if let Ok(panels) = element.query_selector_all(":scope > [data-slot=tabs-content]") {
                for index in 0..panels.length() {
                    if let Some(panel) = panels.item(index).and_then(|node| node.dyn_into::<web_sys::Element>().ok()) {
                        observer.observe(&panel);
                    }
                }
            }
            let observer = StoredValue::new_local((observer, callback));
            on_cleanup(move || { let _ = observer.try_with_value(|(observer, _)| observer.disconnect()); });
        }
    });
    Effect::new(move |_| {
        ctx.value.track();
        request_animation_frame(measure);
    });

    view! {
        <div data-slot="tabs-panels" data-track="" data-ready=move || ready.get().then_some("")
            class="min-w-0 flex-1 overflow-clip motion-safe:data-ready:transition-[height] motion-safe:duration-450 motion-safe:ease-[cubic-bezier(.25,.8,.25,1)]"
            style:height=move || layout.with(|layout| layout.as_ref().map(|(height, _)| format!("{height}px")))>
            <div node_ref=track data-slot="tabs-track" data-ready=move || ready.get().then_some("")
                data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
                style:--tabs-offset=move || layout.with(|layout| layout.as_ref().map(|(_, offset)| offset.clone()))
                class=if ctx.vertical { "relative flex flex-col" } else { "relative flex items-start" }>
                {scoped(|| provide_context(TrackPanel(true)), children)}
            </div>
        </div>
    }.into_any()
}

/// The panel for one tab, shown while its tab is selected. It is a tab
/// stop itself.
#[component]
pub fn TabsContent(#[prop(into)] value: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<TabsCtx>();
    let track = use_context::<TrackPanel>().is_some_and(|track| track.0);
    let value = StoredValue::new(value);
    let active = move || ctx.value.with(|v| value.with_value(|mine| v == mine));
    let visible = move || track || ctx.displayed.with(|v| value.with_value(|mine| v == mine));
    let exiting = move || !track && visible() && !active();
    view! {
        <div
            role="tabpanel"
            id=ctx.part("panel", &value.get_value())
            aria-labelledby=ctx.part("tab", &value.get_value())
            tabindex="0"
            hidden=move || !visible()
            inert=move || if track { !active() } else { exiting() }
            aria-hidden=move || (track && !active()).then_some("true")
            data-animated=(ctx.animated && !track).then_some("")
            data-track-panel=track.then_some("")
            data-active=move || active().then_some("")
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            data-backward=move || (ctx.animated && ctx.backward.get()).then_some("")
            data-exiting=move || exiting().then_some("")
            data-slot="tabs-content"
            class=merge(
                &format!("text-sm outline-none focus-visible:outline-3 focus-visible:-outline-offset-3 focus-visible:outline-ring/50 focus-visible:outline-solid {}", if track {
                    "w-full min-w-0 flex-none motion-safe:transition-[filter] motion-safe:duration-300 motion-safe:not-data-active:blur-[4px]"
                } else if ctx.animated {
                    "flex-1 motion-safe:transition-[opacity,filter,translate] motion-safe:duration-300 motion-safe:ease-out motion-safe:starting:opacity-0 motion-safe:starting:blur-[5px] motion-safe:data-exiting:duration-150 motion-safe:data-exiting:opacity-0 motion-safe:data-exiting:blur-[5px]"
                } else { "flex-1" }),
                &class,
            )
        >
            {children()}
        </div>
    }
}
