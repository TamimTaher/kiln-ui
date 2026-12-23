use crate::icons;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::pin_list::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "pin-list",
    group: "Data",
    title: "Pin List",
    icon: crate::icons::NAV_PIN_LIST,
    summary: "A list with a Pinned section on top: pin a row and it glides up, unpin it and it glides back. For bookmarks and files.",
    intro: "A pin list keeps a few favorite items in a Pinned section above everything else. Pressing a row's pin moves it up into that section, pressing it again sends it back to its place, and every row that shifts glides to its new spot. Use it for bookmarks, recent files, channels or saved views. When people should set the whole order themselves, a sortable List lets them drag rows instead.",
    file: "src/ui/pin_list.rs",
    source: include_str!("../ui/pin_list.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::pin_list::*;

let items = vec![
    PinListItem { id: "notifications", name: "Notifications", info: Some("Manage alerts"), icon: Some(icons::BELL) },
    PinListItem { id: "messages", name: "Messages", info: Some("Check inbox"), icon: Some(icons::MAIL) },
];
view! { <PinList default_value=vec!["notifications"] items=items /> }"#,
    a11y: "Each section is a `ul` labeled by the text above it. The pin is a real button, which Tab reaches and Enter or Space toggles. Its name is \"Pin\" and the item's name, and its `aria-pressed` is true while the item is pinned. After a press, focus follows the item to its new section, scrolled into view once it lands, and a status region announces \"Calendar pinned\" or \"Calendar unpinned\". An unpinned row's pin is invisible until the row is hovered or the button gets keyboard focus, and it always shows on a touch screen. What stays with you: an item name that reads well after \"Pin\", and translating the English words in `src/ui/pin_list.rs`.",
    keys: &[
        ("Tab", "Moves focus to the next row's pin button, and after the last row, out of the list."),
        ("Shift+Tab", "Moves focus to the previous row's pin button."),
        ("Enter", "Pins or unpins the focused row, and focus moves with it."),
        ("Space", "Pins or unpins the focused row, and focus moves with it."),
    ],
    demos: &[
        ("controlled", "Controlled", "Four files with Launch brief.pdf pinned, and the pinned ids held in the demo's own signal through `value`, so a count above the list stays in step. Pressing a pin glides the rows, and so does the Unpin all button, which changes `value` from outside. Control the list when something beside it reads or changes the pins."),
        ("labels", "Labels", "Four bookmarks with no icons, each with its site on a second line, and Q3 roadmap pinned from the start. `pinned_label` and `unpinned_label` rename the sections Favorites and Everything else. With two lines of text, a row without an icon is as tall as one with it. Unpin the roadmap and the Favorites section goes away, label and all."),
    ],
    demo_source: include_str!("pin_list.rs"),
    render,
    api: &[(
        "PinList",
        &[
            ("items", "Signal<Vec<PinListItem>>", "—", "Every item, in the order the unpinned ones show."),
            ("value", "Option<RwSignal<Vec<String>>>", "None", "The pinned ids, in the order they show. Pass your own signal to read or change them."),
            ("default_value", "Vec<&'static str>", "[]", "The ids pinned at first, when `value` isn't given."),
            ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Called with the pinned ids when an item is pinned or unpinned."),
            ("pinned_label", "String", "\"Pinned\"", "The label over the pinned items."),
            ("unpinned_label", "String", "\"All items\"", "The label over the rest."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    ), (
        "PinListItem",
        &[
            ("id", "&'static str", "—", "A unique key: what the pinned ids hold."),
            ("name", "&'static str", "—", "The row's title, and its pin button's name."),
            ("info", "Option<&'static str>", "None", "A second line under the name."),
            ("icon", "Option<&'static str>", "None", "An icon's path on a 24x24 grid, drawn in a tile at the row's start."),
        ],
    )],
};

demos!(hero, controlled, labels);

// <hero>
fn hero() -> impl IntoView {
    let item = |id, name, info, icon| PinListItem { id, name, info: Some(info), icon: Some(icon) };
    let items = vec![
        item("notifications", "Notifications", "Manage alerts", icons::BELL),
        item("calendar", "Calendar", "View schedule", icons::CALENDAR),
        item("messages", "Messages", "Check inbox", icons::MAIL),
        item("settings", "Settings", "Preferences", icons::SETTINGS),
        item("favorites", "Favorites", "Saved items", icons::STAR),
    ];
    view! { <PinList class="w-full max-w-sm" default_value=vec!["notifications", "calendar"] items=items /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let item = |id, name, info, icon| PinListItem { id, name, info: Some(info), icon: Some(icon) };
    let files = vec![
        item("projects", "Projects", "12 folders", icons::FOLDER),
        item("brief", "Launch brief.pdf", "Edited today", icons::FILE_TEXT),
        item("moodboard", "Moodboard", "48 images", icons::IMAGE),
        item("demo", "Demo take 4.wav", "3:42", icons::MUSIC),
    ];
    let total = files.len();
    let pinned = RwSignal::new(vec!["brief".to_string()]);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4">
            <div class="flex items-center justify-between gap-2">
                <p class="text-sm text-muted-foreground">{move || format!("{} of {total} pinned", pinned.with(Vec::len))}</p>
                <Button disabled=Signal::derive(move || pinned.with(Vec::is_empty)) on:click=move |_| pinned.set(vec![]) size=Size::Sm variant=Variant::Outline>
                    "Unpin all"
                </Button>
            </div>
            <PinList items=files value=pinned />
        </div>
    }
}
// </controlled>

// <labels>
fn labels() -> impl IntoView {
    let item = |id, name, info| PinListItem { id, name, info: Some(info), icon: None };
    let bookmarks = vec![
        item("design-tokens", "Design tokens", "tokens.style"),
        item("changelog", "Release changelog", "github.com"),
        item("roadmap", "Q3 roadmap", "linear.app"),
        item("handbook", "Team handbook", "notion.so"),
    ];
    view! { <PinList class="w-full max-w-sm" default_value=vec!["roadmap"] items=bookmarks pinned_label="Favorites" unpinned_label="Everything else" /> }
}
// </labels>
