use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Default, PartialEq)]
pub enum SegmentVariant {
    /// A filled pill behind the picked item.
    #[default]
    Default,
    /// A border along the group and a 2 pixel bar on it.
    Underline,
}

#[derive(Clone, Copy)]
struct GroupCtx {
    name: StoredValue<String>,
    current: Signal<String>,
    disabled: Signal<bool>,
    vertical: bool,
}

/// A short row of options with one picked, and a highlight that slides to
/// it: a segmented control. Native radio buttons sharing one `name` do the
/// work, so the group is one tab stop, the arrow keys move the choice
/// (skipping disabled items), and a form sends the picked value.
#[component]
pub fn SegmentGroup(
    /// The form field name. A unique one is made when left out.
    #[prop(optional, into)]
    name: Option<String>,
    #[prop(optional, into)] default_value: Option<String>,
    /// The picked value, when you keep it. Empty picks nothing.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    #[prop(optional, into)] on_value_change: Option<Callback<String>>,
    #[prop(optional)] variant: SegmentVariant,
    #[prop(optional)] vertical: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Names the group for screen readers.
    #[prop(optional, into)]
    label: Option<String>,
    /// The id of a visible heading that names the group.
    #[prop(optional, into)]
    labelled_by: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let name = name.unwrap_or_else(|| format!("segment-group-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let own = RwSignal::new(default_value.unwrap_or_default());
    let current = value.unwrap_or_else(|| own.into());
    let disabled = Signal::derive(move || disabled.get().unwrap_or(false));
    provide_context(GroupCtx { name: StoredValue::new(name), current, disabled, vertical });

    // The indicator copies the picked item's box. Measured after each change
    // of choice and on window resizes.
    let root = NodeRef::<leptos::html::Div>::new();
    let place = RwSignal::new((0, 0, 0, 0));
    let measure = move || {
        let Some(root) = root.get_untracked() else { return };
        let picked = root
            .query_selector("[data-slot=segment-group-item][data-checked]")
            .ok()
            .flatten()
            .and_then(|item| item.dyn_into::<web_sys::HtmlElement>().ok());
        place.set(match picked {
            Some(item) => (item.offset_top(), item.offset_left(), item.offset_width(), item.offset_height()),
            None => (0, 0, 0, 0),
        });
    };
    Effect::new(move |_| {
        current.track();
        root.track();
        // After the items have taken their new `data-checked`.
        set_timeout(measure, std::time::Duration::ZERO);
    });
    let resize = window_event_listener(leptos::ev::resize, move |_| measure());
    on_cleanup(move || resize.remove());

    let change = move |ev: leptos::ev::Event| {
        let picked = event_target_value(&ev);
        if value.is_none() {
            own.set(picked.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(picked);
        }
    };
    let orientation = if vertical { "vertical" } else { "horizontal" };
    let variant_name = if variant == SegmentVariant::Underline { "underline" } else { "default" };
    view! {
        <div
            node_ref=root
            role="radiogroup"
            aria-label=label
            aria-labelledby=labelled_by
            aria-disabled=move || disabled.get().then_some("true")
            data-slot="segment-group"
            data-orientation=orientation
            data-variant=variant_name
            class=format!(
                "group/segment-group relative isolate flex gap-2 data-[orientation=vertical]:flex-col data-[variant=underline]:gap-1 data-[variant=underline]:border-input data-[orientation=horizontal]:data-[variant=underline]:border-b data-[orientation=vertical]:data-[variant=underline]:border-l {class}",
            )
            on:change=change
        >
            <span
                aria-hidden="true"
                data-slot="segment-group-indicator"
                data-orientation=orientation
                data-disabled=move || disabled.get().then_some("")
                class="absolute top-(--top) left-(--left) z-0 h-(--height) w-(--width) rounded-[inherit] bg-input transition-[width,height,left,top] duration-150 ease-out motion-reduce:transition-none data-disabled:opacity-64 group-data-[variant=underline]/segment-group:bg-primary data-[orientation=horizontal]:group-data-[variant=underline]/segment-group:top-[calc(var(--top)+var(--height)-1px)] data-[orientation=horizontal]:group-data-[variant=underline]/segment-group:h-0.5 data-[orientation=vertical]:group-data-[variant=underline]/segment-group:w-0.5 data-[orientation=vertical]:group-data-[variant=underline]/segment-group:-translate-x-px"
                style=move || {
                    let (top, left, width, height) = place.get();
                    format!("--top: {top}px; --left: {left}px; --width: {width}px; --height: {height}px")
                }
            />
            {children()}
        </div>
    }
}

/// One option of a `SegmentGroup`. Style the picked one with
/// `data-checked:` classes and the others with `not-data-checked:`.
#[component]
pub fn SegmentGroupItem(
    #[prop(into)] value: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Its accessible name, for an icon-only item.
    #[prop(optional, into)]
    label: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let group = expect_context::<GroupCtx>();
    let input = NodeRef::<leptos::html::Input>::new();
    let mine = StoredValue::new(value.clone());
    let checked = Memo::new(move |_| mine.with_value(|mine| group.current.get() == *mine));
    // A kept value may change without a click; the radio follows it.
    Effect::new(move |_| {
        let on = checked.get();
        if let Some(input) = input.get() {
            input.set_checked(on);
        }
    });
    let off = Signal::derive(move || disabled.get().unwrap_or(false) || group.disabled.get());
    view! {
        <label
            data-slot="segment-group-item"
            data-checked=move || checked.get().then_some("")
            data-disabled=move || off.get().then_some("")
            data-orientation=if group.vertical { "vertical" } else { "horizontal" }
            class=format!(
                "relative cursor-pointer rounded-[inherit] border border-transparent outline-none has-[:focus-visible]:border-primary has-[:focus-visible]:ring-[3px] has-[:focus-visible]:ring-ring/30 data-[orientation=vertical]:w-full data-[orientation=vertical]:justify-start data-disabled:pointer-events-none data-disabled:opacity-64 {class}",
            )
        >
            <input
                node_ref=input
                type="radio"
                class="sr-only"
                name=group.name.get_value()
                value=value
                checked=checked.get_untracked()
                disabled=off
                aria-label=label
            />
            {children()}
        </label>
    }
}

/// An item's text, drawn above the indicator.
#[component]
pub fn SegmentGroupItemText(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span data-slot="segment-group-item-text" class=format!("relative z-1 {class}")>
            {children()}
        </span>
    }
}
