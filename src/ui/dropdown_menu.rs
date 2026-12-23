//! A button that opens a list of actions, with submenus, checkbox and radio
//! rows and shortcut hints. Context Menu and Menubar are built from the same
//! parts. Each panel is a `popover="auto"` element, and a submenu's panel
//! sits inside its parent's, so the browser closes them in order: Escape or
//! a press outside closes the innermost one first.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::dialog::scoped;
use super::icon::Icon;
use super::popover::{area, gap, is_rtl, physical, Align, Side};
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

pub(super) fn next_id(prefix: &str) -> String {
    format!("{prefix}-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";
const CHEVRON_RIGHT: &str = "M9 18l6-6-6-6";

/// How checks appear and disappear in an animated menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuCheckAnimation {
    Draw,
    Pop,
}

impl MenuCheckAnimation {
    fn attr(self) -> &'static str {
        match self {
            Self::Draw => "draw",
            Self::Pop => "pop",
        }
    }
}

/// Where focus lands as a panel opens: on the panel itself (a pointer
/// opened it), or on its first or last item (a key did).
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Entry {
    Panel,
    First,
    Last,
}

#[derive(Clone, Copy)]
pub(super) struct MenuCtx {
    pub(super) open: RwSignal<bool>,
    pub(super) id: StoredValue<String>,
    /// The top panel. Hiding it hides every submenu inside it too.
    pub(super) root: NodeRef<html::Div>,
    pub(super) cursor_anchor: Option<NodeRef<html::Span>>,
    /// `dropdown-menu`, `context-menu` or `menubar`: the start of each part's
    /// `data-slot`.
    pub(super) slot: &'static str,
    pub(super) entry: StoredValue<Entry>,
    pub(super) animated: bool,
    pub(super) check_animation: MaybeProp<MenuCheckAnimation>,
    pub(super) handoff: StoredValue<Option<OverlayBounds>>,
}

impl MenuCtx {
    pub(super) fn new(open: Option<RwSignal<bool>>, slot: &'static str, animated: bool, check_animation: MaybeProp<MenuCheckAnimation>) -> Self {
        MenuCtx {
            open: open.unwrap_or_else(|| RwSignal::new(false)),
            id: StoredValue::new(next_id(slot)),
            root: NodeRef::new(),
            cursor_anchor: None,
            slot,
            entry: StoredValue::new(Entry::Panel),
            animated,
            check_animation,
            handoff: StoredValue::new(None),
        }
    }

    pub(super) fn slot(self, part: &str) -> String {
        format!("{}-{part}", self.slot)
    }

    /// Closes the menu and every submenu in it.
    pub(super) fn close(self) {
        if let Some(el) = self.root.get_untracked() {
            let _ = el.hide_popover();
        }
        self.open.set(false);
    }
}

#[derive(Clone, Copy)]
pub(super) struct OverlayBounds {
    left: f64,
    top: f64,
    width: f64,
    height: f64,
}

/// Uses the visible bounds, including a handoff already in progress.
pub(super) fn overlay_handoff_from(panel: &web_sys::Element) -> Option<OverlayBounds> {
    let bounds = panel.get_bounding_client_rect();
    if bounds.width() == 0.0 || bounds.height() == 0.0 {
        return None;
    }
    let _ = panel.set_attribute("data-overlay-handoff-away", "");
    Some(OverlayBounds { left: bounds.left(), top: bounds.top(), width: bounds.width(), height: bounds.height() })
}

pub(super) fn overlay_handoff_to(panel: &web_sys::HtmlElement, from: OverlayBounds) {
    let bounds = panel.get_bounding_client_rect();
    if bounds.width() == 0.0 || bounds.height() == 0.0 {
        let _ = panel.remove_attribute("data-overlay-handoff");
        return;
    }
    let style = panel.style();
    let _ = style.set_property("--overlay-handoff-offset", &format!("{}px {}px", from.left - bounds.left(), from.top - bounds.top()));
    let _ = style.set_property("--overlay-handoff-scale", &format!("{} {}", from.width / bounds.width(), from.height / bounds.height()));
    let _ = panel.set_attribute("data-overlay-handoff", "running");
}

