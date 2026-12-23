//! One background behind a set of items that slides to the hovered or
//! focused one, or to the chosen one, taking that item's size on the way.
//! Items are measured, so a row, a column or a grid all work. The slide is
//! a CSS transition; with reduced motion it jumps.

use super::class::merge;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::{closure::Closure, JsCast};
use std::time::Duration;
use web_sys::{Element, HtmlElement};

const ITEM: &str = "[data-slot=\"motion-highlight-item\"]";
const ROOT: &str = "[data-slot=\"motion-highlight\"]";

#[derive(Clone, Copy)]
struct Ctx {
    /// Where the highlight is: the hovered item, else the chosen one.
    current: Memo<Option<String>>,
    chosen: Signal<Option<String>>,
}

/// The root's own items, never a nested highlight's.
fn items_of(root: &Element) -> Vec<HtmlElement> {
    let Ok(list) = root.query_selector_all(ITEM) else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<HtmlElement>().ok())
        .filter(|item| item.closest(ROOT).ok().flatten().as_ref() == Some(root))
        .collect()
}

/// Where `node` sits inside `root`, by layout, so transforms don't move it.
fn offset_in(node: &HtmlElement, root: &Element) -> (i32, i32, i32, i32) {
    let (mut left, mut top) = (0, 0);
    let mut at = Some(node.clone());
    while let Some(el) = at.filter(|el| el.unchecked_ref::<Element>() != root) {
        left += el.offset_left();
        top += el.offset_top();
        at = el.offset_parent().and_then(|p| p.dyn_into::<HtmlElement>().ok());
    }
    (left, top, node.offset_width(), node.offset_height())
}

/// Tracks a component's existing active item without changing its slots, state, or events.
pub(super) fn observe_motion_surface(root: Element, selector: &'static str, attribute: &'static str) {
    let Some(surface) = root.query_selector(":scope > [data-slot=selection-surface]").ok().flatten()
        .and_then(|node| node.dyn_into::<HtmlElement>().ok()) else { return };
    let observed_root = root.clone();
    let paint = move || {
        let query = root.get_attribute("data-slot").map(|slot| format!("[data-slot='{slot}']"));
        let target = root.query_selector_all(selector).ok().and_then(|items| (0..items.length())
            .filter_map(|index| items.item(index)?.dyn_into::<HtmlElement>().ok())
            .find(|element| query.as_ref().is_some_and(|query| element.closest(query).ok().flatten().as_ref() == Some(&root))));
        let Some(target) = target else {
            let _ = surface.remove_attribute("data-visible");
            return;
        };
        let (left, top, width, height) = offset_in(&target, &root);
        let first = !surface.has_attribute("data-placed");
        let style = surface.style();
        if first { let _ = style.set_property("transition-property", "none"); }
        let _ = style.set_property("--selection-x", &format!("{left}px"));
        let _ = style.set_property("--selection-y", &format!("{top}px"));
        let _ = style.set_property("--selection-width", &format!("{width}px"));
        let _ = style.set_property("--selection-height", &format!("{height}px"));
        if let Ok(Some(target_style)) = window().get_computed_style(&target) {
            if let Ok(radius) = target_style.get_property_value("border-radius") {
                let _ = style.set_property("--selection-radius", &radius);
            }
        }
        let _ = surface.set_attribute("data-visible", "");
        if first {
            surface.get_bounding_client_rect();
            let _ = style.remove_property("transition-property");
            let _ = surface.set_attribute("data-placed", "");
        }
    };
    paint();
    let resize = Closure::<dyn Fn()>::new(paint.clone());
    let mutation = Closure::<dyn Fn()>::new(paint);
    let resize_observer = web_sys::ResizeObserver::new(resize.as_ref().unchecked_ref()).ok();
    if let Some(observer) = resize_observer.as_ref() {
        observer.observe(&observed_root);
        if let Ok(items) = observed_root.query_selector_all(":scope > :not([data-slot=selection-surface])") {
            for index in 0..items.length() {
                if let Some(item) = items.item(index).and_then(|item| item.dyn_into::<Element>().ok()) {
                    observer.observe(&item);
                }
            }
        }
    }
    let mutation_observer = web_sys::MutationObserver::new(mutation.as_ref().unchecked_ref()).ok();
    if let Some(observer) = mutation_observer.as_ref() {
        let settings = web_sys::MutationObserverInit::new();
        settings.set_subtree(true);
        settings.set_child_list(true);
        settings.set_attributes(true);
        let filter = web_sys::js_sys::Array::of1(&attribute.into());
        settings.set_attribute_filter(&filter);
        let _ = observer.observe_with_options(&observed_root, &settings);
    }
    let resources = StoredValue::new_local((resize_observer, mutation_observer, resize, mutation));
    on_cleanup(move || resources.with_value(|(resize, mutation,..)| {
        if let Some(observer) = resize { observer.disconnect(); }
        if let Some(observer) = mutation { observer.disconnect(); }
    }));
}

