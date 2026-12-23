//! A small colored dot that marks the state of something next to its name:
//! online, failed, running slowly.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum StatusVariant {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Destructive,
}

/// 8, 10 and 12 pixels across. A `size-*` class goes past that.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum StatusSize {
    Sm,
    #[default]
    Md,
    Lg,
}

/// The dot. Screen readers skip it, so put the state in words beside it.
/// An icon inside is sized to four fifths of the dot.
#[component]
pub fn Status(
    #[prop(optional)] variant: StatusVariant,
    #[prop(optional)] size: StatusSize,
    /// Extra classes; a `bg-*` or `size-*` class replaces the variant's.
    #[prop(optional, into)]
    class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let (size_name, size_class) = match size {
        StatusSize::Sm => ("sm", "size-2"),
        StatusSize::Md => ("md", "size-2.5"),
        StatusSize::Lg => ("lg", "size-3"),
    };
    let fill = match variant {
        StatusVariant::Default => "bg-foreground text-background",
        StatusVariant::Success => "bg-success text-white",
        StatusVariant::Info => "bg-info text-white",
        StatusVariant::Warning => "bg-warning text-white",
        StatusVariant::Destructive => "bg-destructive text-white dark:bg-destructive-foreground",
    };
    view! {
        <span
            aria-hidden="true"
            data-size=size_name
            data-slot="status-indicator"
            class=merge(
                &format!("flex shrink-0 items-center justify-center rounded-full text-[10px] font-medium ring-2 ring-background [&_svg:not([class*='size-'])]:size-[80%] [&_svg]:pointer-events-none [&_svg]:shrink-0 {size_class} {fill}"),
                &class,
            )
        >
            {children.map(|children| children())}
        </span>
    }
}