#[derive(Clone, Copy)]
pub(super) struct SubCtx {
    open: RwSignal<bool>,
    id: StoredValue<String>,
    trigger: NodeRef<html::Div>,
    panel: NodeRef<html::Div>,
    entry: StoredValue<Entry>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl SubCtx {
    fn show(self, entry: Entry) {
        if let Some(timer) = self.timer.get_value() {
            timer.clear();
            self.timer.set_value(None);
        }
        if let Some(panel) = self.panel.get_untracked().filter(|el| el.matches(":popover-open").unwrap_or(false)) {
            if entry != Entry::Panel {
                focus_entry(&panel, entry);
            }
            return;
        }
        self.entry.set_value(entry);
        self.open.set(true);
        if let Some(el) = self.trigger.get_untracked() {
            let _ = el.focus();
        }
    }
}

// ---------------------------------------------------------------------------
// Panels

/// The items a panel moves between: its own rows, not a submenu's, and not
/// disabled ones.
fn items(panel: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let Ok(list) = panel.query_selector_all("[role^='menuitem']:not([aria-disabled='true'])") else {
        return Vec::new();
    };
    (0..list.length())
        .filter_map(|i| list.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .filter(|el| el.closest("[role='menu']").ok().flatten().is_some_and(|menu| &menu == panel))
        .collect()
}

/// Hides the submenus open beside `item`, in its own panel, except `keep`.
fn close_subs_beside(item: &web_sys::Element, keep: Option<&web_sys::Element>) {
    let Some(panel) = item.closest("[role='menu']").ok().flatten() else { return };
    let Ok(open) = panel.query_selector_all("[role='menu']:popover-open") else { return };
    for el in (0..open.length()).filter_map(|i| open.item(i)?.dyn_into::<web_sys::HtmlElement>().ok()) {
        let parent = el.parent_element().and_then(|p| p.closest("[role='menu']").ok().flatten());
        if parent.as_ref() == Some(&panel) && keep != Some(&el) {
            let _ = el.hide_popover();
        }
    }
}

/// Moves focus onto a row under the pointer, so hover and the arrow keys
/// share one highlight, and closes a submenu open beside it.
fn hover(ev: web_sys::PointerEvent) {
    if ev.pointer_type() == "touch" {
        return;
    }
    let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    if document().active_element().as_ref() != Some(&el) {
        let _ = el.focus();
    }
    close_subs_beside(&el, None);
}

/// Clears the highlight when the pointer leaves a row.
fn unhover(ev: web_sys::PointerEvent) {
    if ev.pointer_type() == "touch" {
        return;
    }
    let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) else { return };
    if document().active_element().as_ref() == Some(&el) {
        if let Some(panel) = el.closest("[role='menu']").ok().flatten().and_then(|p| p.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = panel.focus();
        }
    }
}

fn focus_entry(panel: &web_sys::HtmlElement, entry: Entry) {
    let rows = items(panel);
    let _ = match entry {
        Entry::First => rows.first().map_or_else(|| panel.focus(), |el| el.focus()),
        Entry::Last => rows.last().map_or_else(|| panel.focus(), |el| el.focus()),
        Entry::Panel => panel.focus(),
    };
}

/// Arrow keys, Home, End, typeahead and Enter inside one panel. Returns
/// whether it handled the key; the rest bubble up (a Menubar takes the
/// sideways arrows).
fn panel_keys(ev: &web_sys::KeyboardEvent, panel: &web_sys::HtmlElement, sub: Option<SubCtx>) -> bool {
    let rows = items(panel);
    let active = document().active_element();
    let at = rows.iter().position(|el| active.as_ref() == Some(el));
    let last = rows.len().saturating_sub(1);
    let go = |i: usize| rows.get(i).map(|el| el.focus());
    let close = if is_rtl(panel) { "ArrowRight" } else { "ArrowLeft" };
    match ev.key().as_str() {
        "ArrowDown" => go(at.map_or(0, |i| if i >= last { 0 } else { i + 1 })),
        "ArrowUp" => go(at.map_or(last, |i| if i == 0 { last } else { i - 1 })),
        "Home" => go(0),
        "End" => go(last),
        "Enter" | " " => at.map(|i| rows[i].click()).map(|_| Ok(())),
        key if (key == close || key == "Escape") && sub.is_some() => {
            let restored = sub.and_then(|s| s.trigger.get_untracked()).map(|t| t.focus());
            let _ = panel.hide_popover();
            restored
        }
        key if key.chars().count() == 1 && !ev.ctrl_key() && !ev.meta_key() && !ev.alt_key() => {
            let key = key.to_lowercase();
            let start = at.map_or(0, |i| i + 1);
            let hit = (0..rows.len())
                .map(|n| (start + n) % rows.len())
                .find(|&i| rows[i].text_content().unwrap_or_default().trim().to_lowercase().starts_with(&key));
            hit.and_then(go)
        }
        _ => None,
    }
    .is_some()
}

pub(super) struct PanelSpec {
    pub(super) open: RwSignal<bool>,
    pub(super) entry: StoredValue<Entry>,
    pub(super) node: NodeRef<html::Div>,
    /// The element id, for the trigger's `popovertarget`.
    pub(super) id: Option<String>,
    /// The anchor it is placed against, without the leading `--`.
    pub(super) anchor: String,
    pub(super) slot: String,
    pub(super) side: Side,
    pub(super) align: Align,
    /// Gap and offset classes for a physical side.
    pub(super) offset: fn(Side) -> &'static str,
    /// Width and shadow classes.
    pub(super) base: &'static str,
    pub(super) class: String,
    pub(super) sub: Option<SubCtx>,
}

/// Fit the panel to the room on its chosen side, then clamp it across that side.
fn place_panel(
    panel: &web_sys::HtmlElement,
    anchor: &web_sys::Element,
    side: Side,
    align: Align,
    submenu: bool,
    dropdown: bool,
) -> Side {
    let Some(viewport) = document().document_element() else { return side };
    let (width, height) = (viewport.client_width() as f64, viewport.client_height() as f64);
    let rect = anchor.get_bounding_client_rect();
    let rtl = is_rtl(panel);
    let (mut side, mut alignment) = physical(side, align, rtl);
    let position = panel.style();
    let edge = 8.0;
    let gap = 4.0;
    if dropdown {
        let _ = position.set_property("--menu-anchor-width", &format!("{}px", rect.width()));
    }
    let panel_width = f64::from(panel.offset_width());
    let panel_height = f64::from(if dropdown { panel.scroll_height() } else { panel.offset_height() });
    let horizontal = matches!(side, Side::Left | Side::Right);
    if dropdown && horizontal && (rect.left() - edge).max(width - edge - rect.right()) < panel_width {
        (side, alignment) = physical(Side::Bottom, align, rtl);
    }
    let aligned = |start: f64, end: f64, size: f64| match alignment {
        Align::Start => start - if submenu { gap } else { 0.0 },
        Align::Center => (start + end - size) / 2.0,
        Align::End => end - size + if submenu { gap } else { 0.0 },
    };
    let fits_before = |prefer_before: bool, start: f64, end: f64, size: f64, extent: f64| {
        let before = start - gap - edge;
        let after = extent - edge - end - gap;
        if prefer_before {
            before >= size || before >= after
        } else {
            after < size && before > after
        }
    };
    let (x, y, placement) = if matches!(side, Side::Left | Side::Right) {
        if dropdown {
            let _ = position.remove_property("--menu-available-height");
        }
        let spacing = if dropdown && submenu { -2.0 } else { gap };
        let (x, placement) = if fits_before(side == Side::Left, rect.left(), rect.right(), panel_width, width) {
            (rect.left() - spacing - panel_width, Side::Left)
        } else {
            (rect.right() + spacing, Side::Right)
        };
        (x, aligned(rect.top(), rect.bottom(), f64::from(panel.offset_height())), placement)
    } else {
        let above = fits_before(side == Side::Top, rect.top(), rect.bottom(), panel_height, height);
        if dropdown {
            let space = if above { rect.top().min(height) - edge - gap } else { height - edge - rect.bottom().max(0.0) - gap };
            let _ = position.set_property("--menu-available-height", &format!("{}px", space.max(0.0)));
        }
        let (y, placement) = if above {
            (rect.top() - gap - f64::from(panel.offset_height()), Side::Top)
        } else {
            (rect.bottom() + gap, Side::Bottom)
        };
        (aligned(rect.left(), rect.right(), panel_width), y, placement)
    };
    let x = x.clamp(edge, (width - edge - panel_width).max(edge));
    let y = y.clamp(edge, (height - edge - f64::from(panel.offset_height())).max(edge));
    let _ = position.set_property("left", &format!("{x}px"));
    let _ = position.set_property("top", &format!("{y}px"));
    placement
}

/// One menu panel: the top one or a submenu's.
pub(super) fn panel(spec: PanelSpec, children: Children) -> impl IntoView {
    let PanelSpec { open, entry, node, id, anchor, slot, side, align, offset, base, class, sub } = spec;
    let menu = expect_context::<MenuCtx>();
    let cursor_anchor = menu.cursor_anchor;
    let dropdown = menu.slot == "dropdown-menu";
    let positioned = dropdown || cursor_anchor.is_some();
    let motion = menu.animated.then_some(if cursor_anchor.is_some() && sub.is_none() { "pointer" } else { "menu" });
    let placed = RwSignal::new((side, align));
    let popover_id = StoredValue::new(id.clone());
    let trigger_id = format!("{anchor}-trigger");
    let anchor_id = StoredValue::new(trigger_id.clone());
    let reposition = move || {
        let Some(el) = node.get_untracked() else { return };
        if !el.matches(":popover-open").unwrap_or(false) {
            return;
        }
        let anchor = match sub {
            Some(sub) => sub.trigger.get_untracked().map(|trigger| trigger.unchecked_into::<web_sys::Element>()),
            None => match cursor_anchor {
                Some(cursor) => cursor.get_untracked().map(|point| point.unchecked_into::<web_sys::Element>()),
                None => anchor_id.with_value(|id| document().get_element_by_id(id))
                    .or_else(|| popover_id.with_value(|id| id.as_ref().and_then(|id| {
                        document().query_selector(&format!("[popovertarget='{id}']")).ok().flatten()
                    }))),
            },
        };
        if let Some(anchor) = anchor {
            let actual = place_panel(&el, &anchor, side, align, sub.is_some(), dropdown);
            placed.set((actual, align));
        }
    };
    Effect::new(move |_| {
        let want = open.get();
        let Some(el) = node.get() else { return };
        let from = if want && sub.is_none() && menu.animated { menu.handoff.get_value() } else { None };
        if want {
            let _ = el.remove_attribute("data-overlay-handoff-away");
            if from.is_some() {
                let _ = el.set_attribute("data-overlay-handoff", "pending");
                let _ = el.set_attribute("data-overlay-handed-off", "");
            } else {
                let _ = el.remove_attribute("data-overlay-handoff");
                let _ = el.remove_attribute("data-overlay-handed-off");
            }
        }
        if el.matches(":popover-open").unwrap_or(false) != want {
            let _ = if want { el.show_popover() } else { el.hide_popover() };
        }
        if let Some(from) = from {
            overlay_handoff_to(el.as_ref(), from);
            menu.handoff.set_value(None);
        }
        if want && positioned {
            reposition();
            let resize = window_event_listener(leptos::ev::resize, move |_| reposition());
            // Capture also sees scroll in a nested scroll container.
            let scroll = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| reposition());
            let _ = window().add_event_listener_with_callback_and_bool("scroll", scroll.as_ref().unchecked_ref(), true);
            let scroll = StoredValue::new_local(scroll);
            on_cleanup(move || {
                resize.remove();
                let _ = scroll.try_with_value(|callback| {
                    window().remove_event_listener_with_callback_and_bool("scroll", callback.as_ref().unchecked_ref(), true)
                });
            });
        }
    });
    let toggle = move |_| {
        let Some(el) = node.get_untracked() else { return };
        let is_open = el.matches(":popover-open").unwrap_or(false);
        // An opening requested by the signal already initialized the motion.
        // Only synchronize native changes back to the signal.
        if open.get_untracked() != is_open {
            open.set(is_open);
        }
        // Closing with focus still inside (a chosen item, or a menu that
        // opened from another's row) hands focus back to what opened it.
        let inside = document().active_element().is_some_and(|a| el.contains(Some(&a)));
        if !is_open && inside {
            let opener = match sub {
                Some(sub) => sub.trigger.get_untracked().map(|t| t.unchecked_into::<web_sys::HtmlElement>()),
                None => popover_id.with_value(|id| id.as_ref()
                    .and_then(|id| document().query_selector(&format!("[popovertarget='{id}']")).ok().flatten())
                    .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())),
            };
            if let Some(opener) = opener {
                let _ = opener.focus();
            }
        }
        if is_open {
            if positioned {
                reposition();
            } else {
                placed.set(physical(side, align, is_rtl(&el)));
            }
            // A submenu opened by the pointer leaves focus on its row.
            if sub.is_none() || entry.get_value() != Entry::Panel {
                focus_entry(&el, entry.get_value());
            }
            entry.set_value(Entry::Panel);
        }
    };
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(el) = node.get_untracked() else { return };
        if panel_keys(&ev, &el, sub) {
            ev.prevent_default();
            ev.stop_propagation();
        }
    };
    // Tabbing out of the top panel closes it.
    let top = id.clone();
    let focusout = move |ev: web_sys::FocusEvent| {
        let Some(top) = top.as_ref().filter(|_| sub.is_none()) else { return };
        let (Some(el), Some(to)) = (node.get_untracked(), ev.related_target()) else { return };
        let Ok(to) = to.dyn_into::<web_sys::Element>() else { return };
        if !el.contains(Some(&to)) && to.get_attribute("popovertarget").as_ref() != Some(top) {
            open.set(false);
        }
    };
    let class = move || {
        let (side, align) = placed.get();
        let panel_style = format!("z-50 m-0 max-h-[calc(100dvh-1rem)] max-w-[calc(100vw-2rem)] overflow-y-auto overflow-x-hidden rounded-lg border-0 bg-card p-1 text-sm text-foreground ring-1 ring-foreground/10 outline-none {base}");
        let panel_style = if cursor_anchor.is_some() {
            merge(&panel_style, "fixed inset-auto w-max max-w-[calc(100dvw-1rem)] wrap-anywhere")
        } else if dropdown {
            merge(&panel_style, "fixed inset-auto max-h-[min(var(--menu-available-height,100dvh),calc(100dvh-1rem))] max-w-[calc(100dvw-1rem)] wrap-anywhere")
        } else {
            format!("{panel_style} [position-try-fallbacks:flip-block,flip-inline,flip-block_flip-inline] {} {}", offset(side), area(side, align))
        };
        merge(&panel_style, &class)
    };
    view! {
        <div
            node_ref=node
            id=id
            popover="auto"
            role="menu"
            aria-labelledby=dropdown.then_some(trigger_id)
            tabindex="-1"
            data-slot=slot
            data-overlay-motion=motion
            data-side=move || match placed.get().0 {
                Side::Top => "top",
                Side::Left => "left",
                Side::Right => "right",
                _ => "bottom",
            }
            style=(!positioned).then(|| format!("position-anchor: --{anchor}"))
            class=class
            on:toggle=toggle
            on:keydown=keydown
            on:focusout=focusout
            on:animationend=move |event: leptos::ev::AnimationEvent| {
                if event.animation_name() == "kiln-overlay-handoff" {
                    if let Some(el) = node.get_untracked() {
                        let _ = el.remove_attribute("data-overlay-handoff");
                    }
                }
            }
            on:focusin=move |ev: web_sys::FocusEvent| {
                if motion.is_none() {
                    return;
                }
                let Some(panel) = node.get_untracked() else { return };
                let row = ev.target().and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .and_then(|target| target.closest("[data-overlay-row]").ok().flatten())
                    .filter(|row| row.closest("[role=menu]").ok().flatten().as_ref() == Some(panel.as_ref()));
                let style = web_sys::HtmlElement::style(&panel);
                if let Some(row) = row {
                    let bounds = panel.get_bounding_client_rect();
                    let ratio = bounds.width() / f64::from(panel.offset_width().max(1));
                    if ratio > 0.0 {
                        let row_bounds = row.get_bounding_client_rect();
                        let top = (row_bounds.top() - bounds.top()) / ratio + f64::from(panel.scroll_top());
                        let _ = style.set_property("--overlay-highlight-top", &format!("{top}px"));
                        let _ = style.set_property("--overlay-highlight-height", &format!("{}px", row_bounds.height() / ratio));
                        let color = if row.get_attribute("data-variant").as_deref() == Some("destructive") {
                            "color-mix(in srgb, var(--color-destructive) 15%, transparent)"
                        } else {
                            "var(--color-muted)"
                        };
                        let _ = style.set_property("--overlay-highlight-color", color);
                        let _ = style.set_property("--overlay-highlight-opacity", "1");
                    }
                } else {
                    let _ = style.set_property("--overlay-highlight-opacity", "0");
                }
            }
        >
            {motion.is_some().then(|| view! { <span data-overlay-highlight="" aria-hidden="true" /> })}
            {children()}
        </div>
    }
}