pub(super) const SELECTION_SURFACE: &str = "pointer-events-none absolute left-0 top-0 -z-10 h-(--selection-height) w-(--selection-width) [translate:var(--selection-x)_var(--selection-y)] [border-radius:var(--selection-radius,0.5rem)] opacity-0 data-visible:opacity-100 motion-safe:transition-[translate,width,height,border-radius,opacity] motion-safe:duration-300 motion-safe:ease-[cubic-bezier(.22,1,.36,1)] motion-reduce:transition-opacity";

/// Fits the highlight over the item whose value is `current`, sliding from
/// where it was. The first time, or where it had faded out, it appears in
/// place instead. With no item it fades out after a moment, so crossing
/// the gap between two items doesn't blink.
fn place(root: &Element, current: Option<&str>) {
    let Some(highlight) = root
        .query_selector("[data-slot=\"motion-highlight-indicator\"]")
        .ok()
        .flatten()
        .and_then(|h| h.dyn_into::<HtmlElement>().ok())
    else {
        return;
    };
    let item = current.and_then(|v| items_of(root).into_iter().find(|i| i.get_attribute("data-value").as_deref() == Some(v)));
    let Some(item) = item else {
        let _ = highlight.remove_attribute("data-visible");
        return;
    };
    let first = !highlight.has_attribute("data-placed");
    let faded = !highlight.has_attribute("data-visible")
        && window().get_computed_style(&highlight).ok().flatten().is_some_and(|s| s.get_property_value("opacity").as_deref() == Ok("0"));
    let (left, top, width, height) = offset_in(&item, root);
    let style = highlight.style();
    if first || faded {
        let _ = style.set_property("transition-property", "none");
    }
    let _ = style.set_property("--motion-highlight-x", &format!("{left}px"));
    let _ = style.set_property("--motion-highlight-y", &format!("{top}px"));
    let _ = style.set_property("--motion-highlight-width", &format!("{width}px"));
    let _ = style.set_property("--motion-highlight-height", &format!("{height}px"));
    if first {
        let _ = highlight.set_attribute("data-visible", "");
    }
    if first || faded {
        // Lays it out where it lands before the transition comes back.
        highlight.get_bounding_client_rect();
        let _ = style.remove_property("transition-property");
    }
    let _ = highlight.set_attribute("data-placed", "");
    let _ = highlight.set_attribute("data-visible", "");
}

