//! An ordered flow: numbered markers, the current step's content, and Back
//! and Next to move along.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::dialog::scoped;
use super::dropdown_menu::next_id;
use super::icon::Icon;
use super::popover::is_rtl;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const CHECK: &str = "M5 12.5l4.5 4.5L19 7.5";

pub use super::tabs::Orientation;

#[derive(Clone, Copy)]
struct StepsCtx {
    step: RwSignal<usize>,
    count: usize,
    vertical: bool,
    id: StoredValue<String>,
}

#[derive(Clone, Copy)]
struct ItemCtx(usize);

impl StepsCtx {
    fn state(self, index: usize) -> (bool, bool, bool) {
        let step = self.step.get();
        (index < step, index == step, index > step)
    }
}

/// Holds the current step, from 0 to `count`; `count` means every step is
/// done.
#[component]
pub fn Steps(
    count: usize,
    /// The current step, when you keep it.
    #[prop(optional, into)]
    step: Option<RwSignal<usize>>,
    #[prop(optional)] orientation: Orientation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let ctx = StepsCtx {
        step: step.unwrap_or_else(|| RwSignal::new(0)),
        count,
        vertical: orientation == Orientation::Vertical,
        id: StoredValue::new(next_id("steps")),
    };
    view! {
        <div
            data-slot="steps"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            class=merge(
                "flex flex-col gap-4 data-[orientation=vertical]:min-h-32 data-[orientation=vertical]:flex-row data-[orientation=vertical]:gap-8",
                &class,
            )
        >
            {scoped(move || provide_context(ctx), children)}
        </div>
    }
}

/// The row of markers: one tab stop, walked with the arrow keys. The arrows
/// only move focus; Enter or Space opens a step.
#[component]
pub fn StepsList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    let node = NodeRef::<html::Div>::new();
    let keydown = move |ev: web_sys::KeyboardEvent| {
        let Some(list) = node.get_untracked() else { return };
        let Ok(found) = list.query_selector_all("[data-slot='steps-trigger']:not(:disabled)") else { return };
        let triggers: Vec<web_sys::HtmlElement> = (0..found.length()).filter_map(|i| found.item(i)?.dyn_into().ok()).collect();
        let Some(at) = triggers.iter().position(|t| document().active_element().as_ref() == Some(t)) else { return };
        let (next, prev) = match (ctx.vertical, is_rtl(&list)) {
            (true, _) => ("ArrowDown", "ArrowUp"),
            (false, false) => ("ArrowRight", "ArrowLeft"),
            (false, true) => ("ArrowLeft", "ArrowRight"),
        };
        let last = triggers.len() - 1;
        let to = match ev.key().as_str() {
            k if k == next => if at == last { 0 } else { at + 1 },
            k if k == prev => if at == 0 { last } else { at - 1 },
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        ev.prevent_default();
        let _ = triggers[to].focus();
    };
    view! {
        <div
            node_ref=node
            role="tablist"
            aria-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            data-slot="steps-list"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            class=merge(
                "flex [--steps-gutter:--spacing(2)] [--steps-icon-size:--spacing(4)] [--steps-size:--spacing(8)] data-[orientation=horizontal]:items-center data-[orientation=horizontal]:justify-between data-[orientation=vertical]:flex-col data-[orientation=vertical]:items-start",
                &class,
            )
            on:keydown=keydown
        >
            {children()}
        </div>
    }
}

/// One step's marker and the line after it.
#[component]
pub fn StepsItem(index: usize, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    view! {
        <div
            data-slot="steps-item"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            aria-current=move || (ctx.step.get() == index).then_some("step")
            class=merge(
                "group/step relative flex flex-1 data-[orientation=horizontal]:items-center data-[orientation=vertical]:items-start last:flex-initial last:**:data-[slot=steps-separator]:hidden",
                &class,
            )
        >
            {scoped(move || provide_context(ItemCtx(index)), children)}
        </div>
    }
}

/// The button that opens its step. Give it a StepsTitle or an
/// `attr:aria-label`: the number is hidden from screen readers.
#[component]
pub fn StepsTrigger(#[prop(optional)] disabled: bool, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    let ItemCtx(index) = expect_context::<ItemCtx>();
    let id = ctx.id.get_value();
    let current = move || ctx.step.get() == index;
    let stop = move || current() || (index + 1 == ctx.count && ctx.step.get() == ctx.count);
    view! {
        <button
            type="button"
            role="tab"
            id=format!("{id}-trigger-{index}")
            aria-controls=format!("{id}-content-{index}")
            aria-selected=move || current().to_string()
            tabindex=move || if stop() { "0" } else { "-1" }
            disabled=disabled
            data-slot="steps-trigger"
            data-current=move || current().then_some("")
            data-complete=move || ctx.state(index).0.then_some("")
            class=merge(
                "group/trigger inline-flex cursor-pointer items-center gap-3 rounded-full text-start outline-none disabled:pointer-events-none disabled:opacity-64",
                &class,
            )
            on:click=move |_| ctx.step.set(index)
        >
            {children()}
        </button>
    }
}

