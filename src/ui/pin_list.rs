//! A list with a Pinned section on top. Pressing a row's pin moves it up
//! into that section, pressing it again sends it back to its place, and
//! every row that shifts glides to its new spot.

use super::class::merge;
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const PIN: &str = "M12 17v5M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z";

/// One row.
#[derive(Clone, PartialEq, Debug)]
pub struct PinListItem {
    /// A unique key: what the pinned ids hold.
    pub id: &'static str,
    /// The row's title, and its pin button's name.
    pub name: &'static str,
    /// A second line under the name.
    pub info: Option<&'static str>,
    /// An icon's path on a 24x24 grid, drawn in a tile at the row's start.
    pub icon: Option<&'static str>,
}

/// Each moving part's place, by its `data-flip` key, from the root's corner.
type Boxes = HashMap<String, (f64, f64)>;

fn parts(root: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all("[data-flip]") else { return vec![] };
    (0..list.length()).filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok()).collect()
}

fn measure(root: &web_sys::Element) -> Boxes {
    let origin = root.get_bounding_client_rect();
    parts(root)
        .into_iter()
        .map(|el| {
            let b = el.get_bounding_client_rect();
            (el.get_attribute("data-flip").unwrap_or_default(), (b.left() - origin.left(), b.top() - origin.top()))
        })
        .collect()
}

/// FLIP: each part that moved is put back where it was with `translate`, then
/// let go, so its own CSS transition carries it to its new place. The row
/// that changed sections passes over the others.
fn play(root: &web_sys::Element, first: &Boxes, moved: Option<&str>) -> Boxes {
    let parts = parts(root);
    for el in &parts {
        let _ = el.style().set_property("transition", "none");
        let _ = el.style().remove_property("translate");
    }
    let last = measure(root);
    for el in &parts {
        let key = el.get_attribute("data-flip").unwrap_or_default();
        if let (Some(from), Some(to)) = (first.get(&key), last.get(&key)) {
            let _ = el.style().set_property("translate", &format!("{}px {}px", from.0 - to.0, from.1 - to.1));
        }
        let lifted = moved.is_some_and(|id| key == format!("item:{id}"));
        let _ = el.style().set_property("z-index", if lifted { "1" } else { "" });
    }
    // Read layout once, so the parts start from where they were.
    root.get_bounding_client_rect();
    for el in &parts {
        let _ = el.style().remove_property("transition");
        let _ = el.style().remove_property("translate");
    }
    last
}

/// A press on a pin, until the change it asked for renders.
#[derive(Clone)]
struct Press {
    id: &'static str,
    name: &'static str,
    was_pinned: bool,
}

