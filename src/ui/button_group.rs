use leptos::either::Either;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

// Join the visible controls, skipping popover panels and nested groups.
const BASE: &str = "inline-flex min-w-0 items-stretch [&>*:focus-visible]:z-10 \
    [&>input]:flex-1 has-[>[role=group]]:gap-2";

impl Orientation {
    fn name(self) -> &'static str {
        match self {
            Orientation::Horizontal => "horizontal",
            Orientation::Vertical => "vertical",
        }
    }

    fn class(self) -> &'static str {
        match self {
            // Logical sides (start/end), so the joins follow right-to-left text.
            Orientation::Horizontal => {
                "[&>:nth-child(n+2_of_:not([popover],[hidden],[data-slot=button-group]))]:rounded-s-none \
                 [&>:nth-child(n+2_of_:not([popover],[hidden],[data-slot=button-group]))]:border-s-0 \
                 [&>:not([popover],[hidden],[data-slot=button-group]):has(~_*:not([popover],[hidden],[data-slot=button-group]))]:rounded-e-none"
            }
            Orientation::Vertical => {
                "flex-col \
                 [&>:nth-child(n+2_of_:not([popover],[hidden],[data-slot=button-group]))]:rounded-t-none \
                 [&>:nth-child(n+2_of_:not([popover],[hidden],[data-slot=button-group]))]:border-t-0 \
                 [&>:not([popover],[hidden],[data-slot=button-group]):has(~_*:not([popover],[hidden],[data-slot=button-group]))]:rounded-b-none \
                 [&>[data-slot=button-group-separator]:not([data-orientation])]:h-px \
                 [&>[data-slot=button-group-separator]:not([data-orientation])]:w-auto"
            }
        }
    }
}

/// Joins its children into one bar: buttons, inputs, selects, or triggers
/// for menus and popovers. Each child keeps its own action and tab stop.
/// Name the group with `attr:aria-label` when the controls only make sense
/// together. Groups nested inside a group sit a small gap apart.
#[component]
pub fn ButtonGroup(
    #[prop(optional)] orientation: Orientation,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            role="group"
            data-slot="button-group"
            data-orientation=orientation.name()
            class=format!("{BASE} {} {class}", orientation.class())
        >
            {children()}
        </div>
    }
}

/// A hairline between two filled buttons. By default it crosses the group.
#[component]
pub fn ButtonGroupSeparator(
    /// Explicit direction of the line. Omit to follow the immediate group.
    #[prop(optional)]
    orientation: Option<Orientation>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    view! {
        <div
            aria-hidden="true"
            data-slot="button-group-separator"
            data-orientation=orientation.map(Orientation::name)
            class=format!("w-px shrink-0 self-stretch bg-foreground/25 data-[orientation=horizontal]:h-px data-[orientation=horizontal]:w-auto {class}")
        ></div>
    }
}

/// Fixed text that joins the bar like a button, or a native field label.
#[component]
pub fn ButtonGroupText(
    /// Renders a label associated with the field with this id.
    #[prop(optional, into)]
    for_id: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let class = format!("flex items-center gap-2 rounded-control border border-border bg-muted px-2.5 text-sm font-medium dark:border-input {class}");
    match for_id {
        Some(id) => Either::Left(view! {
            <label for=id data-slot="button-group-text" class=class>{children()}</label>
        }),
        None => Either::Right(view! {
            <div data-slot="button-group-text" class=class>{children()}</div>
        }),
    }
}
