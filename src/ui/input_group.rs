use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Where an addon sits. Logical sides, so they follow right-to-left text.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum AddonAlign {
    /// Before the text.
    #[default]
    InlineStart,
    /// After the text.
    InlineEnd,
    /// A full-width header above the control.
    BlockStart,
    /// A full-width footer below the control.
    BlockEnd,
}

impl AddonAlign {
    fn name(self) -> &'static str {
        match self {
            AddonAlign::InlineStart => "inline-start",
            AddonAlign::InlineEnd => "inline-end",
            AddonAlign::BlockStart => "block-start",
            AddonAlign::BlockEnd => "block-end",
        }
    }

    // `order` places the addon wherever it is written in the markup.
    fn class(self) -> &'static str {
        match self {
            AddonAlign::InlineStart => "order-1 ps-2 has-[>button]:ps-1",
            AddonAlign::InlineEnd => "order-3 pe-2 has-[>button]:pe-1",
            AddonAlign::BlockStart => "order-0 basis-full justify-start px-2.5 pt-2 pb-1.5 has-[>button]:pe-1",
            AddonAlign::BlockEnd => "order-4 basis-full justify-start px-2.5 pt-1.5 pb-2 has-[>button]:pe-1",
        }
    }
}

/// Provided inside an `InputGroup`, so a field from another component (such
/// as `ColorPickerInput`) can style itself as the group's input.
#[derive(Clone, Copy)]
pub struct InGroup;

/// The classes of the input inside an `InputGroup`.
pub const GROUP_INPUT: &str = "order-2 h-7.5 min-w-0 flex-1 bg-transparent px-2.5 text-sm outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed [[data-align=inline-start]~&]:ps-1.5 [[data-align=inline-end]~&]:pe-1.5";

/// One field-shaped box that holds an input or a textarea and its addons
/// (icons, fixed text, small buttons) inside the same border. Clicking the
/// box anywhere but on a button focuses the field.
#[component]
pub fn InputGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    provide_context(InGroup);
    let focus_field = |ev: leptos::ev::MouseEvent| {
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
            return;
        };
        if target.closest("button, a, input, textarea, select").ok().flatten().is_some() {
            return;
        }
        let field = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|group| group.query_selector("input, textarea").ok().flatten())
            .and_then(|field| field.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(field) = field {
            let _ = field.focus();
        }
    };
    view! {
        <div
            role="group"
            data-slot="input-group"
            class=merge(
                "relative flex h-8 w-full min-w-0 items-center has-[>:is(textarea,[data-align=block-start],[data-align=block-end])]:h-auto has-[>:is(textarea,[data-align=block-start],[data-align=block-end])]:flex-wrap rounded-control border border-border transition-[color,box-shadow] has-[[data-slot=input-group-control]:focus-visible]:border-ring has-[[data-slot=input-group-control]:focus-visible]:ring-3 has-[[data-slot=input-group-control]:focus-visible]:ring-ring/50 has-[[aria-invalid=true]]:border-destructive has-[[aria-invalid=true]]:ring-destructive/20 has-[:disabled]:opacity-50 dark:border-input dark:bg-input/30 dark:has-[[aria-invalid=true]]:border-destructive/50",
                &class,
            )
            on:click=focus_field
        >
            {children()}
        </div>
    }
}

/// The input inside an `InputGroup`. It has no border of its own. Set
/// everything else with `attr:` and listen with `on:input`.
#[component]
pub fn InputGroupInput(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <input data-slot="input-group-control" class=format!("{GROUP_INPUT} {class}") />
    }
}

/// A textarea inside an `InputGroup`, growing with its text where the
/// browser supports CSS field sizing.
#[component]
pub fn InputGroupTextarea(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <textarea
            data-slot="input-group-control"
            class=format!(
                "field-sizing-content order-2 min-h-16 w-full flex-1 basis-full resize-none bg-transparent px-2.5 py-2 text-sm outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed {class}",
            )
        ></textarea>
    }
}

/// An icon, fixed text or small buttons inside an `InputGroup`, placed by
/// `align` wherever it is written.
#[component]
pub fn InputGroupAddon(
    #[prop(optional)] align: AddonAlign,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            data-slot="input-group-addon"
            data-align=align.name()
            class=format!(
                "flex shrink-0 cursor-text select-none items-center gap-2 text-sm text-muted-foreground [&>svg:not([class*='size-'])]:size-4 {} {class}",
                align.class(),
            )
        >
            {children()}
        </div>
    }
}

/// Fixed text in an addon, such as `https://` or `USD`, in the muted color.
#[component]
pub fn InputGroupText(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <span class=format!(
            "flex items-center gap-2 text-sm text-muted-foreground [&_svg:not([class*='size-'])]:size-4 {class}",
        )>{children()}</span>
    }
}

/// A small ghost button for an addon. Never submits a form by accident.
#[component]
pub fn InputGroupButton(
    #[prop(default = Variant::Ghost)] variant: Variant,
    #[prop(default = Size::Xs)] size: Size,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Button variant=variant size=size class=class>
            {children()}
        </Button>
    }
}
