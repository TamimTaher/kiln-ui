use super::toggle::{toggle_base, ToggleSize, ToggleVariant};
use super::motion_highlight::{observe_motion_surface, SELECTION_SURFACE};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

#[derive(Clone, Copy)]
struct GroupCtx {
    pressed: Signal<Vec<String>>,
    press: Callback<String>,
    variant: ToggleVariant,
    size: ToggleSize,
    joined: bool,
    animated: bool,
    multiple: bool,
    vertical: bool,
    disabled: Signal<bool>,
    /// The item Tab lands on: the one that last had focus.
    active: RwSignal<Option<String>>,
    count: StoredValue<usize>,
}

/// The corners and borders of an item in a joined group (`spacing` 0), so
/// the items share borders and only the ends are rounded.
fn joined_class(variant: ToggleVariant, size: ToggleSize, vertical: bool) -> &'static str {
    let outline = variant == ToggleVariant::Outline;
    match (vertical, size == ToggleSize::Sm, outline) {
        (false, true, false) => "rounded-none px-2 first:rounded-s-[8px] last:rounded-e-[8px]",
        (false, false, false) => "rounded-none px-2 first:rounded-s-[10px] last:rounded-e-[10px]",
        (false, true, true) => "rounded-none border-s-0 px-2 first:rounded-s-[8px] first:border-s last:rounded-e-[8px]",
        (false, false, true) => "rounded-none border-s-0 px-2 first:rounded-s-[10px] first:border-s last:rounded-e-[10px]",
        (true, true, false) => "rounded-none px-2 first:rounded-t-[8px] last:rounded-b-[8px]",
        (true, false, false) => "rounded-none px-2 first:rounded-t-[10px] last:rounded-b-[10px]",
        (true, true, true) => "rounded-none border-t-0 px-2 first:rounded-t-[8px] first:border-t last:rounded-b-[8px]",
        (true, false, true) => "rounded-none border-t-0 px-2 first:rounded-t-[10px] first:border-t last:rounded-b-[10px]",
    }
}

