//! Columns of cards people move by mouse, touch or keyboard: a sprint, a
//! hiring pipeline, a content calendar.

use super::class::merge;
use super::sortable::{Engine, Spec};
pub use super::sortable::{MoveDetails, SortItem};
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

const SPEC: Spec = Spec { root: "data-kanban", group: "data-kanban-column", item: "data-kanban-card", columns: true, whole: "board", place: "column" };

const CARD: &str = "relative rounded-[10px] border bg-card p-3 text-sm shadow-xs [&_img]:pointer-events-none";
const DROP_LINE: &str = "data-[drop=after]:after:absolute data-[drop=before]:before:absolute data-[drop=after]:after:inset-x-1 data-[drop=before]:before:inset-x-1 data-[drop=before]:before:-top-[5px] data-[drop=after]:after:-bottom-[5px] data-[drop=after]:after:h-0.5 data-[drop=before]:before:h-0.5 data-[drop=after]:after:rounded-full data-[drop=before]:before:rounded-full data-[drop=after]:after:bg-primary data-[drop=before]:before:bg-primary";

/// A plain card: an id, a name and the column it sits in.
#[derive(Clone, PartialEq, Debug)]
pub struct KanbanEntry {
    pub id: String,
    pub name: String,
    pub column: String,
}

impl KanbanEntry {
    pub fn new(id: impl Into<String>, name: impl Into<String>, column: impl Into<String>) -> Self {
        Self { id: id.into(), name: name.into(), column: column.into() }
    }
}

impl SortItem for KanbanEntry {
    fn id(&self) -> &str {
        &self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn group(&self) -> &str {
        &self.column
    }
    fn set_group(&mut self, group: &str) {
        self.column = group.to_string();
    }
}

/// A column: its id and the name it's announced by.
#[derive(Clone, PartialEq, Debug)]
pub struct KanbanColumn {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Copy)]
struct Columns(StoredValue<Vec<KanbanColumn>>);

/// The board: holds the cards and the drag, and lays the columns out side
/// by side. Render each column's cards from `value`.
#[component]
pub fn KanbanProvider<T: SortItem>(
    /// The columns, in order: a `KanbanBoard` for each.
    columns: Vec<KanbanColumn>,
    value: RwSignal<Vec<T>>,
    /// Runs when a card is picked up, by the pointer or the keyboard.
    #[prop(optional, into)]
    on_move_start: Option<Callback<MoveDetails>>,
    /// Runs when a card is dropped, or its move is cancelled (`to` is `None`).
    #[prop(optional, into)]
    on_move_end: Option<Callback<MoveDetails>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let engine = Engine::new(SPEC, format!("kanban-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)), value, on_move_start, on_move_end);
    provide_context(engine);
    provide_context(Columns(StoredValue::new(columns)));
    view! {
        <div
            data-kanban=engine.id()
            data-slot="kanban"
            data-dragging=move || engine.dragging().then_some("")
            class=merge("grid w-full auto-cols-[minmax(11rem,1fr)] grid-flow-col auto-rows-[minmax(0,1fr)] gap-4 overflow-x-auto data-dragging:select-none", &class)
        >
            {children()}
            <p class="sr-only" id=engine.help_id()>"Press Space or Enter to pick up a card. The arrow keys move it, Space or Enter drops it, and Escape cancels."</p>
            <p aria-live="polite" class="sr-only" role="status">{move || engine.said()}</p>
        </div>
    }
}

/// One column: the drop target for its cards, ringed while a card is over it.
#[component]
pub fn KanbanBoard(#[prop(into)] id: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let engine = expect_context::<Engine>();
    let name = use_context::<Columns>()
        .and_then(|c| c.0.with_value(|cols| cols.iter().find(|col| col.id == id).map(|col| col.name.to_string())))
        .unwrap_or_else(|| id.clone());
    let over = {
        let id = id.clone();
        move || engine.over(&id).then_some("")
    };
    view! {
        <div
            role="group"
            aria-label=name
            data-kanban-column=id
            data-over=over
            data-slot="kanban-board"
            class=merge(
                "flex min-h-40 min-w-0 flex-col overflow-hidden rounded-[14px] border bg-muted/50 ring-2 ring-inset ring-transparent transition-shadow duration-150 data-over:ring-primary motion-reduce:transition-none",
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// A column's title row.
#[component]
pub fn KanbanHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-sort-header="" data-slot="kanban-header" class=merge("flex shrink-0 items-center gap-2 border-b px-3 py-2.5 text-sm font-medium", &class)>
            {children()}
        </div>
    }
}

/// A column's cards, in order. It scrolls when the board has a height.
#[component]
pub fn KanbanCards(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div data-sort-scroll="" data-slot="kanban-cards" class=merge("flex min-h-0 flex-1 flex-col gap-2 overflow-y-auto overscroll-contain p-2", &class)>
            {children()}
        </div>
    }
}

/// A card: focusable, and dragged by any part of it that isn't a control of
/// its own (a link, a button, a field, or anything marked `data-no-drag`).
/// While it's dragged, a tilted copy follows the pointer.
#[component]
pub fn KanbanCard(
    #[prop(into)] id: String,
    #[prop(into)] name: String,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<ChildrenFn>,
) -> impl IntoView {
    let engine = expect_context::<Engine>();
    let id = StoredValue::new(id);
    let content = {
        let name = name.clone();
        move || match &children {
            Some(children) => children().into_any(),
            None => view! { <p class="m-0 text-sm font-medium">{name.clone()}</p> }.into_any(),
        }
    };
    let overlay_content = content.clone();
    let overlay_class = format!(
        "{} pointer-events-none fixed z-50 rotate-2 cursor-grabbing shadow-lg ring-2 ring-primary motion-reduce:rotate-0 rtl:-rotate-2",
        // The copy is `fixed`, so it drops the card's `relative`.
        merge(&CARD.replace("relative ", ""), &class)
    );
    view! {
        <div
            role="button"
            tabindex="0"
            aria-describedby=engine.help_id()
            aria-pressed=move || engine.lifted(&id.get_value()).then_some("true")
            aria-roledescription="draggable card"
            data-drop=move || engine.drop_of(&id.get_value())
            data-held=move || engine.held(&id.get_value()).then_some("")
            data-lifted=move || engine.lifted(&id.get_value()).then_some("")
            data-kanban-card=id.get_value()
            data-slot="kanban-card"
            class=format!(
                "{} cursor-grab touch-manipulation select-none outline-none transition-[opacity,box-shadow] duration-150 [-webkit-touch-callout:none] focus-visible:ring-[3px] focus-visible:ring-ring/50 active:cursor-grabbing data-held:opacity-40 data-lifted:shadow-md data-lifted:ring-2 data-lifted:ring-primary motion-reduce:transition-none {DROP_LINE}",
                merge(CARD, &class),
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
                data-slot="kanban-card-overlay"
                class=overlay_class.clone()
                style=move || engine.overlay_style(&id.get_value()).unwrap_or_default()
            >
                {overlay_content.clone()}
            </div>
        </Show>
    }
}
