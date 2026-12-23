use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::context_menu::*;
use crate::ui::popover::Side;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "context-menu",
    group: "Menus",
    title: "Context Menu",
    icon: crate::icons::NAV_CONTEXT_MENU,
    summary: "Right-click or long-press an area to open its actions at the pointer, with submenus, checkboxes and radio items.",
    intro: "A context menu opens at the pointer when someone right-clicks an area, or holds a finger on it on a touch screen, and lists the actions for whatever is under it: a file in a grid, a row in a table, a shape on a canvas. Inside that area it takes the place of the browser's own menu. Nothing on screen says the menu is there, so put the same actions on a visible button too, usually a Dropdown Menu. An app's main commands belong in a Menubar.",
    file: "src/ui/context_menu.rs",
    source: include_str!("../ui/context_menu.rs"),
    depends: &["dropdown-menu"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::context_menu::*;

view! {
    <ContextMenu>
        <ContextMenuTrigger attr:tabindex="0" class="flex h-16 w-full max-w-xs items-center justify-center rounded-xl border border-dashed">
            "Right click here"
        </ContextMenuTrigger>
        <ContextMenuContent class="w-48">
            <ContextMenuItem>"Back"<ContextMenuShortcut>"⌘["</ContextMenuShortcut></ContextMenuItem>
            <ContextMenuItem disabled=true>"Forward"</ContextMenuItem>
            <ContextMenuItem>"Reload"</ContextMenuItem>
        </ContextMenuContent>
    </ContextMenu>
}"#,
    a11y: "The menu has `role=\"menu\"` and checkbox and radio rows report `aria-checked`. Focus moves into the menu when it opens, and typing a letter jumps to the next item that starts with it. Add `attr:tabindex=\"0\"` to make a standalone trigger focusable, or put a focusable element inside the trigger area. Shift+F10 and the Menu key open the menu on its first enabled item. Put the same actions on a visible button as well.",
    keys: &[
        ("Shift+F10", "When focus is on the trigger or inside it, opens the menu, as the Menu key does."),
        ("Space", "On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open. On a submenu trigger, opens the submenu."),
        ("Enter", "On an item, chooses it and closes the menu, while a checkbox or radio item toggles and the menu stays open. On a submenu trigger, opens the submenu."),
        ("ArrowDown", "Moves focus to the next item, and from the last one back to the first."),
        ("ArrowUp", "Moves focus to the previous item, and from the first one to the last."),
        ("ArrowRight", "On a submenu trigger, opens the submenu and moves focus into it. In right-to-left text, closes the submenu instead."),
        ("ArrowLeft", "In a submenu, closes it and moves focus back to its trigger. In right-to-left text, opens a submenu instead."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
        ("Esc", "Closes the menu, or only the submenu that has focus. A submenu returns focus to its trigger, and the whole menu to where focus was before it opened."),
    ],
    demos: &[
        ("animated", "Animated", "The menu grows from the pointer. Right-click or focus the area and press Shift+F10. Import `overlay_motion.css` when using the variant in your app."),
        ("basic", "Basic", "Back, Forward and Reload in one short list, with `disabled` on Forward so it stays in view but can't be chosen. Start from this for a handful of actions on one object, such as a page or a file, where the whole list reads at a glance. Add groups and separators once it grows."),
        ("file_list", "File list", "Four files, each row its own ContextMenu with the row inside ContextMenuTrigger, so Star and Delete act on the file that was right-clicked and nothing has to be read back from the click. Each row also has a `tabindex` of 0, so Shift+F10 opens its menu from the keyboard. Reach for this shape in a file grid, a table or a list of messages."),
        ("submenu", "Submenu", "Copy and Cut sit at the top, and More Tools opens a second panel with Save Page, Create Shortcut and Name Window, then Developer Tools and a destructive Delete. Move the actions people reach for less often into a submenu so the first list stays short. Hovering More Tools opens it, and so do ArrowRight and Enter."),
        ("shortcuts", "Shortcuts", "Back, Forward and Reload end in ⌘[, ⌘] and ⌘R, and Save and Save As below a separator end in ⌘S and ⇧⌘S. `ContextMenuShortcut` is a styled span that prints the hint and listens for nothing. Bind the keys yourself at the page level, where they work without opening the menu, and show a hint only for a shortcut that exists."),
        ("groups", "Groups", "File and Edit are labeled groups, Cut, Copy and Paste follow in a group with no label, and Delete sits alone at the end, each row with its shortcut. A `ContextMenuGroupLabel` names a section and can't be chosen, while a `ContextMenuSeparator` divides groups that need no name. Group a menu once it holds more than one kind of action."),
        ("icons", "Icons", "Copy, Cut and Paste each start with an icon, and Delete has a trash can below a separator. Icons are hidden from screen readers, since the label already names the action. Icons pay off on familiar commands that people open the menu for again and again, and add little beside a label nobody would recognize from a picture."),
        ("checkboxes", "Checkboxes", "Show Bookmarks Bar, Show Full URLs and Show Developer Tools are three `ContextMenuCheckboxItem` rows, each with `checked` held in a signal outside the menu, so the marks are still right the next time it opens. The menu stays open while people toggle them, so several settings can change in one visit."),
        ("radio", "Radio", "People offers Pedro Duarte and Colm Tuite, and Theme offers Light, Dark and System, each in its own `ContextMenuRadioGroup` with its value in a signal, so choosing a person leaves the theme alone. The menu stays open after a choice, so people can set both. Use radio rows for a mode with exactly one answer."),
        ("destructive", "Destructive", "Edit and Share come first with their icons, then Delete below a separator with `variant` set to `Destructive`, which colors the row as a warning. The variant changes the color and nothing else, so it asks for no confirmation. When the action can't be undone, open an Alert Dialog from the item, and keep the dangerous row last."),
        ("sides", "Sides", "Four dashed areas open the same menu above, to the right of, below or to the left of the pointer. The menu flips to the other side when that gives it more room, and shifts along the edge to keep every row reachable."),
        ("rtl", "RTL", "Arabic or Hebrew labels on two submenus, two view checkboxes and a people radio group, with `dir` set to `rtl` around the area. The menu takes the direction from the page, so it and its submenus open to the left, ArrowLeft opens them, and the text and chevrons turn around. Use it on Arabic or Hebrew pages."),
    ],
    demo_source: include_str!("context_menu.rs"),
    render,
    api: &[
        ("ContextMenu", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        ("ContextMenuTrigger", &[("class", "String", "\"\"", "Classes for the area. It is `relative`, for the point the menu opens at.")]),
        (
            "ContextMenuContent",
            &[
                ("side", "Side", "InlineEnd", "Which side of the pointer it opens on. It flips when there is no room."),
                ("align", "Align", "Align::Start", "Which edge lines up with the pointer."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        (
            "ContextMenuItem",
            &[
                ("variant", "ItemVariant", "Default", "`Destructive` colors the row as a warning."),
                ("disabled", "bool", "false", "Shown dimmed; it can't be chosen."),
                ("inset", "bool", "false", "Indents the label."),
            ],
        ),
        (
            "ContextMenuCheckboxItem",
            &[
                ("checked", "Option<RwSignal<bool>>", "None", "Whether it is checked, when you keep that."),
                ("default_checked", "bool", "false", "Whether it starts checked."),
            ],
        ),
        ("ContextMenuRadioGroup", &[("value", "RwSignal<String>", "required", "The chosen row's value.")]),
        ("ContextMenuRadioItem", &[("value", "String", "required", "What the group's `value` becomes when it is chosen.")]),
        ("ContextMenuGroupLabel", &[("inset", "bool", "false", "Indents the label.")]),
        ("ContextMenuSubContent", &[("side", "Side", "InlineEnd", "Which side of its row the submenu opens on."), ("align", "Align", "Start", "Which edges of the submenu and its row line up.")]),
    ],
};

demos!(hero, animated, basic, file_list, submenu, shortcuts, groups, icons, checkboxes, radio, destructive, sides, rtl);

// <hero>
fn hero() -> impl IntoView {
    let people = RwSignal::new("pedro".to_string());
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent class="w-48">
                <ContextMenuGroup>
                    <ContextMenuItem>"Back"<ContextMenuShortcut>"⌘["</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem disabled=true>"Forward"<ContextMenuShortcut>"⌘]"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Reload"<ContextMenuShortcut>"⌘R"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuSub>
                        <ContextMenuSubTrigger>"More Tools"</ContextMenuSubTrigger>
                        <ContextMenuSubContent class="w-44">
                            <ContextMenuGroup>
                                <ContextMenuItem>"Save Page..."</ContextMenuItem>
                                <ContextMenuItem>"Create Shortcut..."</ContextMenuItem>
                                <ContextMenuItem>"Name Window..."</ContextMenuItem>
                            </ContextMenuGroup>
                            <ContextMenuSeparator />
                            <ContextMenuItem>"Developer Tools"</ContextMenuItem>
                            <ContextMenuSeparator />
                            <ContextMenuItem variant=ItemVariant::Destructive>"Delete"</ContextMenuItem>
                        </ContextMenuSubContent>
                    </ContextMenuSub>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuCheckboxItem default_checked=true>"Show Bookmarks"</ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem>"Show Full URLs"</ContextMenuCheckboxItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuRadioGroup value=people>
                        <ContextMenuGroupLabel>"People"</ContextMenuGroupLabel>
                        <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                        <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                    </ContextMenuRadioGroup>
                </ContextMenuGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let animation = RwSignal::new(MenuCheckAnimation::Draw);
    let density = RwSignal::new("comfortable".to_string());
    view! {
        <div class="flex max-w-full flex-col items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <label for="context-menu-check-animation" class="text-sm font-medium">"Check animation"</label>
                <Select id="context-menu-check-animation" label="Check animation" class="min-w-20"
                    on_change=move |value: String| animation.set(if value == "pop" { MenuCheckAnimation::Pop } else { MenuCheckAnimation::Draw })>
                    <option value="draw">"Draw"</option>
                    <option value="pop">"Pop"</option>
                </Select>
            </div>
            <ContextMenu animated=true check_animation=animation>
            <ContextMenuTrigger class="grid min-h-28 w-56 place-items-center rounded-lg border border-dashed px-4 text-center text-sm">
                <button type="button" class="focus-visible:ring-2 focus-visible:ring-ring">"Right-click for note actions"</button>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuItem>"Copy note"</ContextMenuItem>
                <ContextMenuItem>"Duplicate note"</ContextMenuItem>
                <ContextMenuCheckboxItem>"Pin note"</ContextMenuCheckboxItem>
                <ContextMenuSeparator />
                <ContextMenuRadioGroup value=density>
                    <ContextMenuRadioItem value="comfortable">"Comfortable"</ContextMenuRadioItem>
                    <ContextMenuRadioItem value="compact">"Compact"</ContextMenuRadioItem>
                </ContextMenuRadioGroup>
            </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
// </animated>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuItem>"Back"</ContextMenuItem>
                    <ContextMenuItem disabled=true>"Forward"</ContextMenuItem>
                    <ContextMenuItem>"Reload"</ContextMenuItem>
                </ContextMenuGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </basic>

// <file_list>
const FILES: [(&str, &str, &str); 4] = [
    ("report", "Quarterly report.pdf", "2.4 MB"),
    ("budget", "Budget 2026.xlsx", "860 KB"),
    ("notes", "Meeting notes.md", "12 KB"),
    ("logo", "Logo.svg", "4 KB"),
];

fn file_list() -> impl IntoView {
    let files = RwSignal::new(FILES.to_vec());
    let starred = RwSignal::new(vec!["budget"]);
    let toggle_star = move |id: &'static str| {
        starred.update(|s| match s.iter().position(|x| *x == id) {
            Some(i) => {
                s.remove(i);
            }
            None => s.push(id),
        })
    };
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <p class="text-sm text-muted-foreground">
                <span class="hidden pointer-fine:inline">"Right click a file"</span>
                <span class="hidden pointer-coarse:inline">"Long press a file"</span>
            </p>
            <ul class="divide-y divide-border overflow-hidden rounded-lg border border-border">
                <For each=move || files.get() key=|file| file.0 let:file>
                    {
                        let (id, name, size) = file;
                        let is_starred = move || starred.with(|s| s.contains(&id));
                        view! {
                            <li>
                                <ContextMenu>
                                    // A tab stop, so Shift+F10 or the Menu key opens the menu on a focused row.
                                    <ContextMenuTrigger
                                        class="flex w-full items-center gap-3 px-3 py-2 text-sm outline-hidden hover:bg-muted focus-visible:bg-muted data-popup-open:bg-muted [&_svg]:size-4"
                                        attr:tabindex="0"
                                    >
                                        <span class="flex text-muted-foreground"><Icon d=FILE_TEXT /></span>
                                        <span class="flex-1 truncate">{name}</span>
                                        <Show when=is_starred>
                                            <span role="img" aria-label="Starred" class="flex fill-current"><Icon d=STAR /></span>
                                        </Show>
                                        <span class="text-xs text-muted-foreground">{size}</span>
                                    </ContextMenuTrigger>
                                    <ContextMenuContent>
                                        <ContextMenuItem on:click=move |_| toggle_star(id)>
                                            {move || if is_starred() {
                                                view! { <Icon d=STAR_OFF />"Remove star" }.into_any()
                                            } else {
                                                view! { <Icon d=STAR />"Star" }.into_any()
                                            }}
                                        </ContextMenuItem>
                                        <ContextMenuSeparator />
                                        <ContextMenuItem
                                            variant=ItemVariant::Destructive
                                            on:click=move |_| files.update(|f| f.retain(|file| file.0 != id))
                                        >
                                            <Icon d=TRASH />"Delete"
                                        </ContextMenuItem>
                                    </ContextMenuContent>
                                </ContextMenu>
                            </li>
                        }
                    }
                </For>
                <Show when=move || files.with(Vec::is_empty)>
                    <li class="flex flex-col items-center gap-2 px-3 py-6 text-sm text-muted-foreground">
                        "No files left"
                        <Button size=Size::Sm on:click=move |_| files.set(FILES.to_vec())>"Restore files"</Button>
                    </li>
                </Show>
            </ul>
        </div>
    }
}
// </file_list>

// <submenu>
fn submenu() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuItem>"Copy"<ContextMenuShortcut>"⌘C"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Cut"<ContextMenuShortcut>"⌘X"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSub>
                    <ContextMenuSubTrigger>"More Tools"</ContextMenuSubTrigger>
                    <ContextMenuSubContent>
                        <ContextMenuGroup>
                            <ContextMenuItem>"Save Page..."</ContextMenuItem>
                            <ContextMenuItem>"Create Shortcut..."</ContextMenuItem>
                            <ContextMenuItem>"Name Window..."</ContextMenuItem>
                        </ContextMenuGroup>
                        <ContextMenuSeparator />
                        <ContextMenuItem>"Developer Tools"</ContextMenuItem>
                        <ContextMenuSeparator />
                        <ContextMenuItem variant=ItemVariant::Destructive>"Delete"</ContextMenuItem>
                    </ContextMenuSubContent>
                </ContextMenuSub>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </submenu>

// <shortcuts>
fn shortcuts() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuItem>"Back"<ContextMenuShortcut>"⌘["</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem disabled=true>"Forward"<ContextMenuShortcut>"⌘]"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Reload"<ContextMenuShortcut>"⌘R"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuItem>"Save"<ContextMenuShortcut>"⌘S"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Save As..."<ContextMenuShortcut>"⇧⌘S"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </shortcuts>

// <groups>
fn groups() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuGroupLabel>"File"</ContextMenuGroupLabel>
                    <ContextMenuItem>"New File"<ContextMenuShortcut>"⌘N"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Open File"<ContextMenuShortcut>"⌘O"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Save"<ContextMenuShortcut>"⌘S"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuGroupLabel>"Edit"</ContextMenuGroupLabel>
                    <ContextMenuItem>"Undo"<ContextMenuShortcut>"⌘Z"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Redo"<ContextMenuShortcut>"⇧⌘Z"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuItem>"Cut"<ContextMenuShortcut>"⌘X"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Copy"<ContextMenuShortcut>"⌘C"</ContextMenuShortcut></ContextMenuItem>
                    <ContextMenuItem>"Paste"<ContextMenuShortcut>"⌘V"</ContextMenuShortcut></ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive>"Delete"<ContextMenuShortcut>"⌫"</ContextMenuShortcut></ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </groups>

// <icons>
fn icons() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuItem><Icon d=COPY />"Copy"</ContextMenuItem>
                    <ContextMenuItem><Icon d=SCISSORS />"Cut"</ContextMenuItem>
                    <ContextMenuItem><Icon d=CLIPBOARD_PASTE />"Paste"</ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </icons>

// <checkboxes>
fn checkboxes() -> impl IntoView {
    let bookmarks_bar = RwSignal::new(true);
    let full_urls = RwSignal::new(false);
    let developer_tools = RwSignal::new(true);
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuCheckboxItem checked=bookmarks_bar>"Show Bookmarks Bar"</ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem checked=full_urls>"Show Full URLs"</ContextMenuCheckboxItem>
                    <ContextMenuCheckboxItem checked=developer_tools>"Show Developer Tools"</ContextMenuCheckboxItem>
                </ContextMenuGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </checkboxes>

// <radio>
fn radio() -> impl IntoView {
    let user = RwSignal::new("pedro".to_string());
    let theme = RwSignal::new("light".to_string());
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuGroupLabel>"People"</ContextMenuGroupLabel>
                    <ContextMenuRadioGroup value=user>
                        <ContextMenuRadioItem value="pedro">"Pedro Duarte"</ContextMenuRadioItem>
                        <ContextMenuRadioItem value="colm">"Colm Tuite"</ContextMenuRadioItem>
                    </ContextMenuRadioGroup>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuGroup>
                    <ContextMenuGroupLabel>"Theme"</ContextMenuGroupLabel>
                    <ContextMenuRadioGroup value=theme>
                        <ContextMenuRadioItem value="light">"Light"</ContextMenuRadioItem>
                        <ContextMenuRadioItem value="dark">"Dark"</ContextMenuRadioItem>
                        <ContextMenuRadioItem value="system">"System"</ContextMenuRadioItem>
                    </ContextMenuRadioGroup>
                </ContextMenuGroup>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </radio>

// <destructive>
fn destructive() -> impl IntoView {
    view! {
        <ContextMenu>
            <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                <span class="hidden pointer-fine:inline-block">"Right click here"</span>
                <span class="hidden pointer-coarse:inline-block">"Long press here"</span>
            </ContextMenuTrigger>
            <ContextMenuContent>
                <ContextMenuGroup>
                    <ContextMenuItem><Icon d=PENCIL />"Edit"</ContextMenuItem>
                    <ContextMenuItem><Icon d=SHARE />"Share"</ContextMenuItem>
                </ContextMenuGroup>
                <ContextMenuSeparator />
                <ContextMenuItem variant=ItemVariant::Destructive><Icon d=TRASH />"Delete"</ContextMenuItem>
            </ContextMenuContent>
        </ContextMenu>
    }
}
// </destructive>

// <sides>
fn sides() -> impl IntoView {
    let sides = [(Side::Top, "top"), (Side::Right, "right"), (Side::Bottom, "bottom"), (Side::Left, "left")];
    view! {
        <div class="grid w-full max-w-sm gap-4 @min-[18rem]:grid-cols-2">
            {sides
                .map(|(side, name)| {
                    view! {
                        <ContextMenu>
                            <ContextMenuTrigger attr:tabindex="0" class="flex min-h-20 w-full items-center justify-center rounded-xl border border-dashed border-border px-3 text-center text-sm">
                                <span class="hidden pointer-fine:inline-block">{format!("Right click ({name})")}</span>
                                <span class="hidden pointer-coarse:inline-block">{format!("Long press ({name})")}</span>
                            </ContextMenuTrigger>
                            <ContextMenuContent side=side>
                                <ContextMenuItem>"Back"</ContextMenuItem>
                                <ContextMenuItem>"Forward"</ContextMenuItem>
                                <ContextMenuItem>"Reload"</ContextMenuItem>
                            </ContextMenuContent>
                        </ContextMenu>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sides>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let people = RwSignal::new("pedro".to_string());
    let bookmarks = RwSignal::new(true);
    let full_urls = RwSignal::new(false);
    view! {
        <div dir="rtl" lang=lang.code() class="w-full">
            <ContextMenu>
                <ContextMenuTrigger attr:tabindex="0" class="mx-auto flex min-h-24 w-full max-w-xs items-center justify-center rounded-xl border border-dashed border-border px-4 text-center text-sm">
                    <span class="hidden pointer-fine:inline-block">{lang.text("انقر بزر الماوس الأيمن هنا", "לחצו כאן בלחצן הימני")}</span>
                    <span class="hidden pointer-coarse:inline-block">{lang.text("اضغط مطولاً هنا", "לחצו כאן לחיצה ארוכה")}</span>
                </ContextMenuTrigger>
                <ContextMenuContent class="w-48">
                    <ContextMenuGroup>
                        <ContextMenuSub>
                            <ContextMenuSubTrigger>{lang.text("التنقل", "ניווט")}</ContextMenuSubTrigger>
                            <ContextMenuSubContent class="w-44">
                                <ContextMenuItem><Icon d=ARROW_RIGHT />{lang.text("رجوع", "חזרה")}<ContextMenuShortcut><bdi dir="ltr">"⌘["</bdi></ContextMenuShortcut></ContextMenuItem>
                                <ContextMenuItem disabled=true><Icon d=ARROW_LEFT />{lang.text("تقدم", "קדימה")}<ContextMenuShortcut><bdi dir="ltr">"⌘]"</bdi></ContextMenuShortcut></ContextMenuItem>
                                <ContextMenuItem><Icon d=ROTATE_CW />{lang.text("إعادة تحميل", "טעינה מחדש")}<ContextMenuShortcut><bdi dir="ltr">"⌘R"</bdi></ContextMenuShortcut></ContextMenuItem>
                            </ContextMenuSubContent>
                        </ContextMenuSub>
                        <ContextMenuSub>
                            <ContextMenuSubTrigger>{lang.text("المزيد من الأدوات", "כלים נוספים")}</ContextMenuSubTrigger>
                            <ContextMenuSubContent class="w-44">
                                <ContextMenuGroup>
                                    <ContextMenuItem>{lang.text("حفظ الصفحة...", "שמירת הדף…")}</ContextMenuItem>
                                    <ContextMenuItem>{lang.text("إنشاء اختصار...", "יצירת קיצור דרך…")}</ContextMenuItem>
                                    <ContextMenuItem>{lang.text("تسمية النافذة...", "מתן שם לחלון…")}</ContextMenuItem>
                                </ContextMenuGroup>
                                <ContextMenuSeparator />
                                <ContextMenuItem>{lang.text("أدوات المطور", "כלי פיתוח")}</ContextMenuItem>
                                <ContextMenuSeparator />
                                <ContextMenuItem variant=ItemVariant::Destructive>{lang.text("حذف", "מחיקה")}</ContextMenuItem>
                            </ContextMenuSubContent>
                        </ContextMenuSub>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuCheckboxItem checked=bookmarks>{lang.text("إظهار الإشارات المرجعية", "הצגת סימניות")}</ContextMenuCheckboxItem>
                        <ContextMenuCheckboxItem checked=full_urls>{lang.text("إظهار عناوين الروابط كاملة", "הצגת כתובות קישור מלאות")}</ContextMenuCheckboxItem>
                    </ContextMenuGroup>
                    <ContextMenuSeparator />
                    <ContextMenuGroup>
                        <ContextMenuRadioGroup value=people>
                            <ContextMenuGroupLabel>{lang.text("الأشخاص", "אנשים")}</ContextMenuGroupLabel>
                            <ContextMenuRadioItem value="pedro"><bdi>"Pedro Duarte"</bdi></ContextMenuRadioItem>
                            <ContextMenuRadioItem value="colm"><bdi>"Colm Tuite"</bdi></ContextMenuRadioItem>
                        </ContextMenuRadioGroup>
                    </ContextMenuGroup>
                </ContextMenuContent>
            </ContextMenu>
        </div>
    }
}
// </rtl>
