use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::list::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "list",
    group: "Data",
    title: "List",
    icon: crate::icons::NAV_ROWS,
    summary: "Grouped rows people reorder by mouse, touch or keyboard, across groups too: a sortable list where a board won't fit.",
    intro: "A list stacks rows in groups, one group under another, and people reorder them by dragging a row up or down or with the keyboard, from one group into the next. It suits a support queue by priority, a roadmap split into Now, Next and Later, or tasks by status in a side panel. The pointer and key handling is the list's own code, with no drag-and-drop package. When the stages should sit side by side, use a Kanban board. Rows people sort by a column belong in a Table.",
    file: "src/ui/list.rs",
    source: include_str!("../ui/list.rs"),
    depends: &[],
    extra_files: &[("src/ui/sortable.rs", include_str!("../ui/sortable.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::list::*;

let tasks = RwSignal::new(vec![ListEntry::new("1", "Research competitors", "todo")]);
view! {
    <ListProvider value=tasks>
        <ListGroup id="todo">
            <ListHeader name="To Do" />
            <ListItems>
                <For each=move || tasks.get() key=|t| t.id.clone() let:task>
                    <ListItem id=task.id name=task.name />
                </For>
            </ListItems>
        </ListGroup>
    </ListProvider>
}"#,
    a11y: "Each row is a tab stop with the button role, described as a draggable item, and its `aria-describedby` points at a hidden line explaining the keys. A row lifted from the keyboard reports `aria-pressed` as true and drops where it is once focus leaves it, by Tab or a click. Each group is a group labeled by its header. A polite live region announces each pick-up, step, drop and cancel, such as Dropped Search ignores accents in Closed, position 2 of 2, and calls the group by the header's name. What stays with you: a header with a name in every group, a name on every item that reads well aloud, and a translation of the English sentences in `src/ui/sortable.rs`.",
    keys: &[
        ("Space", "On a row, picks it up. On a row you are holding, drops it where it is."),
        ("Enter", "On a row, picks it up. On a row you are holding, drops it where it is."),
        ("ArrowUp", "Moves the held row up one place. From the top of a group, moves it to the end of the group above."),
        ("ArrowDown", "Moves the held row down one place. From the end of a group, moves it to the top of the group below."),
        ("Home", "Moves the held row to the top of its group."),
        ("End", "Moves the held row to the end of its group."),
        ("Esc", "Cancels the move and puts the row back where it was picked up, during a mouse drag as well."),
        ("Tab", "Drops the held row where it is and moves focus on. With no row held, moves focus as usual."),
    ],
    demos: &[
        ("single_group", "Single group", "Five books under one Reading list header, every item sharing the same status, so the rows only move up and down and Home and End reach the top and the bottom. Each row's number follows its place, since it comes from the order of the signal. Reach for this when people rank one queue, a reading list or a playlist, with no stages to sort into."),
        ("custom_items", "Custom items", "A support queue under Urgent, This week and Later, where each row has a grip icon, the ticket's title, an outline Badge for its kind and the owner's avatar, and each header ends in a count. ListItem renders its children in place of its name, and ListHeader its children in place of the dot, while its `name` still names the group aloud. The grip is only a hint."),
        ("move_events", "Move events", "Three issues under Open and Closed, with a line under the list that prints what `on_move_start` and `on_move_end` report: the row, the group and position it came from, and where it went to, or that it went back when the move was cancelled. Both fire for a drag and for the keyboard. Save or log a move from the end event, which fires once when the move is over."),
        ("scrolling", "Scrolling", "Ten roadmap items under Now, Next and Later, in a list given `h-80` and `overflow-y-auto` so it scrolls inside its own frame. Drag a row near the frame's top or bottom edge and the list scrolls under it. Pick this when the list shares a panel with other content, since a list without a height grows the page and the same drag scrolls the window instead."),
    ],
    demo_source: include_str!("list.rs"),
    render,
    api: &[
        (
            "ListProvider",
            &[
                ("value", "RwSignal<Vec<T>>", "—", "The items, in order, as any `T: SortItem`, such as ListEntry."),
                ("on_move_start", "Option<Callback<MoveDetails>>", "None", "Runs when an item is picked up."),
                ("on_move_end", "Option<Callback<MoveDetails>>", "None", "Runs when an item is dropped or put back."),
                ("class", "String", "\"\"", "Extra classes, such as a height."),
            ],
        ),
        ("ListGroup", &[("id", "String", "—", "The group's id: items with that status."), ("class", "String", "\"\"", "Extra classes.")]),
        ("ListHeader", &[("name", "Option<String>", "None", "The group's name, said aloud."), ("color", "Option<String>", "None", "A dot before the name."), ("class", "String", "\"\"", "Extra classes.")]),
        ("ListItem", &[("id", "String", "—", "The item's id."), ("name", "String", "—", "Its name: the row's content without children."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, single_group, custom_items, move_events, scrolling);

// <hero>
fn hero() -> impl IntoView {
    let statuses = [("todo", "To Do", "var(--muted-foreground)"), ("in-progress", "In Progress", "var(--chart-2)"), ("done", "Done", "var(--primary)")];
    let tasks = RwSignal::new(vec![
        ListEntry::new("1", "Research competitors", "todo"),
        ListEntry::new("2", "Write documentation", "todo"),
        ListEntry::new("3", "Build dashboard", "in-progress"),
        ListEntry::new("4", "API integration", "in-progress"),
        ListEntry::new("5", "Set up project", "done"),
    ]);
    view! {
        <ListProvider class="mx-auto max-w-md" value=tasks>
            {statuses
                .map(|(id, name, color)| view! {
                    <ListGroup id=id>
                        <ListHeader color=color name=name />
                        <ListItems>
                            <For each=move || tasks.get().into_iter().filter(move |t| t.status == id) key=|t| t.id.clone() let:task>
                                <ListItem id=task.id name=task.name />
                            </For>
                        </ListItems>
                    </ListGroup>
                })
                .collect_view()}
        </ListProvider>
    }
}
// </hero>

// <single_group>
fn single_group() -> impl IntoView {
    let books = RwSignal::new(vec![
        ListEntry::new("1", "The Design of Everyday Things", "reading"),
        ListEntry::new("2", "Thinking, Fast and Slow", "reading"),
        ListEntry::new("3", "A Pattern Language", "reading"),
        ListEntry::new("4", "The Pragmatic Programmer", "reading"),
        ListEntry::new("5", "Refactoring UI", "reading"),
    ]);
    view! {
        <ListProvider class="mx-auto max-w-sm" value=books>
            <ListGroup id="reading">
                <ListHeader name="Reading list" />
                <ListItems>
                    <For each=move || books.get() key=|b| b.id.clone() let:book>
                        <ListItem id=book.id.clone() name=book.name.clone()>
                            <span aria-hidden="true" class="w-4 shrink-0 tabular-nums text-muted-foreground">
                                {
                                    let id = book.id.clone();
                                    move || books.with(|b| b.iter().position(|x| x.id == id).unwrap_or(0) + 1)
                                }
                            </span>
                            <span class="min-w-0 truncate font-medium">{book.name.clone()}</span>
                        </ListItem>
                    </For>
                </ListItems>
            </ListGroup>
        </ListProvider>
    }
}
// </single_group>

// <custom_items>
#[derive(Clone, PartialEq)]
struct Ticket {
    id: &'static str,
    name: &'static str,
    label: &'static str,
    owner: (&'static str, &'static str),
    status: String,
}

impl SortItem for Ticket {
    fn id(&self) -> &str {
        self.id
    }
    fn name(&self) -> &str {
        self.name
    }
    fn group(&self) -> &str {
        &self.status
    }
    fn set_group(&mut self, group: &str) {
        self.status = group.to_string();
    }
}

fn custom_items() -> impl IntoView {
    let (shadcn, max, evil) = (("shadcn", "https://github.com/shadcn.png"), ("Max Leiter", "https://github.com/maxleiter.png"), ("Evil Rabbit", "https://github.com/evilrabbit.png"));
    let ticket = |id, name, label, owner, status: &str| Ticket { id, name, label, owner, status: status.to_string() };
    let tickets = RwSignal::new(vec![
        ticket("t1", "Refund a double charge", "Billing", shadcn, "urgent"),
        ticket("t2", "Reset two-factor for an admin", "Access", max, "urgent"),
        ticket("t3", "Export skips archived rows", "Bug", evil, "soon"),
        ticket("t4", "Can seats be moved between teams?", "Question", max, "later"),
    ]);
    let priorities = [("urgent", "Urgent"), ("soon", "This week"), ("later", "Later")];
    view! {
        <ListProvider class="mx-auto max-w-md" value=tickets>
            {priorities
                .map(|(id, name)| view! {
                    <ListGroup id=id>
                        <ListHeader name=name>
                            {name}
                            <span class="ms-auto text-xs font-normal tabular-nums text-muted-foreground">
                                {move || tickets.with(|t| t.iter().filter(|t| t.status == id).count())}
                            </span>
                        </ListHeader>
                        <ListItems>
                            <For each=move || tickets.get().into_iter().filter(move |t| t.status == id) key=|t| t.id let:t>
                                <ListItem class="ps-1.5" id=t.id name=t.name>
                                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true" class="size-4 shrink-0 text-muted-foreground">
                                        <path d="M9 12h.01M9 5h.01M9 19h.01M15 12h.01M15 5h.01M15 19h.01" />
                                    </svg>
                                    <bdi class="min-w-0 flex-1 truncate font-medium">{t.name}</bdi>
                                    <Badge variant=BadgeVariant::Outline>{t.label}</Badge>
                                    <span data-slot="avatar" class="relative flex size-6 shrink-0 overflow-hidden rounded-full">
                                        <img alt=t.owner.0 class="aspect-square size-full" height="24" width="24" src=t.owner.1 />
                                    </span>
                                </ListItem>
                            </For>
                        </ListItems>
                    </ListGroup>
                })
                .collect_view()}
        </ListProvider>
    }
}
// </custom_items>

// <move_events>
fn move_events() -> impl IntoView {
    let statuses = [("open", "Open", "var(--muted-foreground)"), ("closed", "Closed", "var(--primary)")];
    let status_name = move |id: &str| statuses.iter().find(|s| s.0 == id).map_or(id.to_string(), |s| s.1.to_string());
    let issues = RwSignal::new(vec![
        ListEntry::new("1", "Search ignores accents", "open"),
        ListEntry::new("2", "Tooltip flickers on hover", "open"),
        ListEntry::new("3", "Broken link in the docs", "closed"),
    ]);
    let log = RwSignal::new("Move an item to see its events.".to_string());
    let name_of = move |id: &str| issues.with_untracked(|i| i.iter().find(|x| x.id == id).map(|x| x.name.clone()).unwrap_or_default());
    let started = move |d: MoveDetails| log.set(format!("on_move_start: {} from {}, position {}.", name_of(&d.id), status_name(&d.from.group), d.from.index + 1));
    let ended = move |d: MoveDetails| {
        log.set(match d.to {
            None => format!("on_move_end: {} was put back (cancelled).", name_of(&d.id)),
            Some(to) => format!("on_move_end: {} from {} to {}, position {}.", name_of(&d.id), status_name(&d.from.group), status_name(&to.group), to.index + 1),
        })
    };
    view! {
        <div class="mx-auto flex w-full max-w-md flex-col gap-3">
            <ListProvider on_move_end=ended on_move_start=started value=issues>
                {statuses
                    .map(|(id, name, color)| view! {
                        <ListGroup id=id>
                            <ListHeader color=color name=name />
                            <ListItems>
                                <For each=move || issues.get().into_iter().filter(move |t| t.status == id) key=|t| t.id.clone() let:issue>
                                    <ListItem id=issue.id name=issue.name />
                                </For>
                            </ListItems>
                        </ListGroup>
                    })
                    .collect_view()}
            </ListProvider>
            <p class="m-0 min-h-[2lh] text-sm text-muted-foreground"><bdi>{move || log.get()}</bdi></p>
        </div>
    }
}
// </move_events>

// <scrolling>
fn scrolling() -> impl IntoView {
    let statuses = [("now", "Now", "var(--chart-2)"), ("next", "Next", "var(--muted-foreground)"), ("later", "Later", "var(--chart-4)")];
    let titles = [
        "Pricing page copy",
        "Onboarding checklist",
        "Invite teammates",
        "Usage-based billing",
        "Audit log export",
        "Single sign-on",
        "Custom domains",
        "Webhooks retry",
        "Mobile layout pass",
        "Keyboard shortcuts",
    ];
    let items = RwSignal::new(
        titles
            .iter()
            .enumerate()
            .map(|(i, name)| ListEntry::new(format!("item-{}", i + 1), *name, if i < 3 { "now" } else if i < 6 { "next" } else { "later" }))
            .collect::<Vec<_>>(),
    );
    view! {
        <ListProvider class="mx-auto h-80 max-w-md overflow-y-auto overscroll-contain" value=items>
            {statuses
                .map(|(id, name, color)| view! {
                    <ListGroup id=id>
                        <ListHeader color=color name=name />
                        <ListItems>
                            <For each=move || items.get().into_iter().filter(move |t| t.status == id) key=|t| t.id.clone() let:item>
                                <ListItem id=item.id name=item.name />
                            </For>
                        </ListItems>
                    </ListGroup>
                })
                .collect_view()}
        </ListProvider>
    }
}
// </scrolling>