// ---------------------------------------------------------------------------
// Dropdown Menu

/// Holds whether the menu is open.
#[component]
pub fn DropdownMenu(
    /// Whether it is open, when you keep that.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Opts into panel motion and staggered rows.
    #[prop(optional)] animated: bool,
    /// Sets the check animation for checkbox and radio items in this menu.
    #[prop(optional, into)] check_animation: MaybeProp<MenuCheckAnimation>,
    children: Children,
) -> impl IntoView {
    scoped(move || provide_context(MenuCtx::new(open, "dropdown-menu", animated, check_animation)), children)
}

/// The button that opens the menu. Enter, Space and ArrowDown open it on
/// its first item, ArrowUp on its last.
#[component]
pub fn DropdownMenuTrigger(
    #[prop(default = Variant::Outline)] variant: Variant,
    #[prop(optional)] size: Size,
    /// A bare `<button>` with only `class`, for a trigger inside text such
    /// as a breadcrumb.
    #[prop(optional)]
    plain: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let id = menu.id.get_value();
    let trigger_id = format!("{id}-trigger");
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let entry = match ev.key().as_str() {
            "Enter" | " " | "ArrowDown" => Entry::First,
            "ArrowUp" => Entry::Last,
            _ => return,
        };
        menu.entry.set_value(entry);
        if ev.key().starts_with("Arrow") {
            ev.prevent_default();
            if let Some(panel) = menu.root.get_untracked().filter(|panel| panel.matches(":popover-open").unwrap_or(false)) {
                focus_entry(&panel, entry);
            } else {
                menu.open.set(true);
            }
        }
    };
    if plain {
        return view! {
            <button
                type="button"
                id=trigger_id
                data-slot="dropdown-menu-trigger"
                popovertarget=id.clone()
                aria-haspopup="menu"
                aria-expanded=move || menu.open.get().to_string()
                style=format!("anchor-name: --{id}")
                class=class
                on:keydown=keydown
                on:pointerdown=move |_| menu.entry.set_value(Entry::Panel)
            >
                {children()}
            </button>
        }
        .into_any();
    }
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:id=trigger_id
            attr:data-slot="dropdown-menu-trigger"
            attr:popovertarget=id.clone()
            attr:aria-haspopup="menu"
            attr:aria-expanded=move || menu.open.get().to_string()
            attr:style=format!("anchor-name: --{id}")
            on:keydown=keydown
            on:pointerdown=move |_| menu.entry.set_value(Entry::Panel)
        >
            {children()}
        </Button>
    }
    .into_any()
}

