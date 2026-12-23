//! A bar of labeled icons: the chosen one turns primary and an underline
//! slides to it, in a row or a side rail.

use super::class::merge;
use super::dialog::scoped;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

pub use super::tabs::Orientation;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum MenuDockSize {
    Sm,
    #[default]
    Default,
    Lg,
}

#[derive(Clone, Copy)]
struct DockCtx {
    value: RwSignal<String>,
    animated: bool,
}

/// The dock's own items, in order, skipping disabled ones.
fn items(root: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = root.query_selector_all("[data-slot='menu-dock-item']:not([disabled])") else { return Vec::new() };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|item| item.closest("[data-slot='menu-dock']").ok().flatten().is_some_and(|d| &d == root))
        .collect()
}

/// Where `node` sits inside `root` by layout: (left, top, width, height).
fn offset_in(node: &web_sys::HtmlElement, root: &web_sys::Element) -> (f64, f64, f64, f64) {
    let (mut left, mut top) = (0.0, 0.0);
    let mut current = Some(node.clone());
    while let Some(el) = current {
        let el_ref: &web_sys::Element = &el;
        if el_ref == root {
            break;
        }
        left += el.offset_left() as f64;
        top += el.offset_top() as f64;
        current = el.offset_parent().and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok());
    }
    (left, top, node.offset_width() as f64, node.offset_height() as f64)
}

/// Moves the marker to the active item: under its label, a short bar under
/// its icon when it has none, or a bar on its leading edge when vertical.
fn place(root: &web_sys::HtmlElement) {
    let Some(marker) = root.query_selector("[data-slot='menu-dock-indicator']").ok().flatten() else { return };
    let Some(item) = items(root).into_iter().find(|i| i.has_attribute("data-active")) else {
        let _ = marker.remove_attribute("data-placed");
        return;
    };
    let (left, top, width, height) = offset_in(&item, root);
    let label = item.query_selector("[data-slot='menu-dock-label']").ok().flatten().and_then(|l| l.dyn_into::<web_sys::HtmlElement>().ok());
    let vertical = root.get_attribute("data-orientation").as_deref() == Some("vertical");
    let (x, y, w, h) = if vertical {
        let x = if is_rtl(root) { left + width - 3.0 } else { left };
        (x, top + height / 4.0, 3.0, height / 2.0)
    } else if let Some(label) = label {
        let (l, t, w, h) = offset_in(&label, root);
        (l, t + h + 2.0, w, 2.0)
    } else {
        (left + width / 2.0 - 8.0, top + height - 5.0, 16.0, 2.0)
    };
    let _ = marker.set_attribute("style", &format!("--menu-dock-x: {x}px; --menu-dock-y: {y}px; --menu-dock-width: {w}px; --menu-dock-height: {h}px"));
    if !marker.has_attribute("data-placed") {
        // Lands without sliding: the transition only applies once placed.
        marker.get_bounding_client_rect();
        let _ = marker.set_attribute("data-placed", "");
    }
}

