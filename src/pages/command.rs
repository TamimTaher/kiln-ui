use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::command::*;
use crate::ui::icon::Icon;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "command",
    group: "Overlays",
    title: "Command",
    icon: crate::icons::NAV_COMMAND,
    summary: "A command palette: a search field that narrows a list of actions as you type, with groups, shortcut hints and a dialog.",
    intro: "Command puts a search field above a list of actions. People type a few letters, the list narrows to the rows that match, and Enter runs the highlighted one. Open it in a dialog on Cmd+K as an app-wide command palette, or keep it inline at the top of a sidebar or a menu. When the pick is a value a form keeps, such as a country or an assignee, use a Combobox. A short menu with nothing to search reads better as a Menu.",
    file: "src/ui/command.rs",
    source: include_str!("../ui/command.rs"),
    depends: &["dialog"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::command::*;

view! {
    <Command class="max-w-sm border border-border">
        <CommandInput placeholder="Type a command or search..." />
        <CommandList>
            <CommandEmpty>"No results found."</CommandEmpty>
            <CommandGroup heading="Suggestions">
                <CommandItem>"Calendar"</CommandItem>
                <CommandItem>"Search Emoji"</CommandItem>
            </CommandGroup>
            <CommandSeparator />
            <CommandGroup heading="Settings">
                <CommandItem>
                    "Profile"
                    <CommandShortcut>"⌘P"</CommandShortcut>
                </CommandItem>
            </CommandGroup>
        </CommandList>
    </Command>
}"#,
    a11y: "Focus stays in the search field while the arrow keys move a highlight through the list, and the field points at the highlighted row with `aria-activedescendant`, so a screen reader reads each row as it's reached. The field has the `combobox` role and the list is a `listbox` of options, named \"Suggestions\". CommandInput takes its accessible name from its placeholder, or \"Search\" without one. CommandDialog gives the dialog a title only screen readers hear, \"Command Palette\" unless you set `title`. The icons are decoration and are hidden from screen readers.",
    keys: &[
        ("Arrow Down", "Highlights the next item, and stays on the last one unless you add `loop` to Command."),
        ("Arrow Up", "Highlights the previous item, and stays on the first one unless you add `loop` to Command."),
        ("Alt + Arrow Down", "Highlights the first item of the next group."),
        ("Alt + Arrow Up", "Highlights the first item of the previous group."),
        ("Ctrl + N", "Highlights the next item, as Arrow Down does. Ctrl + J does the same."),
        ("Ctrl + P", "Highlights the previous item, as Arrow Up does. Ctrl + K does the same."),
        ("Home", "Highlights the first item."),
        ("End", "Highlights the last item."),
        ("Enter", "Runs the highlighted item's `on_select`."),
        ("Esc", "In CommandDialog, closes the palette."),
    ],
    demos: &[
        ("basic", "Basic", "Open the palette, filter the three commands, and choose one to see the selection. The close button and Escape dismiss the dialog."),
        ("shortcuts", "Shortcuts", "Profile, Billing and Settings, each with an icon and a CommandShortcut at the end of the row showing ⌘P, ⌘B or ⌘S. The hint is text, and nothing in this demo listens for those keys. Show hints when the actions already have shortcuts elsewhere in your app, so the palette teaches them, and bind the keys yourself."),
        ("groups", "Groups", "Suggestions and Settings sit under their own headings with a separator between them, an icon on every row and shortcut hints on the settings rows. Each section is a CommandGroup with a heading, written out by hand. Group the commands once they fall into more than one kind, such as places to go and things to do."),
        ("scrollable", "Scrollable", "Twenty-three commands in five groups. The results fit the available height and scroll independently of the search field."),
        ("palette", "Palette", "Cmd+K on a Mac or Ctrl+K elsewhere toggles the palette from anywhere on the page, and a Search button opens it for pointer and touch users. Pages and Actions are grouped, and a footer names the keys for moving, picking and closing. Picking a row writes its name under the button and closes the dialog, which is the wiring an app-wide palette needs."),
        ("rtl", "RTL", "Search the inline menu in Arabic or Hebrew. Labels and shortcut hints follow the reading direction, and Calculator stays disabled."),
    ],
    demo_source: include_str!("command.rs"),
    render,
    api: &[
        ("Command", &[("loop", "bool", "false", "The highlight wraps from the last row to the first."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "CommandDialog",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("title", "String", "\"Command Palette\"", "The dialog's title, for screen readers."),
                ("description", "String", "\"Search for a command to run...\"", "The dialog's description, for screen readers."),
                ("show_close_button", "bool", "false", "The X in the corner."),
                ("class", "String", "\"\"", "Extra classes for the window."),
            ],
        ),
        ("CommandInput", &[("placeholder", "Option<String>", "None", "Hint text, and the field's name."), ("class", "String", "\"\"", "Extra classes for the field.")]),
        ("CommandList", &[("label", "String", "\"Suggestions\"", "The list's name for screen readers."), ("class", "String", "\"\"", "Extra classes.")]),
        ("CommandGroup", &[("heading", "Option<String>", "None", "The heading over its rows."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "CommandItem",
            &[
                ("value", "Option<String>", "None", "What a search matches and `on_select` gets; its text when left out."),
                ("disabled", "bool", "false", "Shown dimmed and skipped by the highlight."),
                ("on_select", "Option<Callback<String>>", "None", "Runs on a click or Enter."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("CommandEmpty / CommandSeparator / CommandShortcut", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, basic, shortcuts, groups, scrollable, palette, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Command class="max-w-sm border border-border">
            <CommandInput placeholder="Type a command or search..." />
            <CommandList>
                <CommandEmpty>"No results found."</CommandEmpty>
                <CommandGroup heading="Suggestions">
                    <CommandItem>
                        <Icon d=CALENDAR />
                        <span>"Calendar"</span>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=SMILE />
                        <span>"Search Emoji"</span>
                    </CommandItem>
                    <CommandItem disabled=true>
                        <Icon d=CALCULATOR />
                        <span>"Calculator"</span>
                    </CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading="Settings">
                    <CommandItem>
                        <Icon d=USER />
                        <span>"Profile"</span>
                        <CommandShortcut>"⌘P"</CommandShortcut>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=CREDIT_CARD />
                        <span>"Billing"</span>
                        <CommandShortcut>"⌘B"</CommandShortcut>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=SETTINGS />
                        <span>"Settings"</span>
                        <CommandShortcut>"⌘S"</CommandShortcut>
                    </CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    let open = RwSignal::new(false);
    let selected = RwSignal::new(None::<String>);
    let select = Callback::new(move |value: String| {
        selected.set(Some(value));
        open.set(false);
    });
    view! {
        <div class="flex flex-col items-center gap-2">
            <Button variant=Variant::Outline attr:aria-haspopup="dialog" on:click=move |_| open.set(true)>"Open Menu"</Button>
            <span role="status" class="text-sm text-muted-foreground">
                {move || selected.get().map(|value| format!("Selected {value}"))}
            </span>
        </div>
        <CommandDialog open=open show_close_button=true>
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Suggestions">
                        <CommandItem on_select=select>"Calendar"</CommandItem>
                        <CommandItem on_select=select>"Search Emoji"</CommandItem>
                        <CommandItem on_select=select>"Calculator"</CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </basic>

// <shortcuts>
fn shortcuts() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Open Menu"</Button>
        <CommandDialog open=open>
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Settings">
                        <CommandItem>
                            <Icon d=USER />
                            <span>"Profile"</span>
                            <CommandShortcut>"⌘P"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=CREDIT_CARD />
                            <span>"Billing"</span>
                            <CommandShortcut>"⌘B"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=SETTINGS />
                            <span>"Settings"</span>
                            <CommandShortcut>"⌘S"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </shortcuts>

// <groups>
fn groups() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Open Menu"</Button>
        <CommandDialog open=open>
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    <CommandGroup heading="Suggestions">
                        <CommandItem>
                            <Icon d=CALENDAR />
                            <span>"Calendar"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=SMILE />
                            <span>"Search Emoji"</span>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=CALCULATOR />
                            <span>"Calculator"</span>
                        </CommandItem>
                    </CommandGroup>
                    <CommandSeparator />
                    <CommandGroup heading="Settings">
                        <CommandItem>
                            <Icon d=USER />
                            <span>"Profile"</span>
                            <CommandShortcut>"⌘P"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=CREDIT_CARD />
                            <span>"Billing"</span>
                            <CommandShortcut>"⌘B"</CommandShortcut>
                        </CommandItem>
                        <CommandItem>
                            <Icon d=SETTINGS />
                            <span>"Settings"</span>
                            <CommandShortcut>"⌘S"</CommandShortcut>
                        </CommandItem>
                    </CommandGroup>
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </groups>

// <scrollable>
fn scrollable() -> impl IntoView {
    let groups: [(&str, &[(&str, &str, &str)]); 5] = [
        ("Navigation", &[(HOUSE, "Home", "⌘H"), (INBOX, "Inbox", "⌘I"), (FILE_TEXT, "Documents", "⌘D"), (FOLDER, "Folders", "⌘F")]),
        (
            "Actions",
            &[
                (PLUS, "New File", "⌘N"),
                (FOLDER_PLUS, "New Folder", "⇧⌘N"),
                (COPY, "Copy", "⌘C"),
                (SCISSORS, "Cut", "⌘X"),
                (CLIPBOARD_PASTE, "Paste", "⌘V"),
                (TRASH, "Delete", "⌫"),
            ],
        ),
        ("View", &[(LAYOUT_GRID, "Grid View", ""), (LIST, "List View", ""), (ZOOM_IN, "Zoom In", "⌘+"), (ZOOM_OUT, "Zoom Out", "⌘-")]),
        (
            "Account",
            &[
                (USER, "Profile", "⌘P"),
                (CREDIT_CARD, "Billing", "⌘B"),
                (SETTINGS, "Settings", "⌘S"),
                (BELL, "Notifications", ""),
                (CIRCLE_HELP, "Help & Support", ""),
            ],
        ),
        ("Tools", &[(CALCULATOR, "Calculator", ""), (CALENDAR, "Calendar", ""), (IMAGE, "Image Editor", ""), (CODE, "Code Editor", "")]),
    ];
    let open = RwSignal::new(false);
    view! {
        <Button variant=Variant::Outline on:click=move |_| open.set(true)>"Open Menu"</Button>
        <CommandDialog open=open>
            <Command>
                <CommandInput placeholder="Type a command or search..." />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    {groups
                        .into_iter()
                        .enumerate()
                        .map(|(i, (heading, items))| {
                            view! {
                                {(i > 0).then(|| view! { <CommandSeparator /> })}
                                <CommandGroup heading=heading>
                                    {items
                                        .iter()
                                        .map(|&(icon, label, shortcut)| {
                                            view! {
                                                <CommandItem>
                                                    <Icon d=icon />
                                                    <span>{label}</span>
                                                    {(!shortcut.is_empty()).then(|| view! { <CommandShortcut>{shortcut}</CommandShortcut> })}
                                                </CommandItem>
                                            }
                                        })
                                        .collect_view()}
                                </CommandGroup>
                            }
                        })
                        .collect_view()}
                </CommandList>
            </Command>
        </CommandDialog>
    }
}
// </scrollable>

// <palette>
fn kbd(key: &'static str) -> impl IntoView {
    view! {
        <kbd class="pointer-events-none inline-flex h-5 min-w-5 select-none items-center justify-center rounded-[4px] bg-muted px-1 font-sans text-xs font-medium text-muted-foreground">
            {key}
        </kbd>
    }
}

fn palette() -> impl IntoView {
    let groups: [(&str, &[(&str, &str, &str)]); 2] = [
        ("Pages", &[(HOUSE, "Home", ""), (SETTINGS, "Settings", ""), (CREDIT_CARD, "Billing", ""), (USERS, "Team", "")]),
        ("Actions", &[(PLUS, "New project", "⌘N"), (USER_PLUS, "Invite", "⌘I"), (MOON, "Toggle theme", ""), (LOG_OUT, "Log out", "")]),
    ];
    let open = RwSignal::new(false);
    let selected = RwSignal::new("Nothing yet".to_string());
    // ⌘K on a Mac, Ctrl+K elsewhere, from anywhere on the page.
    let toggle = window_event_listener(leptos::ev::keydown, move |ev| {
        if !ev.is_composing() && !ev.repeat() && ev.key().eq_ignore_ascii_case("k") && (ev.meta_key() || ev.ctrl_key()) {
            ev.prevent_default();
            open.update(|open| *open = !*open);
        }
    });
    on_cleanup(move || toggle.remove());
    let pick = Callback::new(move |value: String| {
        selected.set(value);
        open.set(false);
    });
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <Button variant=Variant::Outline class="justify-between text-muted-foreground" on:click=move |_| open.set(true)>
                <span class="flex items-center gap-2">
                    <Icon d=SEARCH />
                    "Search…"
                </span>
                {kbd("⌘K")}
            </Button>
            <p aria-live="polite" class="text-sm text-muted-foreground">
                "Selected: "
                <span class="font-medium text-foreground">{selected}</span>
            </p>
        </div>
        <CommandDialog open=open>
            <Command>
                <CommandInput placeholder="Search pages and actions…" />
                <CommandList>
                    <CommandEmpty>"No results found."</CommandEmpty>
                    {groups
                        .into_iter()
                        .enumerate()
                        .map(|(i, (heading, items))| {
                            view! {
                                {(i > 0).then(|| view! { <CommandSeparator /> })}
                                <CommandGroup heading=heading>
                                    {items
                                        .iter()
                                        .map(|&(icon, label, shortcut)| {
                                            view! {
                                                <CommandItem value=label on_select=pick>
                                                    <Icon d=icon />
                                                    <span>{label}</span>
                                                    {(!shortcut.is_empty()).then(|| view! { <CommandShortcut>{shortcut}</CommandShortcut> })}
                                                </CommandItem>
                                            }
                                        })
                                        .collect_view()}
                                </CommandGroup>
                            }
                        })
                        .collect_view()}
                </CommandList>
                <div class="-mx-1 -mb-1 mt-1 flex shrink-0 flex-wrap items-center justify-between gap-2 border-t border-border bg-muted/50 px-4 py-3 text-xs text-muted-foreground">
                    <span class="flex items-center gap-2">
                        <span class="inline-flex items-center gap-1">{kbd("↑")}{kbd("↓")}</span>
                        "Navigate"
                    </span>
                    <span class="flex items-center gap-2">{kbd("↵")}"Select"</span>
                    <span class="flex items-center gap-2">{kbd("Esc")}"Close"</span>
                </div>
            </Command>
        </CommandDialog>
    }
}
// </palette>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <Command class="max-w-sm border border-border" attr:dir="rtl" attr:lang=lang.code()>
            <CommandInput placeholder=lang.text("اكتب أمرًا أو ابحث…", "הקלידו פקודה או חפשו…") />
            <CommandList>
                <CommandEmpty>{lang.text("لا توجد نتائج.", "אין תוצאות.")}</CommandEmpty>
                <CommandGroup heading=lang.text("اقتراحات", "הצעות")>
                    <CommandItem>
                        <Icon d=CALENDAR />
                        <span>{lang.text("التقويم", "לוח שנה")}</span>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=SMILE />
                        <span>{lang.text("البحث عن الرموز التعبيرية", "חיפוש אימוג׳י")}</span>
                    </CommandItem>
                    <CommandItem disabled=true>
                        <Icon d=CALCULATOR />
                        <span>{lang.text("الآلة الحاسبة", "מחשבון")}</span>
                    </CommandItem>
                </CommandGroup>
                <CommandSeparator />
                <CommandGroup heading=lang.text("الإعدادات", "הגדרות")>
                    <CommandItem>
                        <Icon d=USER />
                        <span>{lang.text("الملف الشخصي", "פרופיל")}</span>
                        <CommandShortcut><bdi dir="ltr">"⌘P"</bdi></CommandShortcut>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=CREDIT_CARD />
                        <span>{lang.text("الفوترة", "חיוב")}</span>
                        <CommandShortcut><bdi dir="ltr">"⌘B"</bdi></CommandShortcut>
                    </CommandItem>
                    <CommandItem>
                        <Icon d=SETTINGS />
                        <span>{lang.text("الإعدادات", "הגדרות")}</span>
                        <CommandShortcut><bdi dir="ltr">"⌘S"</bdi></CommandShortcut>
                    </CommandItem>
                </CommandGroup>
            </CommandList>
        </Command>
    }
}
// </rtl>