/// The list, under the trigger and lined up with its start edge unless
/// `side` and `align` say otherwise. As wide as the trigger, and at least
/// 128 pixels.
#[component]
pub fn DropdownMenuContent(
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
            offset: gap,
            base: "w-(--menu-anchor-width) min-w-[min(8rem,calc(100dvw-1rem))] shadow-md",
            class,
            sub: None,
        },
        children,
    )
}

/// Labels a set of items for screen readers. Put a GroupLabel first to
/// show the name.
#[component]
pub fn DropdownMenuGroup(children: Children) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let group = GroupCtx { label: StoredValue::new(next_id("menu-group-label")), labelled: RwSignal::new(false) };
    view! {
        <div
            role="group"
            data-slot=menu.slot("group")
            aria-labelledby=move || group.labelled.get().then(|| group.label.get_value())
        >
            {scoped(move || provide_context(group), children)}
        </div>
    }
}

#[derive(Clone, Copy)]
struct GroupCtx {
    label: StoredValue<String>,
    labelled: RwSignal<bool>,
}

/// A small heading over a group. It can't be chosen, and the arrow keys
/// pass over it. `inset` lines it up with rows that have an icon or a check.
#[component]
pub fn DropdownMenuGroupLabel(
    #[prop(optional)] inset: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let group = use_context::<GroupCtx>();
    if let Some(group) = group {
        group.labelled.set(true);
    }
    let id = group.map(|g| g.label.get_value());
    view! {
        <div
            id=id
            data-slot=menu.slot("label")
            data-overlay-row=""
            data-inset=inset.then_some("")
            class=merge("px-1.5 py-1 text-xs font-medium text-muted-foreground data-inset:ps-7", &class)
        >
            {children()}
        </div>
    }
}

