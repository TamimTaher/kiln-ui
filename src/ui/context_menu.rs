//! Right-click an area, or hold a finger on it, to open its actions at the
//! pointer. The rows are Dropdown Menu's, under their own names.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::{panel, Entry, MenuCtx, PanelSpec};
use super::popover::{is_rtl, Align, Side};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

pub use super::dropdown_menu::{
    DropdownMenuCheckboxItem as ContextMenuCheckboxItem, DropdownMenuGroup as ContextMenuGroup,
    DropdownMenuGroupLabel as ContextMenuGroupLabel, DropdownMenuItem as ContextMenuItem,
    DropdownMenuRadioGroup as ContextMenuRadioGroup, DropdownMenuRadioItem as ContextMenuRadioItem,
    DropdownMenuSeparator as ContextMenuSeparator, DropdownMenuShortcut as ContextMenuShortcut,
    DropdownMenuSub as ContextMenuSub, DropdownMenuSubContent as ContextMenuSubContent,
    DropdownMenuSubTrigger as ContextMenuSubTrigger, ItemVariant, MenuCheckAnimation,
};

/// Where the menu opens, from the trigger's top left corner.
#[derive(Clone, Copy)]
struct Point(RwSignal<(f64, f64)>);

/// Holds whether the menu is open.
#[component]
pub fn ContextMenu(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into motion from the pointer and staggered rows.
    #[prop(optional)] animated: bool,
    /// Sets the check animation for checkbox and radio items in this menu.
    #[prop(optional, into)] check_animation: MaybeProp<MenuCheckAnimation>,
    children: Children,
) -> impl IntoView {
    scoped(
        move || {
            let mut menu = MenuCtx::new(open, "context-menu", animated, check_animation);
            menu.cursor_anchor = Some(NodeRef::new());
            provide_context(menu);
            provide_context(Point(RwSignal::new((0.0, 0.0))));
        },
        children,
    )
}

/// The area that opens the menu: a right-click, a long press on a touch
/// screen, or Shift+F10 or the Menu key on something focused inside it.
#[component]
pub fn ContextMenuTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let Point(at) = expect_context::<Point>();
    let node = NodeRef::<html::Div>::new();
    let press = StoredValue::new(None::<(TimeoutHandle, f64, f64)>);
    let long_pressed = StoredValue::new(false);
    let open_at = move |x: f64, y: f64, entry: Entry| {
        let Some(el) = node.get_untracked() else { return };
        // The point is placed inside the border, so measure from there.
        let rect = el.get_bounding_client_rect();
        at.set((x - rect.left() - el.client_left() as f64, y - rect.top() - el.client_top() as f64));
        menu.close();
        menu.entry.set_value(entry);
        menu.open.set(true);
    };
    let cancel = move || {
        if let Some((timer, _, _)) = press.get_value() {
            timer.clear();
        }
        press.set_value(None);
    };
    let contextmenu = move |ev: web_sys::MouseEvent| {
        if ev.default_prevented() {
            return;
        }
        ev.prevent_default();
        if press.get_value().is_some() || ev.dyn_ref::<web_sys::PointerEvent>().is_some_and(|ev| ev.pointer_type() == "touch") {
            long_pressed.set_value(true);
        }
        cancel();
        open_at(ev.client_x() as f64, ev.client_y() as f64, Entry::Panel);
    };
    let keydown = move |ev: web_sys::KeyboardEvent| {
        if ev.default_prevented() || ev.is_composing() || !(ev.key() == "ContextMenu" || (ev.key() == "F10" && ev.shift_key())) {
            return;
        }
        let Some(el) = node.get_untracked() else { return };
        let Some(focused) = document().active_element().filter(|focused| el.contains(Some(focused))) else { return };
        ev.prevent_default();
        if !ev.repeat() {
            let rect = focused.get_bounding_client_rect();
            let x = if is_rtl(&focused) { rect.right() } else { rect.left() };
            cancel();
            open_at(x, rect.bottom(), Entry::First);
        }
    };
    on_cleanup(move || {
        if let Some(Some((timer, _, _))) = press.try_get_value() {
            timer.clear();
        }
    });
    let pointerdown = move |ev: web_sys::PointerEvent| {
        if ev.pointer_type() != "touch" {
            return;
        }
        let (x, y) = (ev.client_x() as f64, ev.client_y() as f64);
        cancel();
        long_pressed.set_value(false);
        let timer = set_timeout_with_handle(
            move || {
                press.set_value(None);
                long_pressed.set_value(true);
                open_at(x, y, Entry::Panel);
            },
            Duration::from_millis(500),
        );
        press.set_value(timer.ok().map(|t| (t, x, y)));
    };
    let pointermove = move |ev: web_sys::PointerEvent| {
        if let Some((_, x, y)) = press.get_value() {
            if (ev.client_x() as f64 - x).hypot(ev.client_y() as f64 - y) > 10.0 {
                cancel();
            }
        }
    };
    view! {
        <div
            node_ref=node
            data-slot="context-menu-trigger"
            data-popup-open=move || menu.open.get().then_some("")
            class=merge("relative select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring [-webkit-touch-callout:none]", &class)
            on:contextmenu=contextmenu
            on:keydown=keydown
            on:pointerdown=pointerdown
            on:pointermove=pointermove
            on:pointerup=move |_| cancel()
            on:pointercancel=move |_| cancel()
            on:touchend=move |ev| {
                if long_pressed.get_value() {
                    // Suppress the tap synthesized on release. Its focus change would close the menu.
                    ev.prevent_default();
                    long_pressed.set_value(false);
                }
            }
        >
            <span
                node_ref=menu.cursor_anchor.expect("ContextMenu provides a cursor anchor")
                aria-hidden="true"
                class="pointer-events-none absolute size-0"
                style=move || {
                    let (x, y) = at.get();
                    format!("left: {x}px; top: {y}px")
                }
            ></span>
            {children()}
        </div>
    }
}

/// The menu, at the pointer on the end side, flipped when there is no room.
#[component]
pub fn ContextMenuContent(
    #[prop(default = Side::InlineEnd)] side: Side,
    #[prop(default = Align::Start)] align: Align,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let id = menu.id.get_value();
    panel(
        PanelSpec {
            open: menu.open,
            entry: menu.entry,
            node: menu.root,
            id: Some(id.clone()),
            anchor: id,
            slot: menu.slot("content"),
            side,
            align,
            offset: |_| "",
            base: "min-w-[min(9rem,calc(100dvw-1rem))] shadow-md",
            class,
            sub: None,
        },
        children,
    )
}
