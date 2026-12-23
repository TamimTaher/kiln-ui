use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::kanban::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "kanban",
    group: "Data",
    title: "Kanban",
    icon: crate::icons::NAV_KANBAN,
    summary: "Columns of cards people move by mouse, touch or keyboard: a kanban board with its own drag code and announced moves.",
    intro: "A kanban board lays work out in columns, one per stage, and people move each card along by dragging it or with the keyboard. Reach for it when work passes through a few fixed stages and people move it themselves: a sprint, a hiring pipeline, a content calendar. The board handles the pointer and the keys in its own code, so it adds no drag-and-drop package. Records people sort and compare belong in a Table. For one column of grouped rows in a narrow panel, use a List.",
    file: "src/ui/kanban.rs",
    source: include_str!("../ui/kanban.rs"),
    depends: &[],
    extra_files: &[("src/ui/sortable.rs", include_str!("../ui/sortable.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::kanban::*;

let columns = vec![KanbanColumn { id: "todo", name: "To Do" }, KanbanColumn { id: "done", name: "Done" }];
let tasks = RwSignal::new(vec![KanbanEntry::new("1", "Write docs", "todo")]);
view! {
    <KanbanProvider columns=columns value=tasks>
        <KanbanBoard id="todo">
            <KanbanHeader>"To Do"</KanbanHeader>
            <KanbanCards>
                <For each=move || tasks.get() key=|t| t.id.clone() let:task>
                    <KanbanCard id=task.id name=task.name />
                </For>
            </KanbanCards>
        </KanbanBoard>
    </KanbanProvider>
}"#,
    a11y: "Each card is a tab stop with the button role, described as a draggable card, and its `aria-describedby` points at a hidden line that explains the keys. A card lifted from the keyboard reports `aria-pressed` as true, and once focus leaves it, by Tab or a click elsewhere, it drops where it is. Each column is a group labeled with its name. A polite live region announces each pick-up, step, drop and cancel, such as Dropped Rotate the API keys in Done, position 2 of 3. What stays with you: give every item a name that reads well aloud, since the announcements use it, and translate the English sentences in `src/ui/sortable.rs` if your app isn't in English.",
    keys: &[
        ("Space", "On a card, picks it up. On a card you are holding, drops it where it is."),
        ("Enter", "On a card, picks it up. On a card you are holding, drops it where it is."),
        ("ArrowUp", "Moves the held card up one place in its column."),
        ("ArrowDown", "Moves the held card down one place in its column."),
        ("ArrowLeft", "Moves the held card to the previous column, or to the next one in a right-to-left layout, keeping its position where the column has room."),
        ("ArrowRight", "Moves the held card to the next column, or to the previous one in a right-to-left layout, keeping its position where the column has room."),
        ("Home", "Moves the held card to the top of its column."),
        ("End", "Moves the held card to the bottom of its column."),
        ("Esc", "Cancels the move and puts the card back where it was picked up, during a mouse drag as well."),
        ("Tab", "Drops the held card where it is and moves focus on. With no card held, moves focus as usual."),
    ],
    demos: &[
        ("custom_cards", "Custom cards", "A product roadmap in Planned, Building and Shipped, where each card shows a feature, its date range, its owner's avatar and a Badge for its area, and each header has a colored dot and a count. KanbanCard renders its children in place of its name. Pick this when people need the owner or the dates to decide where a card goes, and keep longer details off the board."),
        ("move_events", "Move events", "Four tasks across To Do, Doing and Done, with a line under the board that prints what `on_move_start` and `on_move_end` report: the card, where it came from, and where it went to, or that it went back when the move was cancelled. Both fire for a drag and for the keyboard. Save or log a move from the end event, since it fires once when the move is over."),
        ("scrolling", "Scrolling", "Twelve bug reports, eight in Inbox and four in Triaged, on a board fixed at `h-80`. The columns stretch to that height and their cards scroll inside them, so a long Inbox doesn't push the page down. Drag a card near a column's top or bottom edge and the column scrolls under it, and where the four columns don't fit, the board's side edges scroll it sideways the same way."),
    ],
    demo_source: include_str!("kanban.rs"),
    render,
    api: &[
        (
            "KanbanProvider",
            &[
                ("columns", "Vec<KanbanColumn>", "—", "The columns, in order: an id and a name each."),
                ("value", "RwSignal<Vec<T>>", "—", "The cards, in order, as any `T: SortItem`, such as KanbanEntry."),
                ("on_move_start", "Option<Callback<MoveDetails>>", "None", "Runs when a card is picked up."),
                ("on_move_end", "Option<Callback<MoveDetails>>", "None", "Runs when a card is dropped or put back."),
                ("class", "String", "\"\"", "Extra classes, such as a height."),
            ],
        ),
        ("KanbanBoard", &[("id", "String", "—", "The column's id."), ("class", "String", "\"\"", "Extra classes.")]),
        ("KanbanCard", &[("id", "String", "—", "The card's id."), ("name", "String", "—", "Its name: the card's content without children."), ("class", "String", "\"\"", "Extra classes.")]),
        ("KanbanHeader / KanbanCards", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, custom_cards, move_events, scrolling);

// <hero>
fn hero() -> impl IntoView {
    let columns = [("backlog", "Backlog"), ("todo", "To Do"), ("in-progress", "In Progress"), ("done", "Done")];
    let tasks = RwSignal::new(vec![
        KanbanEntry::new("1", "Research competitors", "done"),
        KanbanEntry::new("2", "Define user personas", "done"),
        KanbanEntry::new("3", "Create wireframes", "in-progress"),
        KanbanEntry::new("4", "Design system setup", "in-progress"),
        KanbanEntry::new("5", "Build component library", "todo"),
        KanbanEntry::new("6", "Implement authentication", "todo"),
        KanbanEntry::new("7", "API integration", "todo"),
        KanbanEntry::new("8", "Write documentation", "backlog"),
        KanbanEntry::new("9", "Set up CI/CD", "backlog"),
        KanbanEntry::new("10", "Performance testing", "backlog"),
    ]);
    view! {
        <KanbanProvider columns={columns.map(|(id, name)| KanbanColumn { id, name }).to_vec()} value=tasks>
            {columns
                .map(|(id, name)| view! {
                    <KanbanBoard id=id>
                        <KanbanHeader>{name}</KanbanHeader>
                        <KanbanCards>
                            <For each=move || tasks.get().into_iter().filter(move |t| t.column == id) key=|t| t.id.clone() let:task>
                                <KanbanCard id=task.id name=task.name />
                            </For>
                        </KanbanCards>
                    </KanbanBoard>
                })
                .collect_view()}
        </KanbanProvider>
    }
}
// </hero>

// <custom_cards>
#[derive(Clone, PartialEq)]
struct Feature {
    id: &'static str,
    name: &'static str,
    span: &'static str,
    owner: (&'static str, &'static str),
    tag: &'static str,
    column: String,
}

impl SortItem for Feature {
    fn id(&self) -> &str {
        self.id
    }
    fn name(&self) -> &str {
        self.name
    }
    fn group(&self) -> &str {
        &self.column
    }
    fn set_group(&mut self, group: &str) {
        self.column = group.to_string();
    }
}

fn custom_cards() -> impl IntoView {
    let columns = [("planned", "Planned", "bg-muted-foreground"), ("building", "Building", "bg-chart-2"), ("shipped", "Shipped", "bg-primary")];
    let (shadcn, max, evil) = (("shadcn", "https://github.com/shadcn.png"), ("Max Leiter", "https://github.com/maxleiter.png"), ("Evil Rabbit", "https://github.com/evilrabbit.png"));
    let feature = |id, name, span, owner, tag, column: &str| Feature { id, name, span, owner, tag, column: column.to_string() };
    let features = RwSignal::new(vec![
        feature("f1", "Saved filters", "Nov 16 – Dec 4", max, "Search", "planned"),
        feature("f2", "Bulk edit for invoices", "Nov 30 – Dec 18", evil, "Billing", "planned"),
        feature("f3", "Two-factor sign-in", "Nov 2 – 20", shadcn, "Security", "building"),
        feature("f4", "CSV export", "Nov 9 – 27", max, "Reports", "building"),
        feature("f5", "Dark mode", "Oct 12 – 30", evil, "Design", "shipped"),
    ]);
    view! {
        <KanbanProvider columns={columns.map(|(id, name, _)| KanbanColumn { id, name }).to_vec()} value=features>
            {columns
                .map(|(id, name, dot)| view! {
                    <KanbanBoard id=id>
                        <KanbanHeader>
                            <span aria-hidden="true" class=format!("size-2 rounded-full {dot}")></span>
                            {name}
                            <span class="ms-auto text-xs font-normal tabular-nums text-muted-foreground">
                                {move || features.with(|f| f.iter().filter(|f| f.column == id).count())}
                            </span>
                        </KanbanHeader>
                        <KanbanCards>
                            <For each=move || features.get().into_iter().filter(move |f| f.column == id) key=|f| f.id let:item>
                                <KanbanCard id=item.id name=item.name>
                                    <div class="flex items-start justify-between gap-2">
                                        <div class="flex min-w-0 flex-col gap-1">
                                            <p class="m-0 text-sm font-medium">{item.name}</p>
                                            <p class="m-0 text-xs text-muted-foreground">{item.span}</p>
                                        </div>
                                        <span data-slot="avatar" class="relative flex size-6 shrink-0 overflow-hidden rounded-full">
                                            <img alt=item.owner.0 class="aspect-square size-full" height="24" width="24" src=item.owner.1 />
                                        </span>
                                    </div>
                                    <Badge class="mt-3" variant=BadgeVariant::Secondary>{item.tag}</Badge>
                                </KanbanCard>
                            </For>
                        </KanbanCards>
                    </KanbanBoard>
                })
                .collect_view()}
        </KanbanProvider>
    }
}
// </custom_cards>

// <move_events>
fn move_events() -> impl IntoView {
    let columns = [("todo", "To Do"), ("doing", "Doing"), ("done", "Done")];
    let column_name = move |id: &str| columns.iter().find(|c| c.0 == id).map_or(id.to_string(), |c| c.1.to_string());
    let tasks = RwSignal::new(vec![
        KanbanEntry::new("1", "Draft the release notes", "todo"),
        KanbanEntry::new("2", "Update the pricing page", "todo"),
        KanbanEntry::new("3", "Fix the login redirect", "doing"),
        KanbanEntry::new("4", "Rotate the API keys", "done"),
    ]);
    let log = RwSignal::new("Move a card to see its events.".to_string());
    let name_of = move |id: &str| tasks.with_untracked(|t| t.iter().find(|x| x.id == id).map(|x| x.name.clone()).unwrap_or_default());
    let started = move |d: MoveDetails| log.set(format!("on_move_start: {} from {}, position {}.", name_of(&d.id), column_name(&d.from.group), d.from.index + 1));
    let ended = move |d: MoveDetails| {
        log.set(match d.to {
            None => format!("on_move_end: {} was put back (cancelled).", name_of(&d.id)),
            Some(to) => format!("on_move_end: {} from {} to {}, position {}.", name_of(&d.id), column_name(&d.from.group), column_name(&to.group), to.index + 1),
        })
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <KanbanProvider columns={columns.map(|(id, name)| KanbanColumn { id, name }).to_vec()} on_move_end=ended on_move_start=started value=tasks>
                {columns
                    .map(|(id, name)| view! {
                        <KanbanBoard id=id>
                            <KanbanHeader>{name}</KanbanHeader>
                            <KanbanCards>
                                <For each=move || tasks.get().into_iter().filter(move |t| t.column == id) key=|t| t.id.clone() let:task>
                                    <KanbanCard id=task.id name=task.name />
                                </For>
                            </KanbanCards>
                        </KanbanBoard>
                    })
                    .collect_view()}
            </KanbanProvider>
            <p class="m-0 min-h-[2lh] text-sm text-muted-foreground"><bdi>{move || log.get()}</bdi></p>
        </div>
    }
}
// </move_events>

// <scrolling>
fn scrolling() -> impl IntoView {
    let columns = [("inbox", "Inbox"), ("triaged", "Triaged"), ("fixing", "Fixing"), ("closed", "Closed")];
    let titles = [
        "Typo on the sign-up page",
        "Avatar upload times out",
        "Search ignores accents",
        "Chart legend overlaps",
        "Email footer is blank",
        "Session ends too early",
        "Export misses the last row",
        "Tooltip flickers on hover",
        "Wrong currency in receipts",
        "Slow dashboard on Safari",
        "Broken link in the docs",
        "Date picker skips a month",
    ];
    let issues = RwSignal::new(
        titles
            .iter()
            .enumerate()
            .map(|(i, name)| KanbanEntry::new(format!("issue-{}", i + 1), *name, if i < 8 { "inbox" } else { "triaged" }))
            .collect::<Vec<_>>(),
    );
    view! {
        <KanbanProvider class="h-80" columns={columns.map(|(id, name)| KanbanColumn { id, name }).to_vec()} value=issues>
            {columns
                .map(|(id, name)| view! {
                    <KanbanBoard class="min-h-0" id=id>
                        <KanbanHeader>
                            {name}
                            <span class="ms-auto text-xs font-normal tabular-nums text-muted-foreground">
                                {move || issues.with(|i| i.iter().filter(|i| i.column == id).count())}
                            </span>
                        </KanbanHeader>
                        <KanbanCards>
                            <For each=move || issues.get().into_iter().filter(move |t| t.column == id) key=|t| t.id.clone() let:issue>
                                <KanbanCard class="py-2" id=issue.id name=issue.name />
                            </For>
                        </KanbanCards>
                    </KanbanBoard>
                })
                .collect_view()}
        </KanbanProvider>
    }
}
// </scrolling>