const ROW: &str = "group/menu-item relative flex cursor-default select-none items-center gap-1.5 rounded-md px-1.5 py-1 text-sm outline-hidden focus:bg-muted focus:text-foreground data-inset:ps-7 aria-disabled:pointer-events-none aria-disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4";

/// The look of an item.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum ItemVariant {
    #[default]
    Default,
    /// Red, for delete and other actions that can't be undone. It asks for
    /// no confirmation.
    Destructive,
}

/// One action. Choosing it closes the menu; add `on:click` for what it does.
#[component]
pub fn DropdownMenuItem(
    #[prop(optional)] variant: ItemVariant,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] inset: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    view! {
        <div
            role="menuitem"
            tabindex="-1"
            data-slot=menu.slot("item")
            data-overlay-row=""
            data-variant=match variant {
                ItemVariant::Default => "default",
                ItemVariant::Destructive => "destructive",
            }
            data-inset=inset.then_some("")
            aria-disabled=disabled.then_some("true")
            class=merge(
                &format!("{ROW} data-[variant=destructive]:text-destructive data-[variant=destructive]:focus:bg-destructive/10 data-[variant=destructive]:focus:text-destructive dark:data-[variant=destructive]:focus:bg-destructive/20"),
                &class,
            )
            on:pointermove=hover
            on:pointerleave=unhover
            on:click=move |_| {
                if !disabled {
                    menu.close();
                }
            }
        >
            {children()}
        </div>
    }
}