/// The dock, a `nav` landmark: give it a `label` such as Main.
#[component]
pub fn MenuDock(
    /// The chosen item's value, when you keep it.
    #[prop(optional, into)]
    value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    /// A chosen item's icon hops once.
    #[prop(default = true)]
    animated: bool,
    #[prop(optional)] orientation: Orientation,
    #[prop(optional)] size: MenuDockSize,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = DockCtx { value: value.unwrap_or_else(|| RwSignal::new(default_value)), animated };
    let node = NodeRef::<html::Nav>::new();
    Effect::new(move |_| {
        ctx.value.track();
        if let Some(root) = node.get() {
            // After the items have taken their new state.
            request_animation_frame(move || place(&root));
        }
    });
    let resize = window_event_listener(leptos::ev::resize, move |_| {
        if let Some(root) = node.get_untracked() {
            place(&root);
        }
    });
    on_cleanup(move || resize.remove());
    let vertical = orientation == Orientation::Vertical;
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(root) = node.get_untracked() else { return };
        let list = items(&root);
        let Some(at) = list.iter().position(|i| document().active_element().as_ref() == Some(i)) else { return };
        let (next, prev) = match (vertical, is_rtl(&root)) {
            (true, _) => ("ArrowDown", "ArrowUp"),
            (false, false) => ("ArrowRight", "ArrowLeft"),
            (false, true) => ("ArrowLeft", "ArrowRight"),
        };
        let last = list.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let _ = list[to].focus();
    };
    view! {
        <nav
            node_ref=node
            aria-label=label
            data-slot="menu-dock"
            data-orientation=if vertical { "vertical" } else { "horizontal" }
            data-size=match size {
                MenuDockSize::Sm => "sm",
                MenuDockSize::Default => "default",
                MenuDockSize::Lg => "lg",
            }
            class=merge(
                "group/menu-dock relative inline-flex items-center gap-1 rounded-xl border border-border bg-card p-2 text-foreground shadow-sm data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch data-[size=lg]:p-3 data-[size=sm]:p-1",
                &class,
            )
            on:keydown=keydown
        >
            {scoped(move || provide_context(ctx), children)}
            <span
                aria-hidden="true"
                data-slot="menu-dock-indicator"
                class="pointer-events-none absolute top-0 left-0 h-(--menu-dock-height) w-(--menu-dock-width) rounded-full bg-primary opacity-0 [translate:var(--menu-dock-x)_var(--menu-dock-y)] data-placed:opacity-100 data-placed:transition-[translate,width,height,opacity] data-placed:duration-300 data-placed:ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none!"
            ></span>
        </nav>
    }
}

/// One section's button, or a link with `href`. It is marked
/// `aria-current` while chosen.
#[component]
pub fn MenuDockItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] href: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = expect_context::<DockCtx>();
    let value = StoredValue::new(value);
    let active = move || !disabled && ctx.value.with(|v| value.with_value(|mine| v == mine));
    let kind = if href.is_some() { "page" } else { "true" };
    let class = merge(
        "group/menu-dock-item relative flex min-w-14 cursor-pointer flex-col items-center justify-center gap-1 rounded-lg p-2 text-muted-foreground outline-none hover:bg-muted/60 hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 data-active:text-primary data-active:hover:text-primary disabled:pointer-events-none disabled:opacity-50 group-data-[size=lg]/menu-dock:min-w-16 group-data-[size=lg]/menu-dock:p-3 group-data-[size=sm]/menu-dock:min-w-12 group-data-[size=sm]/menu-dock:p-1.5",
        &class,
    );
    let choose = move |ev: web_sys::MouseEvent| {
        ctx.value.set(value.get_value());
        if ctx.animated {
            if let Some(item) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                let _ = item.set_attribute("data-hop", "");
                set_timeout(move || { let _ = item.remove_attribute("data-hop"); }, Duration::from_millis(180));
            }
        }
    };
    let v = value.get_value();
    match href {
        Some(href) => view! {
            <a href=href data-slot="menu-dock-item" data-value=v data-active=move || active().then_some("") aria-current=move || active().then_some(kind) class=class on:click=choose>
                {children()}
            </a>
        }
        .into_any(),
        None => view! {
            <button
                type="button"
                disabled=disabled
                data-slot="menu-dock-item"
                data-value=v
                data-active=move || active().then_some("")
                aria-current=move || active().then_some(kind)
                class=class
                on:click=choose
            >
                {children()}
            </button>
        }
        .into_any(),
    }
}

/// The item's icon, hidden from screen readers. It hops when chosen.
#[component]
pub fn MenuDockIcon(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            aria-hidden="true"
            data-slot="menu-dock-icon"
            class=merge(
                "flex items-center justify-center transition-[translate] duration-150 ease-out group-data-hop/menu-dock-item:[translate:0_-30%] [&_svg]:size-5 [&_svg]:shrink-0 group-data-[size=lg]/menu-dock:[&_svg]:size-6 group-data-[size=sm]/menu-dock:[&_svg]:size-4 motion-reduce:[translate:none] motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </span>
    }
}

/// The item's name, under its icon.
#[component]
pub fn MenuDockLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span
            data-slot="menu-dock-label"
            class=merge(
                "whitespace-nowrap text-sm font-medium leading-5 group-data-[size=lg]/menu-dock:text-base group-data-[size=lg]/menu-dock:leading-6 group-data-[size=sm]/menu-dock:text-xs group-data-[size=sm]/menu-dock:leading-4",
                &class,
            )
        >
            {children()}
        </span>
    }
}