/// The round marker: the step's number, or a check once it is done.
#[component]
pub fn StepsIndicator(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    let ItemCtx(index) = expect_context::<ItemCtx>();
    let done = move || ctx.state(index).0;
    view! {
        <div
            aria-hidden="true"
            data-slot="steps-indicator"
            data-complete=move || done().then_some("")
            data-current=move || ctx.state(index).1.then_some("")
            class=merge(
                "flex size-(--steps-size) shrink-0 items-center justify-center rounded-full border border-border bg-muted text-sm font-medium tabular-nums text-muted-foreground group-focus-visible/trigger:ring-[3px] group-focus-visible/trigger:ring-ring/30 data-complete:border-primary data-complete:bg-primary data-complete:text-primary-foreground data-current:border-primary data-current:bg-primary data-current:text-primary-foreground [&_svg]:size-(--steps-icon-size) [&_svg]:shrink-0",
                &class,
            )
        >
            <span class="flex" hidden=done>{children()}</span>
            <span class="flex" hidden=move || !done()><Icon d=CHECK /></span>
        </div>
    }
}

/// The line to the next step, filled once this one is done.
#[component]
pub fn StepsSeparator(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    let ItemCtx(index) = expect_context::<ItemCtx>();
    view! {
        <div
            data-slot="steps-separator"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            data-complete=move || ctx.state(index).0.then_some("")
            class=merge(
                "flex-1 rounded-full bg-border data-complete:bg-primary data-[orientation=horizontal]:mx-(--steps-gutter) data-[orientation=horizontal]:h-0.5 data-[orientation=horizontal]:w-full data-[orientation=vertical]:absolute data-[orientation=vertical]:top-[calc(var(--steps-size)+var(--steps-gutter))] data-[orientation=vertical]:left-[calc(var(--steps-size)/2-1px)] data-[orientation=vertical]:h-full data-[orientation=vertical]:max-h-[calc(100%-(var(--steps-size)+var(--steps-gutter)*2))] data-[orientation=vertical]:w-0.5",
                &class,
            )
        ></div>
    }
}

/// The step's name, beside its marker.
#[component]
pub fn StepsTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <span data-slot="steps-title" class=merge("text-sm font-medium leading-none", &class)>{children()}</span> }
}

/// A word or two under the title.
#[component]
pub fn StepsDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <span data-slot="steps-description" class=merge("text-xs text-muted-foreground", &class)>{children()}</span> }
}

/// One step's content, shown while it is the current step.
#[component]
pub fn StepsContent(index: usize, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    let id = ctx.id.get_value();
    view! {
        <div
            role="tabpanel"
            id=format!("{id}-content-{index}")
            aria-labelledby=format!("{id}-trigger-{index}")
            tabindex="-1"
            hidden=move || ctx.step.get() != index
            data-slot="steps-content"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            class=merge("data-[orientation=vertical]:flex-1", &class)
        >
            {children()}
        </div>
    }
}

/// Shown once every step is done.
#[component]
pub fn StepsCompletedContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    view! {
        <div
            tabindex="-1"
            hidden=move || ctx.step.get() != ctx.count
            data-slot="steps-completed-content"
            data-orientation=if ctx.vertical { "vertical" } else { "horizontal" }
            class=merge("data-[orientation=vertical]:flex-1", &class)
        >
            {children()}
        </div>
    }
}

/// Moves to the next step; off once every step is done.
#[component]
pub fn StepsNext(#[prop(optional)] variant: Variant, #[prop(optional)] size: Size, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:data-slot="steps-next"
            attr:disabled=move || ctx.step.get() >= ctx.count
            on:click=move |_| ctx.step.update(|s| *s = (*s + 1).min(ctx.count))
        >
            {children()}
        </Button>
    }
}

/// Moves back a step; off on the first.
#[component]
pub fn StepsPrevious(#[prop(optional)] variant: Variant, #[prop(optional)] size: Size, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<StepsCtx>();
    view! {
        <Button
            variant=variant
            size=size
            class=class
            attr:data-slot="steps-previous"
            attr:disabled=move || ctx.step.get() == 0
            on:click=move |_| ctx.step.update(|s| *s = s.saturating_sub(1))
        >
            {children()}
        </Button>
    }
}