fn animated_check(slot: &'static str, animation: impl Fn() -> Option<MenuCheckAnimation> + Send + Sync + 'static, checked: impl Fn() -> bool + Send + Sync + 'static) -> impl IntoView {
    view! {
        <svg data-slot=slot aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor"
            stroke-width="2" stroke-linecap="round" stroke-linejoin="round"
            class="size-4 opacity-0 data-checked:opacity-100"
            data-menu-check-animation=move || animation().map(MenuCheckAnimation::attr)
            data-checked=move || checked().then_some("")><path attr:pathLength="1" d=CHECK /></svg>
    }
}

/// A row with a check mark for an on or off setting. It toggles and the
/// menu stays open.
#[component]
pub fn DropdownMenuCheckboxItem(
    /// Whether it is checked, when you keep that.
    #[prop(optional, into)]
    checked: Option<RwSignal<bool>>,
    /// Whether it starts checked, when you don't keep `checked`.
    #[prop(optional)]
    default_checked: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] inset: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let checked = checked.unwrap_or_else(|| RwSignal::new(default_checked));
    view! {
        <div
            role="menuitemcheckbox"
            tabindex="-1"
            aria-checked=move || checked.get().to_string()
            aria-disabled=disabled.then_some("true")
            data-slot=menu.slot("checkbox-item")
            data-overlay-row=""
            data-inset=inset.then_some("")
            class=merge(&format!("{ROW} pe-8"), &class)
            on:pointermove=hover
            on:pointerleave=unhover
            on:click=move |_| {
                if !disabled {
                    checked.update(|c| *c = !*c);
                }
            }
        >
            <span class="pointer-events-none absolute end-2 flex items-center justify-center">
                {if menu.animated {
                    animated_check("menu-checkbox-mark", move || Some(menu.check_animation.get().unwrap_or(MenuCheckAnimation::Draw)), move || checked.get()).into_any()
                } else {
                    (move || checked.get().then(|| view! { <Icon d=CHECK /> })).into_any()
                }}
            </span>
            {children()}
        </div>
    }
}

