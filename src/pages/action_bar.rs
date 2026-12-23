use crate::icons::*;
use crate::site::Doc;
use crate::ui::action_bar::*;
use crate::ui::alert_dialog::*;
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::icon::Icon;
use crate::ui::dropdown_menu::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "action-bar",
    group: "Overlays",
    title: "Action Bar",
    icon: crate::icons::NAV_ACTION_BAR,
    summary: "A floating action bar that rises from the bottom while rows are selected, shows the count and holds the bulk actions.",
    intro: "An action bar floats at the bottom of the screen while something is selected, with the number of items picked and the actions that apply to all of them at once. It suits tables, file lists and inboxes, where people tick a few rows and then act on the batch. Actions that should always be on screen belong in a Button Group, and a few actions on a single row fit in a Dropdown Menu.",
    file: "src/ui/action_bar.rs",
    source: include_str!("../ui/action_bar.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::action_bar::*;

// The selection decides `open`, and closing the bar clears the selection.
let selected = RwSignal::new(vec!["INV-1042", "INV-1043"]);
let open = RwSignal::new(true);
Effect::new(move |_| {
    if !open.get() {
        selected.set(vec![]);
    }
});

view! {
    <ActionBar open=open>
        <ActionBarContent attr:aria-label="Actions for selected invoices">
            <ActionBarValue count=Signal::derive(move || selected.with(Vec::len)) />
            <ActionBarSeparator />
            <ActionBarBody>
                <Button variant=Variant::Ghost>"Archive"</Button>
                <Button variant=Variant::Destructive>"Delete"</Button>
            </ActionBarBody>
            <ActionBarSeparator />
            <ActionBarClose><Icon d=X /></ActionBarClose>
        </ActionBarContent>
    </ActionBar>
}"#,
    a11y: "ActionBarContent has the `toolbar` role and no name of its own, so give it an `aria-label` that says what the actions apply to, such as \"Actions for selected orders\". The bar sits in the top layer and takes no focus when it opens, so keyboard users reach it by tabbing on from where it sits in the page. Once focus is inside, the arrow keys move between its buttons. ActionBarValue has the `status` role, so screen readers announce the count when it changes. A button that hides its text on small screens with `max-sm:sr-only` keeps that text as its name.",
    keys: &[
        ("Tab", "Moves focus to the next button in the bar."),
        ("Shift + Tab", "Moves focus to the previous button."),
        ("Arrow Right", "Moves focus to the next button in the bar, and from the last one to the first. In a right-to-left layout it moves the other way."),
        ("Arrow Left", "Moves focus to the previous button in the bar, and from the first one to the last. In a right-to-left layout it moves the other way."),
        ("Home", "Moves focus to the first button in the bar."),
        ("End", "Moves focus to the last button in the bar."),
        ("Enter / Space", "Presses the focused button."),
        ("Esc", "Closes the bar from anywhere on the page, unless `close_on_escape` is false or a dialog opened from the bar takes the key first."),
    ],
    demos: &[
        ("close_trigger", "Close trigger", "The full bar with three items counted, opened from an Open button, with `open` held in a signal. Its X is ActionBarClose, a button labeled Close that sets `open` to false, the same thing Escape does, so one effect on `open` covers both ways out. Clear the selection there when closing the bar should also let go of the rows."),
        ("controlled", "Controlled", "There is no ActionBarTrigger here. A Toggle button outside the bar flips `open`, and the X or Escape set it back to false, so your state always matches the screen. This is the shape a real page has, where a selection or other state decides whether the bar shows, while ActionBarTrigger only fits a bar people open on purpose."),
        ("custom_spacing", "Custom spacing", "ActionBarContent takes its padding from `--space`, which starts at `--spacing(2)`, and this demo sets it with a class to `--spacing(3)`, so the bar is a little taller and roomier than the default. Set a smaller step for a tight bar over a dense table, or a larger one around big buttons. The count, the actions and the close button all sit inside that one padding."),
        ("dialog", "Dialog", "The bar holds one action, Delete, and it doesn't run right away: it opens an alert dialog titled Delete selected orders, with Cancel and a destructive Delete. Put a confirmation on any bar action that destroys data or can't be undone. Escape closes the dialog first and leaves the bar open."),
        ("gutter", "Gutter", "Two buttons open the bar with `gutter` set to 24px or 32px, up from the default 16px. The gutter is the space between the bar and the bottom edge, and the bar adds the bottom safe-area inset on top of it, so a phone's home indicator doesn't cover the actions. Raise it when a cookie banner or a player already sits on that edge."),
        ("menu", "Menu", "The bar's body is one More button that opens a menu, holding Archive, Duplicate and a destructive Delete. Put the rare actions in a menu like this when the bar would otherwise run wider than a phone screen, and keep the frequent ones as buttons beside it. The menu flips upward because the bar already sits on the bottom edge."),
        ("positioning", "Positioning", "Three buttons open the bar at `BottomStart`, `Bottom` or `BottomEnd`, set through `placement`. Centered suits most bulk actions. The corners fit a selection that lives in a sidebar or a narrow pane, where a centered bar would cover the wrong column, and every placement stays on the bottom edge."),
        ("table", "Table", "Five orders with a checkbox on each row and one in the header that selects them all. The bar is open while any are selected and shows the count, Send, Edit, a More menu and Delete, which confirms in a dialog listing the chosen orders. Closing the bar clears the selection, and this is the wiring to copy into a real list."),
    ],
    demo_source: include_str!("action_bar.rs"),
    render,
    api: &[
        (
            "ActionBar",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("close_on_escape", "bool", "true", "Escape anywhere on the page closes it."),
                ("placement", "MaybeProp<Placement>", "Bottom", "`BottomStart`, `Bottom` or `BottomEnd`."),
                ("gutter", "MaybeProp<String>", "\"16px\"", "The space between the bar and the bottom edge."),
            ],
        ),
        ("ActionBarTrigger", &[("variant", "Variant", "Outline", "The button's look."), ("class", "String", "\"\"", "Extra classes.")]),
        ("ActionBarContent", &[("class", "String", "\"\"", "Extra classes; `[--space:--spacing(3)]` sets the padding.")]),
        (
            "ActionBarValue",
            &[
                ("count", "Signal<usize>", "", "The number of items selected."),
                ("label", "Option<String>", "None", "Shown instead of the count."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("ActionBarSeparator / ActionBarBody / ActionBarClose", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, close_trigger, controlled, custom_spacing, dialog, gutter, menu, positioning, table);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ActionBar>
            <ActionBarTrigger>"Open"</ActionBarTrigger>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=3 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=DOWNLOAD /><span class="max-sm:sr-only">"Export"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=ARCHIVE /><span class="max-sm:sr-only">"Archive"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </hero>

// <close_trigger>
fn close_trigger() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <ActionBar open=open>
            <ActionBarTrigger>"Open"</ActionBarTrigger>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=3 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=DOWNLOAD /><span class="max-sm:sr-only">"Export"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=ARCHIVE /><span class="max-sm:sr-only">"Archive"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </close_trigger>

// <controlled>
fn controlled() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <ActionBar open=open>
            <Button variant=Variant::Outline on:click=move |_| open.update(|open| *open = !*open)>"Toggle"</Button>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=2 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=DOWNLOAD /><span class="max-sm:sr-only">"Export"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=ARCHIVE /><span class="max-sm:sr-only">"Archive"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </controlled>

// <custom_spacing>
fn custom_spacing() -> impl IntoView {
    view! {
        <ActionBar>
            <ActionBarTrigger>"Open"</ActionBarTrigger>
            <ActionBarContent attr:aria-label="Bulk actions" class="[--space:--spacing(3)]">
                <ActionBarValue count=2 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </custom_spacing>

// <dialog>
fn dialog() -> impl IntoView {
    view! {
        <ActionBar>
            <ActionBarTrigger>"Open"</ActionBarTrigger>
            <ActionBarContent attr:aria-label="Order bulk actions">
                <ActionBarValue count=3 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <AlertDialog>
                        <AlertDialogTrigger variant=Variant::Destructive>
                            <Icon d=TRASH />
                            <span class="max-sm:sr-only">"Delete"</span>
                        </AlertDialogTrigger>
                        <AlertDialogContent>
                            <AlertDialogHeader>
                                <AlertDialogTitle>"Delete selected orders?"</AlertDialogTitle>
                                <AlertDialogDescription>"This action cannot be undone."</AlertDialogDescription>
                            </AlertDialogHeader>
                            <AlertDialogFooter>
                                <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                                <AlertDialogAction variant=Variant::Destructive>"Delete"</AlertDialogAction>
                            </AlertDialogFooter>
                        </AlertDialogContent>
                    </AlertDialog>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </dialog>

// <gutter>
fn gutter() -> impl IntoView {
    let open = RwSignal::new(false);
    let gutter = RwSignal::new("24px".to_string());
    // The button for the gutter in use is highlighted while the bar is open.
    let button = move |value: &'static str| {
        move || {
            let variant = if open.get() && gutter.get() == value { Variant::Secondary } else { Variant::Outline };
            view! {
                <Button
                    variant=variant
                    on:click=move |_| {
                        gutter.set(value.into());
                        open.set(true);
                    }
                >
                    {format!("Gutter {value}")}
                </Button>
            }
        }
    };
    view! {
        <div class="flex flex-wrap gap-2">{button("24px")}{button("32px")}</div>
        <ActionBar open=open gutter=gutter>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=3 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=DOWNLOAD /><span class="max-sm:sr-only">"Export"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </gutter>

// <menu>
fn more_menu() -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger variant=Variant::Ghost attr:aria-label="More actions">
                <Icon d=ELLIPSIS /><span class="max-sm:sr-only">"More"</span>
            </DropdownMenuTrigger>
            <DropdownMenuContent class="w-44">
                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                <DropdownMenuItem><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                <DropdownMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</DropdownMenuItem>
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

fn menu() -> impl IntoView {
    view! {
        <ActionBar>
            <ActionBarTrigger>"Open"</ActionBarTrigger>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=4 />
                <ActionBarSeparator />
                <ActionBarBody>{more_menu()}</ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </menu>

// <positioning>
fn positioning() -> impl IntoView {
    let open = RwSignal::new(false);
    let placement = RwSignal::new(Placement::Bottom);
    let button = move |label: &'static str, at: Placement| {
        view! {
            <Button
                variant=Variant::Outline
                on:click=move |_| {
                    placement.set(at);
                    open.set(true);
                }
            >
                {label}
            </Button>
        }
    };
    view! {
        <div class="flex flex-wrap gap-4">
            {button("Bottom Start", Placement::BottomStart)}
            {button("Bottom", Placement::Bottom)}
            {button("Bottom End", Placement::BottomEnd)}
        </div>
        <ActionBar open=open placement=placement>
            <ActionBarContent attr:aria-label="Bulk actions">
                <ActionBarValue count=5 />
                <ActionBarSeparator />
                <ActionBarBody>
                    <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=DOWNLOAD /><span class="max-sm:sr-only">"Export"</span></Button>
                    <Button variant=Variant::Ghost><Icon d=ARCHIVE /><span class="max-sm:sr-only">"Archive"</span></Button>
                    <ActionBarSeparator />
                    <Button variant=Variant::Destructive><Icon d=TRASH /><span class="max-sm:sr-only">"Delete"</span></Button>
                </ActionBarBody>
                <ActionBarSeparator />
                <ActionBarClose><Icon d=X /></ActionBarClose>
            </ActionBarContent>
        </ActionBar>
    }
}
// </positioning>

// <table>
const ORDERS: [(&str, &str, &str, &str); 5] = [
    ("SO-01", "Macbook Pro 16", "progress", "245,12 $"),
    ("SO-02", "Apple Watch Series 9", "transit", "122,18 $"),
    ("SO-03", "AirPods Max", "pending", "89,50 $"),
    ("SO-04", "iPad Pro 13", "pending", "310,00 $"),
    ("SO-05", "iPhone 15 Pro Max", "transit", "156,75 $"),
];

fn status(status: &str) -> &'static str {
    match status {
        "pending" => "bg-amber-500/15 text-amber-600 dark:text-amber-400",
        "progress" => "bg-sky-500/15 text-sky-600 dark:text-sky-400",
        _ => "bg-emerald-500/15 text-emerald-600 dark:text-emerald-400",
    }
}

fn table() -> impl IntoView {
    let selected = RwSignal::new(Vec::<&'static str>::new());
    let open = RwSignal::new(false);
    // The bar is open while anything is selected, and closing it clears
    // the selection.
    Effect::new(move |_| {
        let any = selected.with(|s| !s.is_empty());
        if open.get_untracked() != any {
            open.set(any);
        }
    });
    Effect::new(move |_| {
        if !open.get() && selected.with_untracked(|s| !s.is_empty()) {
            selected.set(vec![]);
        }
    });
    let all = Signal::derive(move || selected.with(Vec::len) == ORDERS.len());
    let some = Signal::derive(move || selected.with(|s| !s.is_empty() && s.len() < ORDERS.len()));
    let pick_all = move |on: bool| selected.set(if on { ORDERS.iter().map(|o| o.0).collect() } else { vec![] });
    let delete_open = RwSignal::new(false);
    view! {
        <div class="w-full max-w-2xl overflow-x-auto rounded-[10px] border border-border">
            <ActionBar open=open>
                <table class="w-full caption-bottom text-sm">
                    <caption class="sr-only">"Orders with checkbox selection and action bar."</caption>
                    <thead>
                        <tr class="border-b border-border">
                            <th class="h-10 w-12 px-2 text-start align-middle">
                                <Checkbox label="Select all orders" checked=all indeterminate=some on_checked_change=pick_all />
                            </th>
                            <th class="h-10 px-2 text-start align-middle font-medium">"ID"</th>
                            <th class="h-10 px-2 text-start align-middle font-medium">"Name"</th>
                            <th class="h-10 px-2 text-start align-middle font-medium">"Status"</th>
                            <th class="h-10 px-2 text-start align-middle font-medium">"Amount"</th>
                        </tr>
                    </thead>
                    <tbody>
                        {ORDERS
                            .iter()
                            .map(|&(id, name, state, amount)| {
                                let on = Signal::derive(move || selected.with(|s| s.contains(&id)));
                                let toggle = move |checked: bool| {
                                    selected.update(|s| if checked { s.push(id) } else { s.retain(|x| *x != id) })
                                };
                                view! {
                                    <tr
                                        class="border-b border-border last:border-0 hover:bg-muted/50 data-[state=selected]:bg-muted"
                                        data-state=move || on.get().then_some("selected")
                                    >
                                        <td class="w-12 p-2 align-middle">
                                            <Checkbox label=format!("Select order {id}") checked=on on_checked_change=toggle />
                                        </td>
                                        <td class="p-2 align-middle font-medium">{id}</td>
                                        <td class="p-2 align-middle">{name}</td>
                                        <td class="p-2 align-middle">
                                            <span class=format!("inline-flex h-5 items-center rounded-full px-2 text-xs font-medium capitalize {}", status(state))>
                                                {state}
                                            </span>
                                        </td>
                                        <td class="p-2 align-middle">{amount}</td>
                                    </tr>
                                }
                            })
                            .collect_view()}
                    </tbody>
                </table>
                <ActionBarContent attr:aria-label="Actions for selected orders">
                    <ActionBarValue count=Signal::derive(move || selected.with(Vec::len)) />
                    <ActionBarSeparator />
                    <ActionBarBody>
                        <Button variant=Variant::Ghost><Icon d=SEND /><span class="max-sm:sr-only">"Send"</span></Button>
                        <Button variant=Variant::Ghost><Icon d=PENCIL /><span class="max-sm:sr-only">"Edit"</span></Button>
                        <DropdownMenu>
                            <DropdownMenuTrigger variant=Variant::Ghost attr:aria-label="More actions">
                                <Icon d=ELLIPSIS /><span class="max-sm:sr-only">"More"</span>
                            </DropdownMenuTrigger>
                            <DropdownMenuContent class="w-44">
                                <DropdownMenuItem><Icon d=ARCHIVE />"Archive"</DropdownMenuItem>
                                <DropdownMenuItem><Icon d=COPY />"Duplicate"</DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                        <ActionBarSeparator />
                        <AlertDialog open=delete_open>
                            <AlertDialogTrigger variant=Variant::Destructive>
                                <Icon d=TRASH />
                                <span class="max-sm:sr-only">"Delete"</span>
                            </AlertDialogTrigger>
                            <AlertDialogContent>
                                <AlertDialogHeader>
                                    <AlertDialogTitle>"Delete selected orders?"</AlertDialogTitle>
                                    <AlertDialogDescription>"This action cannot be undone."</AlertDialogDescription>
                                </AlertDialogHeader>
                                <ul>
                                    {move || {
                                        selected
                                            .get()
                                            .into_iter()
                                            .filter_map(|id| ORDERS.iter().find(|o| o.0 == id))
                                            .map(|o| view! { <li class="py-1 text-sm">{format!("{} - {}", o.0, o.1)}</li> })
                                            .collect_view()
                                    }}
                                </ul>
                                <AlertDialogFooter>
                                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                                    <AlertDialogAction variant=Variant::Destructive>"Delete"</AlertDialogAction>
                                </AlertDialogFooter>
                            </AlertDialogContent>
                        </AlertDialog>
                    </ActionBarBody>
                    <ActionBarSeparator />
                    <ActionBarClose><Icon d=X /></ActionBarClose>
                </ActionBarContent>
            </ActionBar>
        </div>
    }
}
// </table>
