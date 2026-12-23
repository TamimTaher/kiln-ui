//! Stacked headings that each open the section under them, one at a time or
//! several at once.

use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use super::icon::Icon;
use leptos::either::Either;
use leptos::prelude::*;

const CHEVRON_DOWN: &str = "M6 9l6 6 6-6";

#[derive(Clone, Copy)]
struct AccordionCtx {
    open: RwSignal<Vec<String>>,
    multiple: Signal<bool>,
    collapsible: MaybeProp<bool>,
    animated: bool,
    animate_initial: bool,
    disabled: bool,
}

impl AccordionCtx {
    fn allows_close(self) -> bool {
        self.multiple.get() || self.collapsible.get().unwrap_or(true)
    }
}

#[derive(Clone, Copy)]
struct ItemCtx {
    value: StoredValue<String>,
    id: StoredValue<String>,
    disabled: bool,
}

impl ItemCtx {
    fn open(self, accordion: AccordionCtx) -> bool {
        accordion.open.with(|open| self.value.with_value(|v| open.contains(v)))
    }
}

/// The list of sections. Holds which are open: one at a time, or several
/// with `multiple`.
#[component]
pub fn Accordion(
    /// The open sections' values, when you keep that.
    #[prop(optional, into)]
    value: Option<RwSignal<Vec<String>>>,
    /// The sections open at first, when you don't keep `value`.
    #[prop(optional, into)]
    default_value: Vec<String>,
    /// Lets several sections stay open at once.
    #[prop(into, default = Signal::stored(false))]
    multiple: Signal<bool>,
    /// In single mode, `false` keeps the active section open until another is chosen.
    /// Set `default_value` or `value` to start with a section open. Defaults to `true`.
    #[prop(optional, into)]
    collapsible: MaybeProp<bool>,
    /// Animates panel height and the chevron when reduced motion is off.
    #[prop(optional)]
    animated: bool,
    /// Play the unfolding animation for panels that start expanded.
    #[prop(optional)]
    animate_initial: bool,
    /// Turns every section off.
    #[prop(optional)]
    disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let accordion = AccordionCtx {
        open: value.unwrap_or_else(|| RwSignal::new(default_value)),
        multiple,
        collapsible,
        animated,
        animate_initial,
        disabled,
    };
    Effect::new(move |previous: Option<bool>| {
        let multiple = accordion.multiple.get();
        if previous == Some(true) && !multiple && accordion.open.with_untracked(|open| open.len() > 1) {
            accordion.open.update(|open| open.truncate(1));
        }
        multiple
    });
    view! {
        <div data-slot="accordion" data-orientation="vertical" class=merge("group/accordion flex w-full flex-col", &class)>
            {scoped(move || provide_context(accordion), children)}
        </div>
    }
}

/// One heading and its section. `value` names it in the Accordion's list.
#[component]
pub fn AccordionItem(
    #[prop(into)] value: String,
    #[prop(optional)] disabled: bool,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let accordion = expect_context::<AccordionCtx>();
    let item = ItemCtx {
        value: StoredValue::new(value),
        id: StoredValue::new(next_id("accordion")),
        disabled: disabled || accordion.disabled,
    };
    view! {
        <div
            data-slot="accordion-item"
            data-state=move || if item.open(accordion) { "open" } else { "closed" }
            data-disabled=item.disabled.then_some("")
            class=merge("border-border not-last:border-b [overflow-anchor:none]", &class)
        >
            {scoped(move || provide_context(item), children)}
        </div>
    }
}

/// The heading: a button inside an `<h3>` that opens or closes the section.
#[component]
pub fn AccordionTrigger(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let accordion = expect_context::<AccordionCtx>();
    let item = expect_context::<ItemCtx>();
    let id = item.id.get_value();
    let open = move || item.open(accordion);
    let locked = move || open() && !accordion.allows_close();
    let toggle = move |_| {
        if locked() {
            return;
        }
        let value = item.value.get_value();
        accordion.open.update(|open| {
            if open.contains(&value) {
                open.retain(|v| v != &value);
            } else if accordion.multiple.get_untracked() {
                open.push(value);
            } else {
                *open = vec![value];
            }
        });
    };
    view! {
        <h3 class="flex">
            <button
                type="button"
                id=format!("{id}-trigger")
                data-slot="accordion-trigger"
                aria-expanded=move || open().to_string()
                aria-disabled=move || locked().then_some("true")
                aria-controls=format!("{id}-content")
                disabled=item.disabled
                class=merge(
                    "group/accordion-trigger relative flex w-full flex-1 items-start justify-between rounded-lg border border-transparent py-2.5 text-start text-sm font-medium outline-none hover:underline aria-disabled:no-underline focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:ms-auto [&_svg]:size-4 [&_svg]:shrink-0 [&_svg]:text-muted-foreground",
                    &class,
                )
                on:click=toggle
            >
                {children()}
                <Icon d=CHEVRON_DOWN attr:data-slot="accordion-chevron" attr:class=if accordion.animated {
                    "group-aria-expanded/accordion-trigger:rotate-180 motion-safe:transition-transform motion-safe:duration-350 motion-safe:ease-out"
                } else {
                    "group-aria-expanded/accordion-trigger:rotate-180"
                } />
            </button>
        </h3>
    }
}

/// The section under a heading, hidden from interaction while it is closed.
#[component]
pub fn AccordionContent(
    #[prop(optional, into)] class: String,
    /// Duration of the unfolding motion in milliseconds.
    #[prop(optional)] enter_ms: Option<u32>,
    /// Duration of the folding motion in milliseconds. Defaults to `enter_ms`.
    #[prop(optional)] exit_ms: Option<u32>,
    children: Children,
) -> impl IntoView {
    let accordion = expect_context::<AccordionCtx>();
    let item = expect_context::<ItemCtx>();
    let id = item.id.get_value();
    let open = move || item.open(accordion);
    let content = view! {
        <div class=merge(
            "pt-0 pb-2.5 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4",
            &class,
        )>{children()}</div>
    };
    view! {
        <div
            role="region"
            id=format!("{id}-content")
            aria-labelledby=format!("{id}-trigger")
            data-slot="accordion-content"
            data-open=move || open().then_some("")
            data-accordion-motion=accordion.animated.then_some("")
            data-animate-initial=(accordion.animated && accordion.animate_initial).then_some("")
            style:--accordion-enter=enter_ms.map(|ms| format!("{ms}ms"))
            style:--accordion-exit=exit_ms.map(|ms| format!("{ms}ms"))
            hidden=move || !accordion.animated && !open()
            inert=move || accordion.animated && !open()
            class=if accordion.animated {
                "grid overflow-hidden text-sm"
            } else {
                "overflow-hidden text-sm"
            }
        >
            {if accordion.animated {
                Either::Left(view! { <div class="min-h-0 overflow-hidden">{content}</div> })
            } else {
                Either::Right(content)
            }}
        </div>
    }
}