#[derive(Clone, Copy)]
struct RadioCtx {
    chosen: RwSignal<String>,
    rows: RwSignal<Vec<RadioRow>>,
}

struct RadioRow {
    id: usize,
    value: String,
    node: NodeRef<html::Div>,
}

/// Rows where exactly one is chosen, such as a position or a theme.
#[component]
pub fn DropdownMenuRadioGroup(
    /// The chosen row's value.
    #[prop(into)]
    value: RwSignal<String>,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let radio = RadioCtx { chosen: value, rows: RwSignal::new(Vec::new()) };
    provide_context(radio);
    let marker = RwSignal::new(None::<i32>);
    if menu.animated {
        Effect::new(move |_| {
            let chosen = value.get();
            if !menu.open.get() || menu.check_animation.get() != Some(MenuCheckAnimation::Pop) {
                marker.set(None);
                return;
            }
            let selected = radio.rows.with(|rows| rows.iter().find(|row| row.value == chosen).map(|row| row.node));
            let Some(row) = selected.and_then(|row| row.get()) else { marker.set(None); return };
            request_animation_frame(move || {
                if !marker.is_disposed() {
                    let height = row.offset_height();
                    marker.set((height > 0).then(|| row.offset_top() + height / 2 - 8));
                }
            });
        });
    }
    view! {
        <div role="group" data-slot=menu.slot("radio-group") class="relative"
            data-menu-radio-positioned=move || marker.get().map(|_| "")>
            {children()}
            {menu.animated.then(|| view! {
                <span data-slot="menu-radio-glide" aria-hidden="true" hidden=move || marker.get().is_none()
                    class="pointer-events-none absolute end-2 top-0 size-4 motion-safe:transition-transform motion-safe:duration-250 motion-safe:ease-out [&_svg]:size-4"
                    style:transform=move || marker.get().map(|y| format!("translateY({y}px)"))>
                    <Icon d=CHECK />
                </span>
            })}
        </div>
    }
}

/// One choice in a radio group. Choosing it moves the mark and the menu
/// stays open.
#[component]
pub fn DropdownMenuRadioItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] inset: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let radio = expect_context::<RadioCtx>();
    let chosen = radio.chosen;
    let row = NodeRef::<html::Div>::new();
    if menu.animated {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        radio.rows.update(|rows| rows.push(RadioRow { id, value: value.clone(), node: row }));
        on_cleanup(move || { let _ = radio.rows.try_update(|rows| rows.retain(|item| item.id != id)); });
    }
    let value = StoredValue::new(value);
    let on = move || chosen.with(|c| value.with_value(|v| c == v));
    view! {
        <div
            node_ref=row
            role="menuitemradio"
            tabindex="-1"
            aria-checked=move || on().to_string()
            aria-disabled=disabled.then_some("true")
            data-slot=menu.slot("radio-item")
            data-overlay-row=""
            data-inset=inset.then_some("")
            class=merge(&format!("{ROW} pe-8"), &class)
            on:pointermove=hover
            on:pointerleave=unhover
            on:click=move |_| {
                if !disabled {
                    chosen.set(value.get_value());
                }
            }
        >
            <span class="pointer-events-none absolute end-2 flex items-center justify-center">
                {if menu.animated {
                    view! {
                        <span aria-hidden="true" data-slot="menu-radio-mark" data-checked=move || on().then_some("")
                            hidden=move || menu.check_animation.get().is_some()
                            class="size-1.5 rounded-full bg-current opacity-0 data-checked:opacity-100 motion-safe:scale-0 motion-safe:data-checked:scale-100 motion-safe:transition-[opacity,scale] motion-safe:duration-200 motion-safe:ease-[cubic-bezier(.23,1.4,.32,1)]"></span>
                        {animated_check("menu-radio-check", move || menu.check_animation.get(), on)}
                    }.into_any()
                } else {
                    (move || on().then(|| view! { <Icon d=CHECK /> })).into_any()
                }}
            </span>
            {children()}
        </div>
    }
}

/// A line between groups.
#[component]
pub fn DropdownMenuSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    view! { <div role="separator" data-slot=menu.slot("separator") data-overlay-row="" class=merge("-mx-1 my-1 h-px bg-border", &class)></div> }
}

