//! A row of menus across the top of a desktop-style app: File, Edit, View.
//! Each menu is a Dropdown Menu; the bar adds one tab stop for all of its
//! triggers and arrow keys that move between them.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::{overlay_handoff_from, panel, Entry, MenuCtx, PanelSpec};
use super::popover::{is_rtl, Align, Side};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub use super::dropdown_menu::{
    DropdownMenuCheckboxItem as MenubarCheckboxItem, DropdownMenuGroup as MenubarGroup,
    DropdownMenuItem as MenubarItem,
    DropdownMenuRadioGroup as MenubarRadioGroup, DropdownMenuRadioItem as MenubarRadioItem,
    DropdownMenuSeparator as MenubarSeparator, DropdownMenuShortcut as MenubarShortcut,
    DropdownMenuSub as MenubarSub, DropdownMenuSubContent as MenubarSubContent,
    DropdownMenuSubTrigger as MenubarSubTrigger, ItemVariant, MenuCheckAnimation,
};

#[derive(Clone, Copy)]
struct BarCtx {
    node: NodeRef<html::Div>,
    /// Its menus, in the order they were written.
    menus: StoredValue<Vec<MenuCtx>>,
    animated: bool,
    check_animation: MaybeProp<MenuCheckAnimation>,
}

impl BarCtx {
    fn prepare_handoff(self, next: MenuCtx) {
        if !self.animated || next.open.get_untracked() {
            return;
        }
        let bounds = self.menus.with_value(|menus| menus.iter().find_map(|other| {
            if other.id.get_value() == next.id.get_value() {
                return None;
            }
            let panel = other.root.get_untracked()?;
            if !panel.matches(":popover-open").unwrap_or(false) {
                return None;
            }
            overlay_handoff_from(panel.as_ref())
        }));
        if bounds.is_none() && next.handoff.get_value().is_some() {
            return;
        }
        next.handoff.set_value(bounds);
        if let Some(panel) = next.root.get_untracked() {
            let _ = panel.remove_attribute("data-overlay-handoff-away");
            if bounds.is_some() {
                let _ = panel.set_attribute("data-overlay-handoff", "pending");
            }
        }
    }

    fn trigger(self, menu: MenuCtx) -> Option<web_sys::HtmlElement> {
        let bar = self.node.get_untracked()?;
        bar.query_selector(&format!("[popovertarget='{}']", menu.id.get_value())).ok()??.dyn_into().ok()
    }

    /// Makes `menu`'s trigger the bar's one tab stop.
    fn tab_stop(self, menu: MenuCtx) {
        for other in self.menus.get_value() {
            if let Some(el) = self.trigger(other) {
                let _ = el.set_attribute("tabindex", if other.id.get_value() == menu.id.get_value() { "0" } else { "-1" });
            }
        }
    }
}

