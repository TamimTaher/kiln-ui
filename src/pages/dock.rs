use crate::icons::*;
use crate::site::Doc;
use crate::ui::dock::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dock",
    group: "Navigation",
    title: "Dock",
    icon: crate::icons::NAV_DOCK,
    summary: "A macOS-style dock: icons that grow as the pointer nears, with hover labels, open-app dots and arrow-key focus.",
    intro: "Dock is a row of icons on a shelf that grow as the pointer passes over them and spread apart to make room, the way the macOS dock does. Reach for it when a handful of apps, tools or pages are known by their icons, and a name over the one under the pointer is enough. When the labels should stay in view and the bar marks the section you're in, use Menu Dock instead.",
    file: "src/ui/dock.rs",
    source: include_str!("../ui/dock.rs"),
    depends: &["popover"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::dock::*;

view! {
    <Dock>
        <DockItem>
            <DockLabel>"Home"</DockLabel>
            <DockIcon><Icon d=HOUSE /></DockIcon>
        </DockItem>
    </Dock>
}"#,
    a11y: "Dock is a toolbar named Dock, which `label` replaces, with a single tab stop: Tab lands on the item focused last, and the arrow keys, Home and End move between items, skipping disabled ones. DockIcon is hidden from screen readers, so the DockLabel inside each DockItem is that item's name even while it's invisible, and an item without one needs an `attr:aria-label`. The dot from `active` is only drawn, so pair it with `aria-pressed` or `aria-current`.",
    keys: &[
        ("Tab", "Moves focus into the dock, onto the item that had focus last or the first one, and from there out of the dock."),
        ("Shift+Tab", "Moves focus out of the dock to the previous focusable element."),
        ("ArrowRight", "Moves focus to the next item, and from the last one back to the first. In a right-to-left layout, moves to the previous item."),
        ("ArrowLeft", "Moves focus to the previous item, and from the first one to the last. In a right-to-left layout, moves to the next item."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
        ("Enter", "Activates the focused item, whether it is a button or a link."),
        ("Space", "Activates the focused item when it is a button. A link ignores it."),
    ],
    demos: &[
        ("mac_desktop", "Mac desktop", "Eight apps over a wallpaper, with Finder and Safari starting open. A click toggles an app: `active` draws the dot under it, `aria-pressed` tells a screen reader the same, and `bounce` makes the icon hop. A DockSeparator sets the Trash apart as on a Mac, and each tile's color comes from a class on its DockIcon."),
        ("magnification", "Magnification", "Two docks of the same six icons at a 40 pixel resting size. The subtle one grows an icon to 52 pixels and reaches 100 pixels from the pointer, while the strong one grows to 96 and reaches 220, lifting several icons at once. Tune `magnification` for the icon under the pointer and `distance` for how many neighbors rise with it."),
        ("links", "Links", "A personal site's pages as a dock, with Writing as the current page and an RSS feed after a separator. Each DockItem with an `href` renders an `<a>`, and the current one gets `active` for the dot and `aria-current` for screen readers. Use links for items that open a page, and leave items as buttons when they run an action."),
        ("avatars", "Avatars", "Six teammates as round profile photos, with a dot under the three who are online and the word online in their labels. The photo fills a DockIcon given `rounded-full`, and since that wrapper is hidden from screen readers, the label is the only name each person has. The photos load from github.com."),
    ],
    demo_source: include_str!("dock.rs"),
    render,
    api: &[
        (
            "Dock",
            &[
                ("distance", "f64", "140.0", "How far from the pointer icons still grow, in pixels."),
                ("magnification", "f64", "80.0", "An icon's size right under the pointer, in pixels."),
                ("size", "f64", "48.0", "Each icon's size at rest, in pixels."),
                ("label", "String", "\"Dock\"", "The toolbar's name."),
            ],
        ),
        (
            "DockItem",
            &[
                ("active", "MaybeProp<bool>", "false", "Draws the dot under the icon."),
                ("bounce", "bool", "false", "The icon hops when clicked."),
                ("href", "Option<String>", "None", "Makes it a link."),
            ],
        ),
        ("DockIcon / DockLabel / DockSeparator", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, mac_desktop, magnification, links, avatars);

// <hero>
fn hero() -> impl IntoView {
    let items = [(HOUSE, "Home"), (MESSAGE_SQUARE, "Messages"), (USER, "Profile"), (BELL, "Notifications"), (SETTINGS, "Settings")];
    view! {
        <div class="flex h-56 w-full items-end justify-center pb-4">
            <Dock>
                {items
                    .map(|(icon, label)| {
                        view! {
                            <DockItem>
                                <DockLabel>{label}</DockLabel>
                                <DockIcon class="text-muted-foreground group-hover/dock-item:text-foreground"><Icon d=icon /></DockIcon>
                            </DockItem>
                        }
                    })
                    .collect_view()}
            </Dock>
        </div>
    }
}
// </hero>

// <mac_desktop>
fn mac_desktop() -> impl IntoView {
    const TILE: &str = "border border-border bg-card shadow-sm";
    let apps = [
        (FOLDER, "finder", "Finder", "bg-primary text-primary-foreground shadow-sm"),
        (COMPASS, "safari", "Safari", TILE),
        (MAIL, "mail", "Mail", TILE),
        (MESSAGE_CIRCLE, "messages", "Messages", TILE),
        (IMAGE, "photos", "Photos", TILE),
        (MUSIC, "music", "Music", TILE),
        (NOTEBOOK_PEN, "notes", "Notes", TILE),
        (TERMINAL, "terminal", "Terminal", "bg-foreground text-background shadow-sm"),
    ];
    let open = RwSignal::new(vec!["finder", "safari"]);
    view! {
        <div class="relative flex h-64 w-full items-end justify-center overflow-hidden rounded-xl bg-linear-to-br from-indigo-500 via-purple-500 to-pink-400 pb-3">
            <Dock label="Applications" magnification=64.0 size=40.0>
                {apps
                    .map(|(icon, id, name, tile)| {
                        let on = Signal::derive(move || open.with(|o| o.contains(&id)));
                        view! {
                            <DockItem
                                active=on
                                bounce=true
                                attr:aria-pressed=move || on.get().to_string()
                                on:click=move |_| open.update(|o| if o.contains(&id) { o.retain(|x| *x != id) } else { o.push(id) })
                            >
                                <DockLabel>{name}</DockLabel>
                                <DockIcon class=tile><Icon d=icon /></DockIcon>
                            </DockItem>
                        }
                    })
                    .collect_view()}
                <DockSeparator />
                <DockItem>
                    <DockLabel>"Trash"</DockLabel>
                    <DockIcon class=TILE><Icon d=TRASH /></DockIcon>
                </DockItem>
            </Dock>
        </div>
    }
}
// </mac_desktop>

// <magnification>
fn magnification() -> impl IntoView {
    let items = [(BOOK_OPEN, "Books"), (CAMERA, "Camera"), (CLOUD, "Weather"), (HEADPHONES, "Podcasts"), (MAP, "Maps"), (SHOPPING_BAG, "Store")];
    let lenses = [(100.0, "Subtle", 52.0), (220.0, "Strong", 96.0)];
    view! {
        <div class="flex w-full flex-col items-center gap-2">
            {lenses
                .map(|(distance, label, magnification)| {
                    view! {
                        <div class="flex h-40 w-full flex-col items-center justify-end gap-3">
                            <Dock label=format!("{label} magnification") distance=distance magnification=magnification size=40.0>
                                {items
                                    .map(|(icon, name)| {
                                        view! {
                                            <DockItem>
                                                <DockLabel>{name}</DockLabel>
                                                <DockIcon class="border border-border bg-muted"><Icon d=icon /></DockIcon>
                                            </DockItem>
                                        }
                                    })
                                    .collect_view()}
                            </Dock>
                            <p class="text-xs text-muted-foreground">{format!("{label}: {magnification}px within {distance}px")}</p>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </magnification>

// <links>
fn links() -> impl IntoView {
    let pages = [("#home", HOUSE, "Home"), ("#writing", NEWSPAPER, "Writing"), ("#projects", FOLDER_GIT, "Projects"), ("#contact", MAIL, "Contact")];
    let current = "#writing";
    view! {
        <div class="flex h-56 w-full items-end justify-center pb-4">
            <Dock label="Site">
                {pages
                    .map(|(href, icon, label)| {
                        let here = href == current;
                        view! {
                            <DockItem href=href active=here attr:aria-current=here.then_some("page")>
                                <DockLabel>{label}</DockLabel>
                                <DockIcon class="text-muted-foreground group-hover/dock-item:text-foreground group-data-active/dock-item:text-foreground">
                                    <Icon d=icon />
                                </DockIcon>
                            </DockItem>
                        }
                    })
                    .collect_view()}
                <DockSeparator />
                <DockItem href="#feed">
                    <DockLabel>"RSS feed"</DockLabel>
                    <DockIcon class="text-muted-foreground group-hover/dock-item:text-foreground"><Icon d=RSS /></DockIcon>
                </DockItem>
            </Dock>
        </div>
    }
}
// </links>

// <avatars>
fn avatars() -> impl IntoView {
    let people = [("shadcn", true), ("rauchg", false), ("leerob", true), ("haydenbleasel", false), ("evilrabbit", true), ("maxleiter", false)];
    view! {
        <div class="flex h-56 w-full items-end justify-center pb-4">
            <Dock label="Team" magnification=76.0 size=44.0>
                {people
                    .map(|(name, online)| {
                        view! {
                            <DockItem active=online>
                                <DockLabel>{name}{online.then_some(" · online")}</DockLabel>
                                <DockIcon class="rounded-full bg-muted">
                                    <img alt="" width="88" height="88" src=format!("https://github.com/{name}.png") />
                                </DockIcon>
                            </DockItem>
                        }
                    })
                    .collect_view()}
            </Dock>
        </div>
    }
}
// </avatars>
