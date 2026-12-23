//! A bordered box in the flow of the page that holds one message: an icon,
//! a title, a line or two of description and an optional next step.

use super::class::merge;
use leptos::prelude::*;

#[allow(dead_code)] // A library enum: an app is not expected to use every variant.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum AlertVariant {
    #[default]
    Default,
    Destructive,
    Info,
    Success,
    Warning,
}

/// The alert: an assertive live region (`role="alert"`). Pass
/// `role="status"` for news that can wait its turn. Put an `Icon` first to
/// give it an icon column.
#[component]
pub fn Alert(
    #[prop(optional)] variant: AlertVariant,
    #[prop(into, default = "alert".to_string())] role: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let (name, look) = match variant {
        AlertVariant::Default => ("default", "bg-card text-foreground"),
        AlertVariant::Destructive => ("destructive", "bg-card text-destructive *:data-[slot=alert-description]:text-destructive/90"),
        AlertVariant::Info => ("info", "border-info/30 bg-info/5 [&_svg]:text-info"),
        AlertVariant::Success => ("success", "border-success/30 bg-success/5 [&_svg]:text-success"),
        AlertVariant::Warning => ("warning", "border-warning/30 bg-warning/5 [&_svg]:text-warning"),
    };
    view! {
        <div
            role=role
            data-slot="alert"
            data-variant=name
            class=merge(
                &format!(
                    "group/alert relative grid w-full gap-0.5 rounded-lg border border-border px-2.5 py-2 text-start text-sm has-[>svg]:grid-cols-[auto_1fr] has-[>svg]:gap-x-2 has-data-[slot=alert-action]:pe-18 *:[svg]:row-span-2 *:[svg]:size-4 *:[svg]:translate-y-0.5 *:[svg]:text-current {look}",
                ),
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// The alert's title: say what happened, since the icon is hidden from
/// screen readers. A div, not a heading.
#[component]
pub fn AlertTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="alert-title"
            class=merge("font-medium group-has-[>svg]/alert:col-start-2 [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground", &class)
        >
            {children()}
        </div>
    }
}

/// A line or two under the title.
#[component]
pub fn AlertDescription(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="alert-description"
            class=merge(
                "text-balance text-sm text-muted-foreground group-has-[>svg]/alert:col-start-2 md:text-pretty [&_a]:underline [&_a]:underline-offset-3 [&_a]:hover:text-foreground [&_p:not(:last-child)]:mb-4",
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// A next step pinned to the alert's top end corner.
#[component]
pub fn AlertAction(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="alert-action" class=merge("absolute end-2 top-2", &class)>{children()}</div> }
}