/// A key hint at the end of a row. It only prints the hint: bind the keys
/// yourself.
#[component]
pub fn DropdownMenuShortcut(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    view! {
        <span
            data-slot=menu.slot("shortcut")
            class=merge("ms-auto text-xs tracking-widest text-muted-foreground group-focus/menu-item:text-foreground", &class)
        >
            {children()}
        </span>
    }
}

/// A row that opens a second panel beside it.
#[component]
pub fn DropdownMenuSub(children: Children) -> impl IntoView {
    let sub = SubCtx {
        open: RwSignal::new(false),
        id: StoredValue::new(next_id("menu-sub")),
        trigger: NodeRef::new(),
        panel: NodeRef::new(),
        entry: StoredValue::new(Entry::Panel),
        timer: StoredValue::new(None),
    };
    scoped(move || provide_context(sub), children)
}

/// The row that opens a submenu: on hover, on a press, or with Enter, Space
/// or ArrowRight (ArrowLeft in right-to-left text).
#[component]
pub fn DropdownMenuSubTrigger(
    #[prop(optional)] inset: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let sub = expect_context::<SubCtx>();
    let id = sub.id.get_value();
    let cancel = move || {
        if let Some(timer) = sub.timer.get_value() {
            timer.clear();
        }
    };
    on_cleanup(move || {
        if let Some(Some(timer)) = sub.timer.try_get_value() {
            timer.clear();
        }
    });
    let enter = move |ev: web_sys::PointerEvent| {
        if ev.pointer_type() == "touch" {
            return;
        }
        let Some(el) = sub.trigger.get_untracked() else { return };
        if document().active_element().as_ref() != Some(&el) {
            let _ = el.focus();
        }
        let panel = sub.panel.get_untracked();
        close_subs_beside(&el, panel.as_ref().map(|panel| panel.as_ref()));
        if !sub.open.get_untracked() && sub.timer.get_value().is_none() {
            let timer = set_timeout_with_handle(
                move || {
                    sub.timer.set_value(None);
                    let parent_open = sub.trigger.get_untracked().is_some_and(|trigger| {
                        trigger.closest("[role=menu]").ok().flatten()
                            .is_some_and(|panel| panel.matches(":popover-open").unwrap_or(false))
                    });
                    if parent_open {
                        sub.open.set(true);
                    }
                },
                Duration::from_millis(100),
            )
            .ok();
            sub.timer.set_value(timer);
        }
    };
    let leave = move |_| {
        cancel();
        sub.timer.set_value(None);
    };
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(el) = sub.trigger.get_untracked() else { return };
        let opener = if is_rtl(&el) { "ArrowLeft" } else { "ArrowRight" };
        let key = ev.key();
        if key == "Enter" || key == " " || key == opener {
            ev.prevent_default();
            ev.stop_propagation();
            sub.show(Entry::First);
        }
    };
    view! {
        <div
            node_ref=sub.trigger
            id=format!("{id}-trigger")
            role="menuitem"
            tabindex="-1"
            aria-haspopup="menu"
            aria-controls=id.clone()
            aria-expanded=move || sub.open.get().to_string()
            data-popup-open=move || sub.open.get().then_some("")
            data-slot=menu.slot("sub-trigger")
            data-overlay-row=""
            data-inset=inset.then_some("")
            style=format!("anchor-name: --{id}")
            class=merge(&format!("{ROW} data-popup-open:bg-muted data-popup-open:text-foreground"), &class)
            on:pointermove=enter
            on:pointerleave=leave
            on:click=move |_| sub.show(Entry::Panel)
            on:keydown=keydown
        >
            {children()}
            <span class="ms-auto flex rtl:rotate-180">
                <Icon d=CHEVRON_RIGHT />
            </span>
        </div>
    }
}

/// The submenu's panel, beside its row on the end side and flipped when
/// there is no room. ArrowLeft (ArrowRight in right-to-left text) or Escape
/// closes it and puts focus back on its row.
#[component]
pub fn DropdownMenuSubContent(
    #[prop(default = Side::InlineEnd)] side: Side,
    #[prop(default = Align::Start)] align: Align,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let menu = expect_context::<MenuCtx>();
    let sub = expect_context::<SubCtx>();
    let id = sub.id.get_value();
    panel(
        PanelSpec {
            open: sub.open,
            entry: sub.entry,
            node: sub.panel,
            id: Some(id.clone()),
            anchor: id,
            slot: menu.slot("sub-content"),
            side,
            align,
            // Its first row lines up with the row that opened it.
            offset: |side| match side {
                Side::Left | Side::Right => "mt-[-3px]",
                _ => "",
            },
            base: "w-auto min-w-24 shadow-lg",
            class,
            sub: Some(sub),
        },
        children,
    )
}