/// A row of toggle buttons that act as one control: one pressed at a time,
/// or several with `multiple`. The group is one tab stop, and the arrow
/// keys move between its items.
#[component]
pub fn ToggleGroup(
    /// The values pressed at the start.
    #[prop(optional)]
    default_value: &'static [&'static str],
    /// The pressed values, when you keep them. The group then only reports
    /// presses through `on_value_change`.
    #[prop(optional, into)]
    value: Option<Signal<Vec<String>>>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<String>>>,
    /// Several items can be pressed at once.
    #[prop(optional)]
    multiple: bool,
    #[prop(optional)] variant: ToggleVariant,
    #[prop(optional)] size: ToggleSize,
    /// Animates pressed items and moves the single selection surface.
    #[prop(optional)] animated: bool,
    /// The gap between items in spacing steps. At 0 they join into one bar.
    #[prop(default = 2)]
    spacing: u8,
    /// Stacks the items; Up and Down move between them.
    #[prop(optional)]
    vertical: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Names the group for screen readers.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let own = RwSignal::new(default_value.iter().map(|v| v.to_string()).collect::<Vec<_>>());
    let pressed = value.unwrap_or_else(|| own.into());
    let press = Callback::new(move |item: String| {
        let mut next = pressed.get_untracked();
        match next.iter().position(|v| *v == item) {
            Some(at) => {
                next.remove(at);
            }
            None if multiple => next.push(item),
            None => next = vec![item],
        }
        if value.is_none() {
            own.set(next.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    provide_context(GroupCtx {
        pressed,
        press,
        variant,
        size,
        joined: spacing == 0,
        animated,
        multiple,
        vertical,
        disabled: Signal::derive(move || disabled.get().unwrap_or(false)),
        active: RwSignal::new(None),
        count: StoredValue::new(0),
    });
    let node = NodeRef::<leptos::html::Div>::new();
    if animated && !multiple {
        Effect::new(move |_| {
            if let Some(root) = node.get() {
                observe_motion_surface(root.into(), "[data-slot=toggle-group-item][aria-pressed=true]", "aria-pressed");
            }
        });
    }
    let layout = if animated { "relative isolate" } else { "" };
    let key = move |ev: leptos::ev::KeyboardEvent| {
        let Some(group) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else { return };
        let items: Vec<web_sys::HtmlElement> = group
            .query_selector_all("[data-slot=toggle-group-item]:not(:disabled)")
            .map(|list| (0..list.length()).filter_map(|i| list.item(i)?.dyn_into().ok()).collect())
            .unwrap_or_default();
        let Some(here) = items.iter().position(|item| {
            ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()).as_ref() == Some(item)
        }) else {
            return;
        };
        let rtl = group.matches(":dir(rtl)").unwrap_or(false);
        let (next, prev) = match (vertical, rtl) {
            (true, _) => ("ArrowDown", "ArrowUp"),
            (false, false) => ("ArrowRight", "ArrowLeft"),
            (false, true) => ("ArrowLeft", "ArrowRight"),
        };
        let last = items.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if here == last { 0 } else { here + 1 },
            k if k == prev => if here == 0 { last } else { here - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let _ = items[to].focus();
    };
    view! {
        <div
            node_ref=node
            role="group"
            aria-label=label
            data-slot="toggle-group"
            data-orientation=if vertical { "vertical" } else { "horizontal" }
            data-spacing=spacing
            data-join-selection=(animated && multiple && variant == ToggleVariant::Default && spacing <= 4).then_some("")
            class=format!(
                "group/toggle-group flex w-fit flex-row items-center data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-stretch {layout} {class}",
            )
            style=format!("--toggle-group-gap: calc(var(--spacing) * {spacing}); gap: var(--toggle-group-gap)")
            on:keydown=key
        >
            {(animated && !multiple).then(|| view! {
                <span aria-hidden="true" data-slot="selection-surface" class=format!("{SELECTION_SURFACE} bg-muted") />
            })}
            {children()}
        </div>
    }
}

/// One button in a `ToggleGroup`. Its `value` is what the group reports
/// while it is pressed.
#[component]
pub fn ToggleGroupItem(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Its accessible name, for an icon-only item.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let group = expect_context::<GroupCtx>();
    let first = group.count.get_value() == 0;
    group.count.update_value(|count| *count += 1);
    let value = StoredValue::new(value);
    let on = Memo::new(move |_| value.with_value(|value| group.pressed.get().contains(value)));
    let tab_stop = move || match group.active.get() {
        Some(active) => value.with_value(|value| *value == active),
        None => first,
    };
    let motion = match (group.animated, group.multiple) {
        (true, true) => "relative isolate aria-pressed:bg-transparent! motion-safe:active:scale-[.97] motion-reduce:transition-none before:pointer-events-none before:absolute before:inset-0 before:-z-10 before:rounded-[inherit] before:bg-muted before:opacity-0 aria-pressed:before:opacity-100 motion-safe:before:scale-75 motion-safe:aria-pressed:before:scale-100 motion-safe:before:transition-[scale,opacity] motion-safe:before:duration-300",
        (true, false) => "aria-pressed:bg-transparent! motion-safe:active:scale-[.97] motion-reduce:transition-none",
        _ => "",
    };
    let shape = if group.joined {
        let shape = joined_class(group.variant, group.size, group.vertical).replace("first:", "first-of-type:");
        format!("focus:z-10 {shape}")
    } else {
        format!("{} {}", group.size.radius(), group.size.padding())
    };
    view! {
        <button
            type="button"
            data-slot="toggle-group-item"
            data-state=move || if on.get() { "on" } else { "off" }
            aria-pressed=move || on.get().to_string()
            aria-label=label
            tabindex=move || if tab_stop() { "0" } else { "-1" }
            disabled=move || disabled.get().unwrap_or(false) || group.disabled.get()
            class=format!("{} {shape} {motion} {class}", toggle_base(group.variant, group.size))
            on:focus=move |_| group.active.set(Some(value.get_value()))
            on:click=move |_| group.press.run(value.get_value())
        >
            {children()}
        </button>
    }
}
