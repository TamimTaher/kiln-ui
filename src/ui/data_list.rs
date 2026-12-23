//! Label and value pairs for one record, like an order or a profile, as a
//! real `dl`.

use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum DataListOrientation {
    /// Label beside its value.
    #[default]
    Horizontal,
    /// Label above its value.
    Vertical,
}

/// The list. Each item lays out by `orientation`; the list always stacks.
#[component]
pub fn DataList(#[prop(optional)] orientation: DataListOrientation, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <dl
            data-slot="data-list"
            data-orientation=if orientation == DataListOrientation::Vertical { "vertical" } else { "horizontal" }
            class=merge("group/data-list flex flex-col gap-1 text-sm", &class)
        >
            {children()}
        </dl>
    }
}

/// One label and one value.
#[component]
pub fn DataListItem(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="data-list-item"
            class=merge(
                "flex gap-4 py-2 group-data-[orientation=horizontal]/data-list:flex-row group-data-[orientation=horizontal]/data-list:items-center group-data-[orientation=vertical]/data-list:flex-col group-data-[orientation=vertical]/data-list:gap-1",
                &class,
            )
        >
            {children()}
        </div>
    }
}

#[component]
pub fn DataListItemLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <dt
            data-slot="data-list-item-label"
            class=merge("min-w-24 shrink-0 font-medium text-muted-foreground group-data-[orientation=vertical]/data-list:min-w-0", &class)
        >
            {children()}
        </dt>
    }
}

#[component]
pub fn DataListItemValue(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <dd data-slot="data-list-item-value" class=merge("flex-1 text-foreground", &class)>{children()}</dd> }
}