/// The bar. Tab reaches it once; the arrow keys move between its menus.
#[component]
pub fn Menubar(
    /// Names the bar for screen readers: say whose menus these are.
    #[prop(into, default = "Menu bar".to_string())]
    label: String,
    /// Opts into panel motion and staggered rows.
    #[prop(optional)] animated: bool,
    /// Sets the check animation for checkbox and radio items in each menu.
    #[prop(optional, into)] check_animation: MaybeProp<MenuCheckAnimation>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let bar = BarCtx { node: NodeRef::new(), menus: StoredValue::new(Vec::new()), animated, check_animation };
    Effect::new(move |_| {
        if bar.node.get().is_some() {
            if let Some(first) = bar.menus.get_value().first() {
                bar.tab_stop(*first);
            }
        }
    });
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(el) = bar.node.get_untracked() else { return };
        let menus = bar.menus.get_value();
        if menus.is_empty() {
            return;
        }
        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
        let on_trigger = target.as_ref().and_then(|t| t.get_attribute("popovertarget"));
        let at = match &on_trigger {
            Some(id) => menus.iter().position(|m| &m.id.get_value() == id),
            None => menus.iter().position(|m| m.open.get_untracked()),
        };
        let Some(at) = at else { return };
        let (next, prev) = if is_rtl(&el) { ("ArrowLeft", "ArrowRight") } else { ("ArrowRight", "ArrowLeft") };
        let last = menus.len() - 1;
        let to = match ev.key().as_str() {
            key if key == next => if at == last { 0 } else { at + 1 },
            key if key == prev => if at == 0 { last } else { at - 1 },
            "Home" if on_trigger.is_some() => 0,
            "End" if on_trigger.is_some() => last,
            _ => return,
        };
        ev.prevent_default();
        let menu = menus[to];
        bar.prepare_handoff(menu);
        bar.tab_stop(menu);
        // Focus the trigger first, so the menu hands focus back to it.
        if let Some(trigger) = bar.trigger(menu) {
            let _ = trigger.focus();
        }
        if on_trigger.is_none() {
            // A menu was open: open its neighbour on its first item.
            menu.entry.set_value(Entry::First);
            menu.open.set(true);
        }
    };
    view! {
        <div
            node_ref=bar.node
            role="menubar"
            aria-label=label
            data-slot="menubar"
            class=merge("flex min-h-8 flex-wrap items-center gap-0.5 rounded-lg border border-border p-[3px]", &class)
            on:keydown=keydown
        >
            {scoped(move || provide_context(bar), children)}
        </div>
    }
}

/// One menu in the bar: a MenubarTrigger and its MenubarContent.
#[component]
pub fn MenubarMenu(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    children: Children,
) -> impl IntoView {
    let bar = expect_context::<BarCtx>();
    let menu = MenuCtx::new(open, "menubar", bar.animated, bar.check_animation);
    bar.menus.update_value(|m| m.push(menu));
    scoped(move || provide_context(menu), children)
}

/// The menu's name in the bar. Once any menu is open, hovering another
/// trigger opens that one instead.
#[component]
pub fn MenubarTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let bar = expect_context::<BarCtx>();
    let menu = expect_context::<MenuCtx>();
    let id = menu.id.get_value();
    let keydown = move |ev: web_sys::KeyboardEvent| match ev.key().as_str() {
        "ArrowDown" => {
            ev.prevent_default();
            bar.prepare_handoff(menu);
            menu.entry.set_value(Entry::First);
            menu.open.set(true);
        }
        "Enter" | " " => {
            bar.prepare_handoff(menu);
            menu.entry.set_value(Entry::First);
        }
        _ => {}
    };
    let enter = move |_| {
        let other_open = bar.menus.get_value().iter().any(|m| m.open.get_untracked() && m.id.get_value() != menu.id.get_value());
        if other_open {
            bar.prepare_handoff(menu);
            bar.tab_stop(menu);
            menu.entry.set_value(Entry::Panel);
            menu.open.set(true);
        }
    };
    view! {
        <button
            type="button"
            role="menuitem"
            tabindex="-1"
            data-slot="menubar-trigger"
            popovertarget=id.clone()
            aria-haspopup="menu"
            aria-expanded=move || menu.open.get().to_string()
            style=format!("anchor-name: --{id}")
            class=merge(
                "flex select-none items-center rounded-sm px-1.5 py-[2px] text-sm font-medium outline-hidden hover:bg-muted focus-visible:bg-muted aria-expanded:bg-muted",
                &class,
            )
            on:keydown=keydown
            on:pointerdown=move |_| {
                bar.prepare_handoff(menu);
                menu.entry.set_value(Entry::Panel);
            }
            on:pointerenter=enter
            on:focus=move |_| bar.tab_stop(menu)
        >
            {children()}
        </button>
    }
}

/// The menu's panel, under its trigger and lined up with the bar's edge.
#[component]
pub fn MenubarContent(
    #[prop(optional)] side: Side,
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
            // 8 pixels below the bar, and 4 toward the start so it lines up
            // with the bar's border rather than the trigger.
            offset: |side| match side {
                Side::Top => "mb-2 -ms-1",
                _ => "mt-2 -ms-1",
            },
            base: "w-[anchor-size(width)] min-w-36 shadow-md",
            class,
            sub: None,
        },
        children,
    )
}
