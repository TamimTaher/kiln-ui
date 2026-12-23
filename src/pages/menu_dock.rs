use crate::icons::*;
use crate::site::Doc;
use crate::ui::menu_dock::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "menu-dock",
    group: "Navigation",
    title: "Menu Dock",
    icon: crate::icons::NAV_MENU_DOCK,
    summary: "A bar of labeled icons where the chosen item turns primary and an underline slides to it, in a row or a side rail.",
    intro: "Menu Dock is a bar of icons with their names under them. The chosen item takes the primary color, an underline slides beneath its label and the icon hops once. It fits the three to eight sections of an app, along the bottom of a phone screen, across the top of a panel or down the side as a rail. For icons alone under a stronger marker, use Limelight Nav. When each choice swaps a panel in place, use Tabs.",
    file: "src/ui/menu_dock.rs",
    source: include_str!("../ui/menu_dock.rs"),
    depends: &["dialog", "popover", "tabs"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::menu_dock::*;

view! {
    <MenuDock label="Media" default_value="music">
        <MenuDockItem value="music">
            <MenuDockIcon><Icon d=MUSIC /></MenuDockIcon>
            <MenuDockLabel>"Music"</MenuDockLabel>
        </MenuDockItem>
    </MenuDock>
}"#,
    a11y: "MenuDock renders a `nav` landmark with no name of its own, so give it a `label` such as Main or Workspace. Every item is a button, or a link with `href`, with its own place in the tab order, and the arrow keys along the dock, Home and End also move between items, skipping disabled ones. The chosen item gets `aria-current`, set to page on a link and to true on a button. MenuDockIcon is hidden from screen readers, so an item without a MenuDockLabel needs an `attr:aria-label`.",
    keys: &[
        ("Tab", "Moves focus to the next item, and from the last one out of the dock."),
        ("Shift+Tab", "Moves focus to the previous item, and from the first one out of the dock."),
        ("ArrowRight", "In a horizontal dock, moves focus to the next item, and from the last one back to the first. In a right-to-left layout, moves to the previous item."),
        ("ArrowLeft", "In a horizontal dock, moves focus to the previous item, and from the first one to the last. In a right-to-left layout, moves to the next item."),
        ("ArrowDown", "In a vertical dock, moves focus to the next item, and from the last one back to the first."),
        ("ArrowUp", "In a vertical dock, moves focus to the previous item, and from the first one to the last."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
        ("Enter", "Chooses the focused item, following the link when the item is one."),
        ("Space", "Chooses the focused item when it is a button. A link ignores it."),
    ],
    demos: &[
        ("sizes", "Sizes", "The same five workspace sections at `size` Sm, Default and Lg, with Work chosen in each. The one prop sets the padding, the icons at 16, 20 or 24 pixels and the label's text together, and the underline follows the label at every size. Pick Sm for a toolbar inside a panel and Lg for a phone's bottom bar, where fingers need the room."),
        ("vertical", "Vertical", "With `orientation` set to `Vertical`, Overview, Inbox, Team, Reports and Settings stack into a rail with Inbox chosen. The marker becomes a bar on the chosen item's leading edge, its right edge in a right-to-left layout, and Up and Down move focus instead of Left and Right. Use it for a narrow side rail next to the page's content."),
        ("icon_only", "Icon only", "Five icons in a rounded pill with no MenuDockLabel, so the marker shrinks to a short bar under the chosen icon, Explore. Each MenuDockItem carries an `attr:aria-label`, because the icon is hidden from screen readers. Keep icon-only docks to icons people know at a glance, like home, search and profile."),
        ("controlled", "Controlled", "A task list's four views, Inbox, Today, Starred and Done, with Today chosen and a line under the dock that counts its tasks. The view lives in a signal passed as `value`. Control the dock when something else on the page reads the choice, or when the route decides it."),
    ],
    demo_source: include_str!("menu_dock.rs"),
    render,
    api: &[
        (
            "MenuDock",
            &[
                ("value", "Option<RwSignal<String>>", "None", "The chosen item's value, when you keep it."),
                ("default_value", "String", "\"\"", "The item chosen at first."),
                ("animated", "bool", "true", "A chosen item's icon hops once."),
                ("orientation", "Orientation", "Horizontal", "`Vertical` makes a rail with a bar on the leading edge."),
                ("size", "MenuDockSize", "Default", "`Sm`, `Default` or `Lg`: padding, icons and text together."),
                ("label", "Option<String>", "None", "The landmark's name."),
            ],
        ),
        (
            "MenuDockItem",
            &[
                ("value", "String", "required", "The dock's value when it's chosen."),
                ("disabled", "bool", "false", "Faded and skipped by the arrow keys."),
                ("href", "Option<String>", "None", "Makes it a link."),
            ],
        ),
        ("MenuDockIcon / MenuDockLabel", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, sizes, vertical, icon_only, controlled);

// <hero>
fn hero() -> impl IntoView {
    let items = [(MUSIC, "Music", "music"), (IMAGE, "Photos", "photos"), (FILM, "Videos", "videos"), (MIC, "Podcasts", "podcasts"), (RADIO, "Radio", "radio")];
    view! {
        <MenuDock label="Media" default_value="music" size=MenuDockSize::Lg>
            {items
                .map(|(icon, label, value)| {
                    view! {
                        <MenuDockItem value=value>
                            <MenuDockIcon><Icon d=icon /></MenuDockIcon>
                            <MenuDockLabel>{label}</MenuDockLabel>
                        </MenuDockItem>
                    }
                })
                .collect_view()}
        </MenuDock>
    }
}
// </hero>

// <sizes>
fn sizes() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (BRIEFCASE, "Work", "work"), (CALENDAR, "Calendar", "calendar"), (SHIELD, "Security", "security"), (SETTINGS, "Settings", "settings")];
    let sizes = [(MenuDockSize::Sm, "sm"), (MenuDockSize::Default, "default"), (MenuDockSize::Lg, "lg")];
    view! {
        <div class="flex flex-col items-center gap-4">
            {sizes
                .map(|(size, name)| {
                    view! {
                        <MenuDock label=format!("Workspace, {name}") default_value="work" size=size>
                            {items
                                .map(|(icon, label, value)| {
                                    view! {
                                        <MenuDockItem value=value>
                                            <MenuDockIcon><Icon d=icon /></MenuDockIcon>
                                            <MenuDockLabel>{label}</MenuDockLabel>
                                        </MenuDockItem>
                                    }
                                })
                                .collect_view()}
                        </MenuDock>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sizes>

// <vertical>
fn vertical() -> impl IntoView {
    let items = [(LAYOUT_DASHBOARD, "Overview", "overview"), (INBOX, "Inbox", "inbox"), (USERS, "Team", "team"), (CHART_COLUMN, "Reports", "reports"), (SETTINGS, "Settings", "settings")];
    view! {
        <MenuDock label="Workspace" default_value="inbox" orientation=Orientation::Vertical>
            {items
                .map(|(icon, label, value)| {
                    view! {
                        <MenuDockItem value=value>
                            <MenuDockIcon><Icon d=icon /></MenuDockIcon>
                            <MenuDockLabel>{label}</MenuDockLabel>
                        </MenuDockItem>
                    }
                })
                .collect_view()}
        </MenuDock>
    }
}
// </vertical>

// <icon_only>
fn icon_only() -> impl IntoView {
    let items = [(HOUSE, "Home", "home"), (SEARCH, "Search", "search"), (COMPASS, "Explore", "explore"), (BOOKMARK, "Saved", "saved"), (USER, "Profile", "profile")];
    view! {
        <MenuDock label="Main" class="rounded-full" default_value="explore">
            {items
                .map(|(icon, label, value)| {
                    view! {
                        <MenuDockItem value=value class="min-w-11 rounded-full" attr:aria-label=label>
                            <MenuDockIcon><Icon d=icon /></MenuDockIcon>
                        </MenuDockItem>
                    }
                })
                .collect_view()}
        </MenuDock>
    }
}
// </icon_only>

// <controlled>
fn controlled() -> impl IntoView {
    let items = [(INBOX, "Inbox", "inbox", 12), (CALENDAR, "Today", "today", 4), (STAR, "Starred", "starred", 3), (CIRCLE_CHECK, "Done", "done", 28)];
    let value = RwSignal::new("today".to_string());
    let current = move || value.with(|v| items.iter().find(|i| i.2 == v.as_str()).copied().unwrap_or(items[0]));
    view! {
        <div class="flex flex-col items-center gap-4">
            <MenuDock label="Tasks" value=value>
                {items
                    .map(|(icon, label, value, _)| {
                        view! {
                            <MenuDockItem value=value>
                                <MenuDockIcon><Icon d=icon /></MenuDockIcon>
                                <MenuDockLabel>{label}</MenuDockLabel>
                            </MenuDockItem>
                        }
                    })
                    .collect_view()}
            </MenuDock>
            <p aria-live="polite" class="text-sm text-muted-foreground">{move || format!("{}: {} tasks", current().1, current().3)}</p>
        </div>
    }
}
// </controlled>
