//! A macOS-style dock: a row of icons that grow as the pointer nears them
//! and spread apart to make room, with a label over the one under the
//! pointer.

use super::class::merge;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

#[derive(Clone, Copy)]
struct Lens {
    distance: f64,
    magnification: f64,
    size: f64,
}

/// The dock's own items and separators, in the order they're drawn.
fn parts(dock: &web_sys::Element, selector: &str) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = dock.query_selector_all(selector) else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|p| p.closest("[data-slot='dock']").ok().flatten().is_some_and(|d| &d == dock))
        .collect()
}

/// Grows each icon by how near it is to `x` (from the dock's padding edge;
/// `None` puts every icon back) on a cosine falloff, and spreads the icons
/// so none overlap, from the pointer outward. Only transforms move, so the
/// layout this reads never changes.
fn magnify(dock: &web_sys::HtmlElement, x: Option<f64>, lens: Lens) {
    let mut slots: Vec<(bool, web_sys::HtmlElement, f64, f64)> = parts(dock, "[data-slot='dock-item'], [data-slot='dock-separator']")
        .into_iter()
        .map(|p| (p.get_attribute("data-slot").as_deref() == Some("dock-item"), p.clone(), p.offset_left() as f64, p.offset_width() as f64))
        .collect();
    slots.sort_by(|a, b| a.2.total_cmp(&b.2));
    let reach = (lens.magnification - lens.size).max(0.0);
    let grows: Vec<f64> = slots
        .iter()
        .map(|(item, _, start, width)| match x {
            Some(x) if *item => {
                let away = (x - start - width / 2.0).abs() / lens.distance.max(1.0);
                if away >= 1.0 { 0.0 } else { reach * (1.0 + (std::f64::consts::PI * away).cos()) / 2.0 }
            }
            _ => 0.0,
        })
        .collect();
    let before: f64 = match x {
        Some(x) => slots.iter().zip(&grows).map(|((_, _, start, width), grow)| grow * ((x - start) / width.max(1.0)).clamp(0.0, 1.0)).sum(),
        None => 0.0,
    };
    let mut total = 0.0;
    for ((_, part, _, width), grow) in slots.iter().zip(&grows) {
        let _ = part.set_attribute(
            "style",
            &format!("--dock-shift: {}px; --dock-scale: {}", total + grow / 2.0 - before, (width + grow) / width.max(1.0)),
        );
        total += grow;
    }
    let _ = dock.set_attribute(
        "style",
        &format!("--dock-size: {}px; --dock-grow-left: {before}px; --dock-grow-right: {}px", lens.size, total - before),
    );
}

/// One tab stop for the whole dock: the item last focused, else the first.
fn rove(dock: &web_sys::Element, current: Option<&web_sys::Element>) {
    let items = parts(dock, "[data-slot='dock-item']");
    let stop = current
        .cloned()
        .or_else(|| items.iter().find(|i| i.get_attribute("tabindex").as_deref() == Some("0")).map(|i| i.clone().into()))
        .or_else(|| items.first().map(|i| i.clone().into()));
    for item in &items {
        let mine: &web_sys::Element = item;
        let _ = item.set_attribute("tabindex", if Some(mine) == stop.as_ref() { "0" } else { "-1" });
    }
}

/// The dock: a toolbar, one tab stop, the arrow keys move along it.
#[component]
pub fn Dock(
    /// How far from the pointer icons still grow, in pixels.
    #[prop(default = 140.0)]
    distance: f64,
    /// An icon's size right under the pointer, in pixels.
    #[prop(default = 80.0)]
    magnification: f64,
    /// Each icon's size at rest, in pixels.
    #[prop(default = 48.0)]
    size: f64,
    #[prop(into, default = "Dock".to_string())] label: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let lens = Lens { distance, magnification, size };
    let node = NodeRef::<html::Div>::new();
    Effect::new(move |_| {
        if let Some(dock) = node.get() {
            rove(&dock, None);
        }
    });
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(dock) = node.get_untracked() else { return };
        let items = parts(&dock, "[data-slot='dock-item']:not([disabled])");
        let Some(at) = items.iter().position(|i| document().active_element().as_ref() == Some(i)) else { return };
        let (next, prev) = if is_rtl(&dock) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let last = items.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let _ = items[to].focus();
    };
    let focusin = move |ev: web_sys::FocusEvent| {
        let Some(dock) = node.get_untracked() else { return };
        let Some(item) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest("[data-slot='dock-item']").ok().flatten()) else { return };
        rove(&dock, Some(&item));
        if item.matches(":focus-visible").unwrap_or(false) {
            if let Some(item) = item.dyn_ref::<web_sys::HtmlElement>() {
                magnify(&dock, Some(item.offset_left() as f64 + item.offset_width() as f64 / 2.0), lens);
            }
        }
    };
    let focusout = move |ev: web_sys::FocusEvent| {
        let Some(dock) = node.get_untracked() else { return };
        let inside = ev.related_target().and_then(|t| t.dyn_into::<web_sys::Node>().ok()).is_some_and(|t| dock.contains(Some(&t)));
        if !inside {
            magnify(&dock, None, lens);
        }
    };
    view! {
        <div
            node_ref=node
            role="toolbar"
            aria-label=label
            aria-orientation="horizontal"
            data-slot="dock"
            style=format!("--dock-size: {size}px")
            class=merge(
                "group/dock relative isolate inline-flex w-fit max-w-full items-end gap-2 rounded-2xl p-2 before:pointer-events-none before:absolute before:inset-y-0 before:-z-10 before:[left:calc(var(--dock-grow-left,0px)*-1)] before:[right:calc(var(--dock-grow-right,0px)*-1)] before:rounded-[inherit] before:border before:border-border before:bg-background/75 before:shadow-lg before:backdrop-blur-md before:transition-[left,right] before:duration-200 before:ease-out motion-reduce:before:[left:0] motion-reduce:before:[right:0] motion-reduce:before:transition-none",
                &class,
            )
            on:keydown=keydown
            on:focusin=focusin
            on:focusout=focusout
            on:pointerleave=move |_| {
                if let Some(dock) = node.get_untracked() {
                    magnify(&dock, None, lens);
                }
            }
            on:pointermove=move |ev: web_sys::PointerEvent| {
                if ev.pointer_type() == "touch" {
                    return;
                }
                let Some(dock) = node.get_untracked() else { return };
                let x = ev.client_x() as f64 - dock.get_bounding_client_rect().left() - dock.client_left() as f64;
                magnify(&dock, Some(x), lens);
            }
        >
            {children()}
        </div>
    }
}