/// The list. Pinned rows show in the order they were pinned, the rest in the
/// order of `items`; a section with no rows goes away, label and all.
#[component]
pub fn PinList(
    /// Every item, in the order the unpinned ones show.
    #[prop(into)]
    items: Signal<Vec<PinListItem>>,
    /// The pinned ids, in the order they show. Pass your own signal to read or
    /// change them from outside.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<String>>>,
    /// The ids pinned at first, when `value` isn't given.
    #[prop(optional)]
    default_value: Vec<&'static str>,
    /// Called with the pinned ids when an item is pinned or unpinned.
    #[prop(optional, into)]
    on_value_change: Option<Callback<Vec<String>>>,
    /// The label over the pinned items.
    #[prop(into, default = "Pinned".to_string())]
    pinned_label: String,
    /// The label over the rest.
    #[prop(into, default = "All items".to_string())]
    unpinned_label: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let pinned = value.unwrap_or_else(|| RwSignal::new(default_value.iter().map(|s| s.to_string()).collect()));
    let base = format!("pin-list-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let root = NodeRef::<Div>::new();
    let before = StoredValue::new(None::<Boxes>);
    let settled = StoredValue::new(None::<Boxes>);
    let pressed = StoredValue::new(None::<Press>);
    let said = RwSignal::new(String::new());

    let toggle = move |item: &PinListItem| {
        if let Some(root) = root.get_untracked() {
            before.set_value(Some(measure(&root)));
        }
        let was_pinned = pinned.with_untracked(|p| p.iter().any(|id| id == item.id));
        pressed.set_value(Some(Press { id: item.id, name: item.name, was_pinned }));
        let next: Vec<String> = pinned.with_untracked(|p| {
            if was_pinned {
                p.iter().filter(|id| *id != item.id).cloned().collect()
            } else {
                p.iter().cloned().chain([item.id.to_string()]).collect()
            }
        });
        pinned.set(next.clone());
        if let Some(cb) = on_value_change {
            cb.run(next);
        }
    };

    let land = move |changed: bool, now: Vec<String>| {
        // The queued frame can outlive the list when the route changes.
        let Some(el) = root.try_get_untracked().flatten() else { return };
        let first = before.try_update_value(Option::take).flatten().or_else(|| settled.get_value());
        let press = pressed.try_update_value(Option::take).flatten();
        let Some(first) = first.filter(|_| changed) else {
            settled.set_value(Some(measure(&el)));
            return;
        };
        settled.set_value(Some(play(&el, &first, press.as_ref().map(|p| p.id))));
        // Only a press that changed its item moves focus and is announced.
        if let Some(p) = press.filter(|p| now.iter().any(|id| id == p.id) != p.was_pinned) {
            if let Ok(Some(button)) = el.query_selector(&format!("[data-slot=pin-list-pin][data-value=\"{}\"]", p.id)) {
                if let Ok(button) = button.dyn_into::<web_sys::HtmlElement>() {
                    let options = web_sys::FocusOptions::new();
                    options.set_prevent_scroll(true);
                    let _ = button.focus_with_options(&options);
                    // Once the row has landed, and if focus is still there, scroll it into view.
                    set_timeout(
                        move || {
                            if document().active_element().is_some_and(|a| a == *button) {
                                if let Some(row) = button.closest("[data-slot=pin-list-item]").ok().flatten() {
                                    let o = web_sys::ScrollIntoViewOptions::new();
                                    o.set_block(web_sys::ScrollLogicalPosition::Nearest);
                                    row.scroll_into_view_with_scroll_into_view_options(&o);
                                }
                            }
                        },
                        std::time::Duration::from_millis(450),
                    );
                }
            }
            let message = format!("{} {}", p.name, if p.was_pinned { "unpinned" } else { "pinned" });
            // A status region reads only a change: the same words again get a trailing no-break space.
            said.update(|s| *s = if *s == message { format!("{message}\u{a0}") } else { message });
        }
    };
    // A new animation frame comes after the rows have moved in the DOM and
    // before the browser paints them there.
    Effect::new(move |last: Option<Vec<String>>| {
        let now = pinned.get();
        let changed = last.is_some() && last.as_ref() != Some(&now);
        let pins = now.clone();
        request_animation_frame(move || land(changed, pins));
        now
    });

    let group = move |id: &'static str, label: String| {
        let rows = move || {
            let pins = pinned.get();
            items.with(|all| {
                if id == "pinned" {
                    pins.iter().filter_map(|p| all.iter().find(|i| i.id == p).cloned()).collect::<Vec<_>>()
                } else {
                    all.iter().filter(|i| !pins.iter().any(|p| p == i.id)).cloned().collect()
                }
            })
        };
        let label_id = format!("{base}-{id}");
        view! {
            <Show when=move || !rows().is_empty()>
                <div class="flex flex-col gap-2" data-group=id data-slot="pin-list-group">
                    <p
                        class="relative px-3 text-sm font-medium text-muted-foreground transition-[translate,opacity] duration-300 ease-out starting:opacity-0 motion-reduce:transition-none"
                        data-flip=format!("label:{id}")
                        data-slot="pin-list-label"
                        id=label_id.clone()
                    >
                        {label.clone()}
                    </p>
                    <ul aria-labelledby=label_id.clone() class="flex flex-col gap-2" data-slot="pin-list-items">
                        <For each=rows key=|i| i.id let:item>
                            <li
                                class="group/pin-list-item relative flex items-center gap-3 rounded-[18px] bg-muted p-2 pe-3 transition-[translate,background-color] duration-450 ease-[cubic-bezier(0.34,1.3,0.64,1)] motion-reduce:transition-none"
                                data-flip=format!("item:{}", item.id)
                                data-pinned=(id == "pinned").then_some("")
                                data-slot="pin-list-item"
                            >
                                {item.icon.map(|d| view! {
                                    <span class="flex size-9 shrink-0 items-center justify-center rounded-[10px] bg-background text-muted-foreground shadow-xs" data-slot="pin-list-item-icon">
                                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4.5"><path d=d /></svg>
                                    </span>
                                })}
                                <span class="flex min-w-0 flex-1 flex-col">
                                    <span class="truncate text-sm font-semibold">{item.name}</span>
                                    {item.info.map(|info| view! { <span class="truncate text-xs font-medium text-muted-foreground">{info}</span> })}
                                </span>
                                <button
                                    type="button"
                                    aria-label=format!("Pin {}", item.name)
                                    aria-pressed=(id == "pinned").to_string()
                                    class="flex size-8 shrink-0 cursor-pointer items-center justify-center rounded-full outline-none transition-[opacity,background-color,color] duration-200 after:absolute after:inset-0 after:rounded-[18px] focus-visible:after:ring-[3px] focus-visible:after:ring-ring/50 aria-pressed:bg-primary aria-pressed:text-primary-foreground not-aria-pressed:bg-background not-aria-pressed:text-muted-foreground not-aria-pressed:opacity-0 not-aria-pressed:pointer-coarse:opacity-100 not-aria-pressed:focus-visible:opacity-100 not-aria-pressed:group-hover/pin-list-item:opacity-100"
                                    data-slot="pin-list-pin"
                                    data-value=item.id
                                    on:click={
                                        let item = item.clone();
                                        move |_| toggle(&item)
                                    }
                                >
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class="size-4 group-data-pinned/pin-list-item:fill-current"><path d=PIN /></svg>
                                </button>
                            </li>
                        </For>
                    </ul>
                </div>
            </Show>
        }
    };

    view! {
        <div node_ref=root class=merge("flex flex-col gap-6", &class) data-slot="pin-list">
            {group("pinned", pinned_label)}
            {group("unpinned", unpinned_label)}
            <p class="sr-only" data-slot="pin-list-status" role="status">{move || said.get()}</p>
        </div>
    }
}
