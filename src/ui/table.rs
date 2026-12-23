//! The HTML table elements with styles: a caption, a footer for totals, and
//! a container that scrolls sideways when the columns don't fit. Sorting,
//! filtering and paging are yours to add.

use super::class::merge;
use leptos::prelude::*;

/// The table, in a container that scrolls it sideways when it's wider. Give
/// it `focusable` and a `label` so a keyboard can reach and scroll it: the
/// container becomes a region with that name. `dir` goes on both, so a
/// right-to-left table that overflows starts at its first column.
#[component]
pub fn Table(
    #[prop(optional)] focusable: bool,
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] dir: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let region = focusable && label.is_some();
    let (container_dir, region_label) = (dir.clone(), region.then(|| label.clone()).flatten());
    view! {
        <div
            data-slot="table-container"
            dir=container_dir
            tabindex=focusable.then_some("0")
            role=region.then_some("region")
            aria-label=region_label
            class="relative w-full overflow-x-auto focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring"
        >
            <table data-slot="table" dir=dir aria-label=label class=merge("w-full caption-bottom text-sm", &class)>
                {children()}
            </table>
        </div>
    }
}

#[component]
pub fn TableHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <thead data-slot="table-header" class=merge("[&_tr]:border-b", &class)>{children()}</thead> }
}

#[component]
pub fn TableBody(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <tbody data-slot="table-body" class=merge("[&_tr:last-child]:border-0", &class)>{children()}</tbody> }
}

/// A muted band for totals under the rows.
#[component]
pub fn TableFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <tfoot data-slot="table-footer" class=merge("border-t bg-muted/50 font-medium [&>tr]:last:border-b-0", &class)>{children()}</tfoot> }
}

/// A row. Set `attr:data-state="selected"` to tint a selected one.
#[component]
pub fn TableRow(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <tr data-slot="table-row" class=merge("border-b transition-colors hover:bg-muted/50 has-aria-expanded:bg-muted/50 data-[state=selected]:bg-muted", &class)>
            {children()}
        </tr>
    }
}

#[component]
pub fn TableHead(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    view! {
        <th
            data-slot="table-head"
            class=merge("h-10 whitespace-nowrap px-2 text-start align-middle font-medium text-foreground [&:has([role=checkbox])]:pe-0", &class)
        >
            {children.map(|c| c())}
        </th>
    }
}

#[component]
pub fn TableCell(
    #[prop(optional)] col_span: Option<u32>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <td data-slot="table-cell" colspan=col_span class=merge("whitespace-nowrap p-2 align-middle [&:has([role=checkbox])]:pe-0", &class)>
            {children.map(|c| c())}
        </td>
    }
}

/// A caption under the table, which also names it.
#[component]
pub fn TableCaption(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <caption data-slot="table-caption" class=merge("mt-4 text-sm text-muted-foreground", &class)>{children()}</caption> }
}
