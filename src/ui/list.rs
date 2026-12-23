//! Grouped rows people reorder by mouse, touch or keyboard, across groups
//! too: a support queue by priority, a roadmap in Now, Next and Later.

use super::class::merge;
use super::sortable::{Engine, Spec};
pub use super::sortable::{MoveDetails, SortItem};
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const SPEC: Spec = Spec { root: "data-list", group: "data-list-group", item: "data-list-item", columns: false, whole: "list", place: "group" };

const ROW: &str = "relative flex items-center gap-2 rounded-[10px] border bg-card px-3 py-2 text-sm shadow-xs [&_img]:pointer-events-none";
const DROP_LINE: &str = "data-[drop=after]:after:absolute data-[drop=before]:before:absolute data-[drop=after]:after:inset-x-1 data-[drop=before]:before:inset-x-1 data-[drop=before]:before:-top-[5px] data-[drop=after]:after:-bottom-[5px] data-[drop=after]:after:h-0.5 data-[drop=before]:before:h-0.5 data-[drop=after]:after:rounded-full data-[drop=before]:before:rounded-full data-[drop=after]:after:bg-primary data-[drop=before]:before:bg-primary";

/// A plain item: an id, a name and the group it sits in.
#[derive(Clone, PartialEq, Debug)]
pub struct ListEntry {
    pub id: String,
    pub name: String,
    pub status: String,
}

impl ListEntry {
    pub fn new(id: impl Into<String>, name: impl Into<String>, status: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), status: status.into() }
    }
}

impl SortItem for ListEntry {
    fn id(&self) -> &str {
        &self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn group(&self) -> &str {
        &self.status
    }
    fn set_group(&mut self, group: &str) {
        self.status = group.to_string();
    }
}

#[derive(Clone)]
struct GroupId(String);

/// The list: holds the items and the drag, and stacks its groups. Render
/// each group's rows from `value`, which the list reorders as people move them.
#[component]
pub fn ListProvider<T: SortItem>(
    value: RwSignal<Vec<T>>,
    /// Runs when an item is picked up, by the pointer or the keyboard.
    #[prop(optional, into)]
    on_move_start: Option<Callback<MoveDetails>>,
    /// Runs when an item is dropped, or its move is cancelled (`to` is `None`).
    #[prop(optional, into)]
    on_move_end: Option<Callback<MoveDetails>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let engine = Engine::new(SPEC, format!("list-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)), value, on_move_start, on_move_end);
    provide_context(engine);
    view! {
        <div
            data-list=engine.id()
            data-slot="list"
            data-dragging=move || engine.dragging().then_some("")
            class=merge("flex w-full flex-col gap-4 data-dragging:select-none", &class)
        >
            {children()}
            <p class="sr-only" id=engine.help_id()>"Press Space or Enter to pick up an item. The arrow keys move it, Space or Enter drops it, and Escape cancels."</p>
            <p aria-live="polite" class="sr-only" role="status">{move || engine.said()}</p>
        </div>
    }
}

/// One group: the drop target for its rows, ringed while a row is over it.
#[component]
pub fn ListGroup(#[prop(into)] id: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let engine = expect_context::<Engine>();
    provide_context(GroupId(id.clone()));
    let over = {
        let id = id.clone();
        move || engine.over(&id).then_some("")
    };
    view! {
        <div
            role="group"
            aria-labelledby=format!("{}-{id}-header", engine.id())
            data-list-group=id
            data-over=over
            data-slot="list-group"
            class=merge(
                "flex shrink-0 flex-col overflow-hidden rounded-[14px] border bg-muted/50 ring-2 ring-inset ring-transparent transition-shadow duration-150 data-over:ring-primary motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// A group's title row: a colored dot and the name, or your own children.
/// `name` is what announcements call the group either way.
#[component]
pub fn ListHeader(
    /// The dot's color: any CSS color, a theme variable included.
    #[prop(optional, into)]
    color: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let engine = expect_context::<Engine>();
    let group = use_context::<GroupId>().map(|g| g.0).unwrap_or_default();
    let content = match children {
        Some(children) => children().into_any(),
        None => view! {
            {color.map(|color| view! { <span aria-hidden="true" data-slot="list-header-dot" class="size-2 shrink-0 rounded-full" style=format!("background-color:{color}")></span> })}
            {name.clone()}
        }
        .into_any(),
    };
    view! {
        <div
            id=format!("{}-{group}-header", engine.id())
            data-sort-header=""
            data-name=name
            data-slot="list-header"
            class=merge("flex shrink-0 items-center gap-2 border-b px-3 py-2.5 text-sm font-medium", &class)
        >
            {content}
        </div>
    }
}

/// A group's rows, in order.
#[component]
pub fn ListItems(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="list-items" class=merge("flex min-h-12 flex-1 flex-col gap-2 p-2", &class)>{children()}</div> }
}

/// A row: focusable, and dragged up and down by any part of it that isn't a
/// control of its own (a link, a button, a field, or anything marked
/// `data-no-drag`). While it's dragged, a copy follows the pointer.
#[component]
pub fn ListItem(
    #[prop(into)] id: String,
    #[prop(into)] name: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let engine = expect_context::<Engine>();
    let id = StoredValue::new(id);
    let content = {
        let children = children.clone();
        let name = name.clone();
        move || match &children {
            Some(children) => children().into_any(),
            None => view! { <p class="m-0 text-sm font-medium">{name.clone()}</p> }.into_any(),
        }
    };
    let overlay_content = content.clone();
    // The copy is `fixed`, so it drops the row's `relative`.
    let overlay_class = format!("{} pointer-events-none fixed z-50 cursor-grabbing shadow-lg ring-2 ring-primary", merge(&ROW.replace("relative ", ""), &class));
    view! {
        <div
            role="button"
            tabindex="0"
            aria-describedby=engine.help_id()
            aria-pressed=move || engine.lifted(&id.get_value()).then_some("true")
            aria-roledescription="draggable item"
            data-drop=move || engine.drop_of(&id.get_value())
            data-held=move || engine.held(&id.get_value()).then_some("")
            data-lifted=move || engine.lifted(&id.get_value()).then_some("")
            data-list-item=id.get_value()
            data-slot="list-item"
            class=format!(
                "{} cursor-grab touch-manipulation select-none outline-none transition-[opacity,box-shadow] duration-150 [-webkit-touch-callout:none] focus-visible:ring-[3px] focus-visible:ring-ring/50 active:cursor-grabbing data-held:opacity-40 data-lifted:shadow-md data-lifted:ring-2 data-lifted:ring-primary motion-reduce:transition-none {DROP_LINE}",
                merge(ROW, &class),
            )
            on:pointerdown=move |ev| engine.grab(&id.get_value(), &ev)
            on:pointermove=move |ev| engine.track(&ev)
            on:pointerup=move |ev| engine.release(&ev)
            on:pointercancel=move |_| engine.cancel()
            on:keydown=move |ev| engine.key(&id.get_value(), &ev)
            on:blur=move |_| engine.leave(&id.get_value())
        >
            {content}
        </div>
        <Show when=move || engine.held(&id.get_value())>
            <div
                aria-hidden="true"
                data-slot="list-item-overlay"
                class=overlay_class.clone()
                style=move || engine.overlay_style(&id.get_value()).unwrap_or_default()
            >
                {overlay_content.clone()}
            </div>
        </Show>
    }
}