const ITEM: &str = "group/dock-item relative flex size-(--dock-size) shrink-0 cursor-pointer items-end justify-center outline-none [translate:var(--dock-shift,0px)_0] transition-[translate] duration-200 ease-out after:absolute after:-bottom-1.5 after:left-1/2 after:size-1 after:-translate-x-1/2 after:rounded-full after:bg-foreground/70 after:opacity-0 after:transition-opacity data-active:after:opacity-100 disabled:pointer-events-none disabled:opacity-50 motion-reduce:[translate:none] motion-reduce:transition-none";

/// One app or page in the dock: a button, or a link with `href`. Give it a
/// DockLabel: the icon is hidden from screen readers.
#[component]
pub fn DockItem(
    /// Draws the dot under the icon, as macOS marks an open app.
    #[prop(optional, into)]
    active: MaybeProp<bool>,
    /// The icon hops when clicked.
    #[prop(optional)]
    bounce: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let hop = move |ev: web_sys::MouseEvent| {
        if !bounce {
            return;
        }
        let Some(item) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let _ = item.set_attribute("data-bouncing", "");
        set_timeout(move || { let _ = item.remove_attribute("data-bouncing"); }, Duration::from_millis(260));
    };
    let class = merge(ITEM, &class);
    let data_active = move || active.get().unwrap_or(false).then_some("");
    match href {
        Some(href) => view! {
            <a href=href data-slot="dock-item" data-active=data_active class=class on:click=hop>{children()}</a>
        }
        .into_any(),
        None => view! {
            <button type="button" data-slot="dock-item" data-active=data_active class=class on:click=hop>{children()}</button>
        }
        .into_any(),
    }
}

/// The icon's tile, hidden from screen readers. It grows from its bottom
/// edge.
#[component]
pub fn DockIcon(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            data-slot="dock-icon"
            class=merge(
                "flex size-full origin-bottom items-center justify-center rounded-[24%] text-foreground [scale:var(--dock-scale,1)] transition-[scale,translate,box-shadow] duration-200 ease-out group-focus-visible/dock-item:ring-[3px] group-focus-visible/dock-item:ring-ring/50 group-data-bouncing/dock-item:[translate:0_-35%] [&_img]:size-full [&_img]:rounded-[inherit] [&_img]:object-cover [&_svg]:size-1/2 [&_svg]:shrink-0 motion-reduce:[scale:1] motion-reduce:[translate:none] motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </span>
    }
}

/// The item's name: shown over the icon on hover or keyboard focus, and
/// always its accessible name.
#[component]
pub fn DockLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            data-slot="dock-label"
            class=merge(
                "pointer-events-none absolute bottom-full left-1/2 z-10 w-max rounded-md bg-foreground px-2 py-1 text-xs font-medium text-background opacity-0 [translate:-50%_calc((1-var(--dock-scale,1))*var(--dock-size,48px)-0.5rem)] transition-[opacity,translate] duration-200 ease-out group-hover/dock-item:opacity-100 group-focus-visible/dock-item:opacity-100 motion-reduce:[translate:-50%_-0.5rem] motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </span>
    }
}

/// A thin line between groups of items.
#[component]
pub fn DockSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <hr
            aria-orientation="vertical"
            data-slot="dock-separator"
            class=merge(
                "mx-1 my-1.5 h-auto w-px shrink-0 self-stretch border-0 bg-border [translate:var(--dock-shift,0px)_0] transition-[translate] duration-200 ease-out motion-reduce:[translate:none] motion-reduce:transition-none",
                &class,
            )
        />
    }
}