/// The root. It adds no role, state or keys: the items stay the buttons or
/// links they are. With `hover` the highlight follows the pointer and
/// keyboard focus and goes back to the chosen item when they leave; without
/// it, it marks the chosen item only and moves on a click.
#[component]
pub fn MotionHighlight(
    /// The chosen item's value. Pass your own signal to read or set it.
    #[prop(optional)]
    value: Option<RwSignal<String>>,
    /// The item chosen at first, when `value` isn't given.
    #[prop(optional, into)]
    default_value: Option<String>,
    /// Called with an item's value when it's chosen (clicked).
    #[prop(optional, into)]
    on_value_change: Option<Callback<String>>,
    /// Whether the highlight follows the pointer and keyboard focus.
    #[prop(optional)]
    hover: bool,
    /// Classes for the highlight itself (`rounded-[8px] bg-muted` by default).
    #[prop(optional, into)]
    highlight_class: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let own = RwSignal::new(default_value);
    let chosen = Signal::derive(move || match value {
        Some(v) => Some(v.get()),
        None => own.get(),
    });
    let hovered = RwSignal::new(None::<String>);
    let current = Memo::new(move |_| hovered.get().or_else(|| chosen.get()));
    provide_context(Ctx { current, chosen });

    let root = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        let current = current.get();
        let Some(root) = root.get() else { return };
        // After the items have taken their attributes.
        set_timeout(move || place(&root, current.as_deref()), Duration::ZERO);
    });
    // Items that change size, or a root that wraps, move the highlight too.
    Effect::new(move |_| {
        let Some(el) = root.get() else { return };
        let callback = Closure::<dyn Fn()>::new({
            let el = el.clone();
            move || place(&el, current.get_untracked().as_deref())
        });
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&el);
            let (watch, el) = (observer.clone(), el.clone());
            set_timeout(move || items_of(&el).iter().for_each(|i| watch.observe(i)), Duration::ZERO);
            let observer = StoredValue::new_local(observer);
            on_cleanup(move || observer.with_value(|o| o.disconnect()));
        }
        callback.forget();
    });

    // The root's own item an event came from, with its value, unless it's disabled.
    let item_of = |ev: &ev::Event| -> Option<(Element, String)> {
        let root = ev.current_target()?.dyn_into::<Element>().ok()?;
        let target = ev.target()?.dyn_into::<Element>().ok()?;
        let item = target.closest(ITEM).ok()??;
        if item.closest(ROOT).ok()?.as_ref() != Some(&root) || item.has_attribute("data-disabled") {
            return None;
        }
        let value = item.get_attribute("data-value")?;
        Some((target, value))
    };
    let set_hovered = move |next: Option<String>| {
        if hover && hovered.get_untracked() != next {
            hovered.set(next);
        }
    };
    let select = move |next: String| {
        match value {
            Some(v) => v.set(next.clone()),
            None => own.set(Some(next.clone())),
        }
        if let Some(cb) = on_value_change {
            cb.run(next);
        }
    };
    view! {
        <div
            class=merge("relative isolate", &class)
            data-slot="motion-highlight"
            node_ref=root
            on:click=move |ev| {
                if let Some((_, value)) = item_of(&ev) {
                    select(value);
                }
            }
            on:focusin=move |ev| {
                let focused = item_of(&ev).filter(|(target, _)| target.matches(":focus-visible").unwrap_or(false));
                if let Some((_, value)) = focused {
                    set_hovered(Some(value));
                }
            }
            on:focusout=move |_| set_hovered(None)
            on:pointerleave=move |_| set_hovered(None)
            on:pointerover=move |ev| set_hovered(item_of(&ev).map(|(_, value)| value))
        >
            <span
                aria-hidden="true"
                class=merge(
                    "pointer-events-none absolute left-0 top-0 -z-10 h-(--motion-highlight-height) w-(--motion-highlight-width) [translate:var(--motion-highlight-x)_var(--motion-highlight-y)] rounded-[8px] bg-muted opacity-0 delay-150 transition-[translate,width,height,opacity] duration-300 ease-[cubic-bezier(0.22,1,0.36,1)] data-visible:opacity-100 data-visible:delay-0 motion-reduce:transition-none!",
                    &highlight_class,
                )
                data-slot="motion-highlight-indicator"
            ></span>
            {children()}
        </div>
    }
}

/// Makes the one element inside it an item: a button, a link or a card.
/// That element takes `data-slot="motion-highlight-item"`, `data-value`,
/// `data-highlighted` while the highlight is behind it, `data-active` while
/// it's the chosen one and `data-disabled`, so style it with
/// `data-highlighted:text-foreground` and the like.
#[component]
pub fn MotionHighlightItem(
    #[prop(into)] value: String,
    /// Skips the item: it's never highlighted or chosen.
    #[prop(optional)]
    disabled: bool,
    children: Children,
) -> impl IntoView {
    let Ctx { current, chosen } = expect_context::<Ctx>();
    let slot = NodeRef::<leptos::html::Div>::new();
    let value = StoredValue::new(value);
    Effect::new(move |_| {
        let Some(el) = slot.get().and_then(|s| s.first_element_child()) else { return };
        let v = value.get_value();
        let _ = el.set_attribute("data-slot", "motion-highlight-item");
        let _ = el.set_attribute("data-value", &v);
        let _ = el.toggle_attribute_with_force("data-disabled", disabled);
        let _ = el.toggle_attribute_with_force("data-active", chosen.get().as_deref() == Some(v.as_str()));
        let _ = el.toggle_attribute_with_force("data-highlighted", !disabled && current.get().as_deref() == Some(v.as_str()));
    });
    // Takes no box of its own, so the element inside is the one laid out.
    view! { <div class="contents" node_ref=slot>{children()}</div> }
}
