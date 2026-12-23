use crate::icons::{Icon, CHEVRON_LEFT, CHEVRON_RIGHT, NAV_SELECT, PENCIL, SQUARE_PLUS, TRASH};
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::listbox::*;
use crate::ui::popover::{PopoverButton, PopoverId};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "listbox",
    group: "Selection",
    title: "Listbox",
    icon: crate::icons::NAV_LISTBOX,
    summary: "A list that keeps every option on screen, picked one at a time, several at once or as a Shift-click range.",
    intro: "A listbox keeps every option on the page, so people can compare them before they pick one or several. Each row is a ListboxItem with a value, and the selection comes back as a list of those values. Use a Select when the options should wait behind a button, and a Combobox when typing beats scanning.",
    file: "src/ui/listbox.rs",
    source: include_str!("../ui/listbox.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::listbox::*;

view! {
    <Listbox class="w-full max-w-64" default_value=&["br"]>
        <ListboxContent label="Country">
            <ListboxItem value="br">
                <ListboxItemText>"Brazil"</ListboxItemText>
                <ListboxItemIndicator />
            </ListboxItem>
            <ListboxItem value="mx">
                <ListboxItemText>"Mexico"</ListboxItemText>
                <ListboxItemIndicator />
            </ListboxItem>
        </ListboxContent>
    </Listbox>
}"#,
    a11y: "ListboxContent has the listbox role, and each ListboxItem is an option that reports `aria-selected`, plus `aria-disabled` when it can't be picked. The list is one tab stop: focus stays on it while `aria-activedescendant` tells a screen reader which row is highlighted, and multiple and extended modes set `aria-multiselectable`. Name the list with a ListboxLabel inside Listbox, or `label` on ListboxContent when there is no visible heading.",
    keys: &[
        ("Tab", "Moves focus into the list as a single stop, highlighting the selected item or else the first."),
        ("Arrow Down", "Highlights the next item, skipping disabled ones. In a grid, moves to the same column in the next row."),
        ("Arrow Up", "Highlights the previous item, skipping disabled ones. In a grid, moves to the same column in the row above."),
        ("Arrow Right", "In a horizontal list or a grid, highlights the next item."),
        ("Arrow Left", "In a horizontal list or a grid, highlights the previous item."),
        ("Home", "Highlights the first item."),
        ("End", "Highlights the last item."),
        ("Enter", "Selects the highlighted item. In multiple mode it toggles that item, and in single and extended modes it replaces the selection."),
        ("Space", "Does what Enter does, except during a typeahead search, where it adds a space to the search."),
        ("Shift + Arrow", "In multiple and extended modes, highlights the next item and selects the run from where the range started."),
        ("Ctrl + A", "In multiple and extended modes, selects every item. Cmd + A on a Mac."),
        ("Esc", "Clears the selection when `deselectable` is set."),
        ("A-Z", "Highlights the next item whose label starts with the typed letters."),
    ],
    demos: &[
        ("controlled", "Controlled", "The parent holds the selection in a signal, starting on Medium out of four sizes, and the line under the list names the size that is picked. Hold the value yourself when a price, a preview or the next step depends on it."),
        ("disabled", "Disabled", "Brazil, Mexico and Ireland stay readable, but `disabled` on Listbox stops every click and key from changing the selection. Lock the whole list this way while an earlier answer is missing, or once the form has been sent."),
        ("disabled_item", "Disabled item", "Of four plans, Enterprise is dimmed: its item has `disabled` set, so clicks do nothing and the arrow keys skip over it. Use this for a sold-out tier or a plan the account can't buy, where people should still see the option exists."),
        ("grid", "Grid", "Twenty emoji sit in five columns, with `columns` set to 5 and a grid class on ListboxContent. Up and Down move a whole row in the same column, while Left and Right step through the items. Use a grid for emoji, color swatches or icons."),
        ("grouping", "Grouping", "Brazil and Colombia sit under South America, Mexico and Canada under North America. Each ListboxItemGroup's heading names the group for a screen reader without being an option itself. Group a long list when people already know its categories."),
        ("horizontal", "Horizontal", "Four albums sit in a row, each a square cover placeholder with the title and artist below and a check in the corner once chosen. ListboxLabel shows Favorite album above the row and names the list. With `horizontal`, Left and Right move along the row, which scrolls when it overflows."),
        ("image_explorer", "Image explorer", "A narrow list of five places, with Mountain Landscape picked, drives a panel beside it that shows the chosen name and a one-line caption. The panel reads the selection from a signal, and on a phone the list moves above it."),
        ("selection_extended", "Selection extended", "With `selection_mode` set to `Extended`, a plain click replaces the selection, Ctrl or Cmd with a click adds or removes one country, and Shift with a click selects the run between two. Choose it for file-manager lists where people expect a click to start over."),
        ("selection_multiple", "Selection multiple", "Every click toggles its country and leaves the others alone, with `selection_mode` set to `Multiple`. There is no modifier key to learn, which suits filters, tags and any set people treat like checkboxes."),
        ("selection_none", "Selection none", "New file, Edit file and Delete file, each with an icon, a short description and a shortcut label, under Actions and Danger zone headings. With `selection_mode` set to `None` no row stays checked. The rows here only show the layout; for commands, use a Dropdown Menu."),
        ("transfer_list", "Transfer list", "Two lists in multiple mode, Available with Brazil and Ireland and Selected with Mexico, sit on either side of a pair of arrow buttons. A button stays disabled until its side has a selection, then moves those countries across. Use a transfer list when the task is deciding membership."),
        ("with_description", "With description", "Each country has a second line in small muted text, its region and language, inside the same row as the check mark. Keep it to one short sentence so the row stays a row. A screen reader reads it as part of the option's name."),
        ("with_filter", "With filter", "A search field above the countries narrows the list as someone types, ignoring case. When nothing matches, ListboxEmpty puts a no-results line where the rows were. Add a filter once scanning takes longer than typing a few letters."),
        ("with_icon", "With icon", "A flag sits before each country name and the check stays at the end of the row. The flag is plain content inside ListboxItem, so any icon or image goes the same way."),
        ("with_popover", "With popover", "A button shows the chosen country, or a placeholder before there is one, and opens a popover with a search field and the list. Picking a country closes it through `on_select`, and clicking the current one closes it too."),
    ],
    demo_source: include_str!("listbox.rs"),
    render,
    api: &[
        (
            "Listbox",
            &[
                ("default_value", "&'static [&'static str]", "&[]", "The values selected at the start."),
                ("value", "Option<Signal<Vec<String>>>", "None", "The selected values, when you keep them."),
                ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Runs with the selection after each change."),
                ("on_select", "Option<Callback<String>>", "None", "Runs with an item's value on every press."),
                ("selection_mode", "SelectionMode", "Single", "`Single`, `Multiple`, `Extended` or `None`."),
                ("deselectable", "bool", "false", "A single selection can be cleared."),
                ("horizontal", "bool", "false", "Left and Right move along a row."),
                ("columns", "Option<usize>", "None", "Grid columns, for the arrow keys."),
                ("disabled", "MaybeProp<bool>", "false", "Nothing changes the selection."),
                ("class", "String", "\"\"", "Extra classes; a width replaces `w-full`."),
            ],
        ),
        ("ListboxContent", &[("label", "Option<String>", "None", "Names the list when there is no ListboxLabel."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "ListboxItem",
            &[
                ("value", "String", "", "What the selection holds."),
                ("disabled", "MaybeProp<bool>", "false", "Shown but can't be picked."),
                ("variant", "ListboxItemVariant", "Default", "`Default` or `Destructive`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("ListboxItemIndicator", &[("children", "Option<ChildrenFn>", "a check", "The mark on a selected item.")]),
        ("ListboxItemGroup", &[("heading", "Option<String>", "None", "The group's heading.")]),
        ("ListboxLabel / ListboxItemText / ListboxItemGroupLabel / ListboxEmpty / ListboxShortcut", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(
    hero, controlled, disabled, disabled_item, grid, grouping, horizontal, image_explorer,
    selection_extended, selection_multiple, selection_none, transfer_list, with_description,
    with_filter, with_icon, with_popover,
);

// <hero>
fn hero() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland")];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox default_value=&["br"]>
                <ListboxContent label="Country">
                    {countries
                        .into_iter()
                        .map(|(value, name)| {
                            view! {
                                <ListboxItem value=value>
                                    <ListboxItemText>{name}</ListboxItemText>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let sizes = [("sm", "Small"), ("md", "Medium"), ("lg", "Large"), ("xl", "Extra Large")];
    let picked = RwSignal::new(vec!["md".to_string()]);
    let named = move || {
        let value = picked.get().into_iter().next();
        sizes.iter().find(|size| Some(size.0) == value.as_deref()).map_or("Nothing picked", |size| size.1)
    };
    let pick = move |values: Vec<String>| picked.set(values);
    view! {
        <div class="flex w-full max-w-64 flex-col gap-3">
            <div class="rounded-[10px] border border-border p-1">
                <Listbox value=picked on_value_change=pick>
                    <ListboxContent label="Size">
                        {sizes
                            .into_iter()
                            .map(|(value, name)| {
                                view! {
                                    <ListboxItem value=value>
                                        <ListboxItemText>{name}</ListboxItemText>
                                        <ListboxItemIndicator />
                                    </ListboxItem>
                                }
                            })
                            .collect_view()}
                    </ListboxContent>
                </Listbox>
            </div>
            <p class="text-center text-sm text-muted-foreground" role="status">{named}</p>
        </div>
    }
}
// </controlled>

// <disabled>
fn disabled() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland")];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox disabled=true>
                <ListboxContent label="Country">
                    {countries
                        .into_iter()
                        .map(|(value, name)| {
                            view! {
                                <ListboxItem value=value>
                                    <ListboxItemText>{name}</ListboxItemText>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </disabled>

// <disabled_item>
fn disabled_item() -> impl IntoView {
    let plans = [("free", "Free"), ("pro", "Pro"), ("enterprise", "Enterprise"), ("custom", "Custom")];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox>
                <ListboxContent label="Plan">
                    {plans
                        .into_iter()
                        .map(|(value, name)| {
                            view! {
                                <ListboxItem value=value disabled=value == "enterprise">
                                    <ListboxItemText>{name}</ListboxItemText>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </disabled_item>

// <grid>
fn grid() -> impl IntoView {
    let emoji = [
        ("grinning", "😀"), ("heart-eyes", "😍"), ("partying", "🥳"), ("sunglasses", "😎"), ("star-struck", "🤩"),
        ("joy", "😂"), ("smiling-hearts", "🥰"), ("blush", "😊"), ("hugging", "🤗"), ("innocent", "😇"),
        ("fire", "🔥"), ("sparkles", "✨"), ("hundred", "💯"), ("tada", "🎉"), ("heart", "❤️"),
        ("thumbs-up", "👍"), ("clap", "👏"), ("rocket", "🚀"), ("star", "⭐"), ("rainbow", "🌈"),
    ];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox columns=5>
                <ListboxContent label="Reaction" class="grid! grid-cols-[repeat(var(--column-count),1fr)] gap-1">
                    {emoji
                        .into_iter()
                        .map(|(value, face)| {
                            view! {
                                <ListboxItem value=value class="justify-center">
                                    <ListboxItemText class="text-center text-xl">{face}</ListboxItemText>
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </grid>

// <grouping>
fn grouping() -> impl IntoView {
    let regions = [
        ("South America", [("br", "Brazil"), ("co", "Colombia")]),
        ("North America", [("mx", "Mexico"), ("ca", "Canada")]),
    ];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox>
                <ListboxContent label="Country">
                    {regions
                        .into_iter()
                        .map(|(region, countries)| {
                            view! {
                                <ListboxItemGroup heading=region>
                                    {countries
                                        .into_iter()
                                        .map(|(value, name)| {
                                            view! {
                                                <ListboxItem value=value>
                                                    <ListboxItemText>{name}</ListboxItemText>
                                                    <ListboxItemIndicator />
                                                </ListboxItem>
                                            }
                                        })
                                        .collect_view()}
                                </ListboxItemGroup>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </grouping>

// <horizontal>
fn horizontal() -> impl IntoView {
    let albums = [
        ("Rappa Mundi", "O Rappa"),
        ("Acústico MTV", "Charlie Brown Jr."),
        ("Thriller", "Michael Jackson"),
        ("The Eminem Show", "Eminem"),
    ];
    view! {
        <Listbox class="max-w-xl" horizontal=true>
            <ListboxLabel>"Favorite album"</ListboxLabel>
            <ListboxContent class="overflow-x-auto">
                {albums
                    .into_iter()
                    .map(|(title, artist)| {
                        view! {
                            <ListboxItem value=title class="w-full flex-col items-start!">
                                <div class="aspect-square size-20 w-full rounded-[10px] bg-foreground/10" />
                                <div>
                                    <ListboxItemText>{title}</ListboxItemText>
                                    <p class="text-xs text-muted-foreground">{artist}</p>
                                </div>
                                <ListboxItemIndicator class="absolute end-4 top-4 rounded-sm bg-background p-0.5" />
                            </ListboxItem>
                        }
                    })
                    .collect_view()}
            </ListboxContent>
        </Listbox>
    }
}
// </horizontal>

// <image_explorer>
fn image_explorer() -> impl IntoView {
    let places = [
        ("mountain", "Mountain Landscape", "Scenic mountain view"),
        ("ocean", "Ocean Waves", "Ocean waves"),
        ("forest", "Forest Path", "Forest path"),
        ("city", "City Skyline", "City skyline"),
        ("desert", "Desert Dunes", "Desert dunes"),
    ];
    let picked = RwSignal::new(vec!["mountain".to_string()]);
    let shown = move || {
        let value = picked.get().into_iter().next();
        places.into_iter().find(|place| Some(place.0) == value.as_deref())
    };
    let pick = move |values: Vec<String>| picked.set(values);
    view! {
        <div class="flex w-full max-w-lg flex-col gap-4 sm:flex-row">
            <Listbox class="w-full sm:max-w-40" value=picked on_value_change=pick>
                <ListboxContent label="Image" class="overflow-auto">
                    {places
                        .into_iter()
                        .map(|(value, name, _)| {
                            view! {
                                <ListboxItem value=value>
                                    <ListboxItemText>{name}</ListboxItemText>
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
            <div class="flex min-h-40 w-full items-end rounded-[14px] border border-border bg-muted p-4">
                <div class="mt-auto">
                    <h3 class="text-sm font-medium">{move || shown().map(|place| place.1)}</h3>
                    <p class="text-xs text-muted-foreground">{move || shown().map(|place| place.2)}</p>
                </div>
            </div>
        </div>
    }
}
// </image_explorer>

// <selection_extended>
fn selection_extended() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland")];
    view! {
        <div class="flex w-full max-w-64 flex-col gap-4">
            <p class="text-center text-sm text-muted-foreground">
                "Hold " <kbd class="rounded border border-border px-1 font-mono text-xs">"⌘"</kbd> " or "
                <kbd class="rounded border border-border px-1 font-mono text-xs">"Ctrl"</kbd> " to select multiple"
            </p>
            <div class="rounded-[10px] border border-border p-1">
                <Listbox selection_mode=SelectionMode::Extended>
                    <ListboxContent label="Countries">
                        {countries
                            .into_iter()
                            .map(|(value, name)| {
                                view! {
                                    <ListboxItem value=value>
                                        <ListboxItemText>{name}</ListboxItemText>
                                        <ListboxItemIndicator />
                                    </ListboxItem>
                                }
                            })
                            .collect_view()}
                    </ListboxContent>
                </Listbox>
            </div>
        </div>
    }
}
// </selection_extended>

// <selection_multiple>
fn selection_multiple() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland")];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox selection_mode=SelectionMode::Multiple>
                <ListboxContent label="Countries">
                    {countries
                        .into_iter()
                        .map(|(value, name)| {
                            view! {
                                <ListboxItem value=value>
                                    <ListboxItemText>{name}</ListboxItemText>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </selection_multiple>

// <selection_none>
fn selection_none() -> impl IntoView {
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox selection_mode=SelectionMode::None>
                <ListboxContent label="File actions">
                    <ListboxItemGroup heading="Actions">
                        <ListboxItem value="new-file">
                            <div class="flex h-8 items-start"><Icon d=SQUARE_PLUS /></div>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <ListboxItemText>"New file"</ListboxItemText>
                                <span class="text-xs text-muted-foreground">"Create a new file"</span>
                            </div>
                            <ListboxShortcut>"⌘N"</ListboxShortcut>
                        </ListboxItem>
                        <ListboxItem value="edit-file">
                            <div class="flex h-8 items-start"><Icon d=PENCIL /></div>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <ListboxItemText>"Edit file"</ListboxItemText>
                                <span class="text-xs text-muted-foreground">"Make changes"</span>
                            </div>
                            <ListboxShortcut>"⌘E"</ListboxShortcut>
                        </ListboxItem>
                    </ListboxItemGroup>
                    <div role="separator" class="-mx-1 my-1 h-px bg-border" />
                    <ListboxItemGroup heading="Danger zone">
                        <ListboxItem value="delete-file" variant=ListboxItemVariant::Destructive>
                            <div class="flex h-8 items-start"><Icon d=TRASH /></div>
                            <div class="flex min-w-0 flex-1 flex-col">
                                <ListboxItemText>"Delete file"</ListboxItemText>
                                <span class="text-xs text-muted-foreground">"Move to trash"</span>
                            </div>
                            <ListboxShortcut>"⌘D"</ListboxShortcut>
                        </ListboxItem>
                    </ListboxItemGroup>
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </selection_none>

// <transfer_list>
fn transfer_list() -> impl IntoView {
    let available = RwSignal::new(vec!["Brazil".to_string(), "Ireland".to_string()]);
    let selected = RwSignal::new(vec!["Mexico".to_string()]);
    let available_picked = RwSignal::new(Vec::new());
    let selected_picked = RwSignal::new(Vec::new());
    // Moves the picked names from one list to the end of the other.
    let shift = move |from: RwSignal<Vec<String>>, to: RwSignal<Vec<String>>, picked: RwSignal<Vec<String>>| {
        let names = picked.get_untracked();
        from.update(|list| list.retain(|name| !names.contains(name)));
        to.update(|list| list.extend(names));
        picked.set(Vec::new());
    };
    let pick_available = move |names: Vec<String>| available_picked.set(names);
    let pick_selected = move |names: Vec<String>| selected_picked.set(names);
    // `For` builds each row inside its own list, so the row finds that list.
    let rows = move |list: RwSignal<Vec<String>>| {
        view! {
            <For each=move || list.get() key=|name: &String| name.clone() let:name>
                <ListboxItem value=name.clone()>
                    <ListboxItemText>{name}</ListboxItemText>
                    <ListboxItemIndicator />
                </ListboxItem>
            </For>
        }
    };
    view! {
        <div class="flex w-full max-w-lg gap-2 max-sm:flex-col sm:gap-4">
            <div class="w-full rounded-[10px] border border-border p-1">
                <Listbox
                    class="min-h-40"
                    selection_mode=SelectionMode::Multiple
                    value=available_picked
                    on_value_change=pick_available
                >
                    <ListboxContent label="Available">
                        <ListboxItemGroup heading="Available">{rows(available)}</ListboxItemGroup>
                    </ListboxContent>
                </Listbox>
            </div>
            <div class="flex flex-row-reverse justify-center gap-2 sm:flex-col">
                <Button
                    variant=Variant::Outline
                    size=Size::Icon
                    disabled=Signal::derive(move || available_picked.get().is_empty())
                    attr:aria-label="Move to selected"
                    on:click=move |_| shift(available, selected, available_picked)
                >
                    <Icon d=CHEVRON_RIGHT />
                </Button>
                <Button
                    variant=Variant::Outline
                    size=Size::Icon
                    disabled=Signal::derive(move || selected_picked.get().is_empty())
                    attr:aria-label="Move to available"
                    on:click=move |_| shift(selected, available, selected_picked)
                >
                    <Icon d=CHEVRON_LEFT />
                </Button>
            </div>
            <div class="w-full rounded-[10px] border border-border p-1">
                <Listbox
                    class="min-h-40"
                    selection_mode=SelectionMode::Multiple
                    value=selected_picked
                    on_value_change=pick_selected
                >
                    <ListboxContent label="Selected">
                        <ListboxItemGroup heading="Selected">{rows(selected)}</ListboxItemGroup>
                    </ListboxContent>
                </Listbox>
            </div>
        </div>
    }
}
// </transfer_list>

// <with_description>
fn with_description() -> impl IntoView {
    let countries = [
        ("br", "Brazil", "South America's country, Portuguese speaking."),
        ("mx", "Mexico", "North America's country, Spanish speaking."),
        ("ie", "Ireland", "Europe's country, Irish/English speaking."),
    ];
    view! {
        <div class="w-full max-w-xs rounded-[10px] border border-border p-1">
            <Listbox>
                <ListboxContent label="Country">
                    {countries
                        .into_iter()
                        .map(|(value, name, line)| {
                            view! {
                                <ListboxItem value=value>
                                    <div class="flex min-w-0 flex-1 flex-col gap-0.5">
                                        <ListboxItemText>{name}</ListboxItemText>
                                        <span class="text-xs text-muted-foreground">{line}</span>
                                    </div>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </with_description>

// <with_filter>
fn with_filter() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland")];
    let (search, set_search) = signal(String::new());
    let matching = move || {
        let search = search.get().to_lowercase();
        countries.into_iter().filter(move |(_, name)| name.to_lowercase().contains(&search)).collect::<Vec<_>>()
    };
    view! {
        <div class="flex w-full max-w-64 flex-col gap-2 rounded-[10px] border border-border p-1">
            <Input
                attr:r#type="search"
                attr:placeholder="Search..."
                attr:aria-label="Search countries"
                on:input=move |ev| set_search.set(event_target_value(&ev))
            />
            <Listbox>
                <ListboxContent label="Country">
                    {move || {
                        matching()
                            .into_iter()
                            .map(|(value, name)| {
                                view! {
                                    <ListboxItem value=value>
                                        <ListboxItemText>{name}</ListboxItemText>
                                        <ListboxItemIndicator />
                                    </ListboxItem>
                                }
                            })
                            .collect_view()
                    }}
                    <Show when=move || matching().is_empty()>
                        <ListboxEmpty>"No results found."</ListboxEmpty>
                    </Show>
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </with_filter>

// <with_icon>
fn with_icon() -> impl IntoView {
    let countries = [("brazil", "🇧🇷", "Brazil"), ("mexico", "🇲🇽", "Mexico"), ("ireland", "🇮🇪", "Ireland")];
    view! {
        <div class="w-full max-w-64 rounded-[10px] border border-border p-1">
            <Listbox>
                <ListboxContent label="Country">
                    {countries
                        .into_iter()
                        .map(|(value, flag, name)| {
                            view! {
                                <ListboxItem value=value>
                                    {flag}
                                    <ListboxItemText>{name}</ListboxItemText>
                                    <ListboxItemIndicator />
                                </ListboxItem>
                            }
                        })
                        .collect_view()}
                </ListboxContent>
            </Listbox>
        </div>
    }
}
// </with_icon>

// <with_popover>
fn with_popover() -> impl IntoView {
    let countries = [("br", "Brazil"), ("mx", "Mexico"), ("ie", "Ireland"), ("ca", "Canada")];
    let picked = RwSignal::new(Vec::<String>::new());
    let (search, set_search) = signal(String::new());
    let chosen = move || {
        let value = picked.get().into_iter().next();
        countries.iter().find(|c| Some(c.0) == value.as_deref()).map_or("Select country", |c| c.1)
    };
    let pick = move |values: Vec<String>| picked.set(values);
    let matching = move || {
        let search = search.get().to_lowercase();
        countries.into_iter().filter(move |(_, name)| name.to_lowercase().contains(&search)).collect::<Vec<_>>()
    };
    view! {
        <PopoverButton
            label="Country"
            variant=Variant::Outline
            size=Size::Md
            class="w-64 space-y-2 p-1"
            trigger=move || {
                view! {
                    <span class="min-w-24 text-start">{chosen}</span>
                    <span class="opacity-64"><Icon d=NAV_SELECT /></span>
                }
            }
        >
            {
                // Picking, or pressing the current country, closes the popover.
                let PopoverId(panel) = expect_context::<PopoverId>();
                let close = move |_: String| {
                    let panel = document().get_element_by_id(&panel).and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
                    if let Some(panel) = panel {
                        let _ = panel.hide_popover();
                    }
                };
                view! {
                    <Input
                        attr:r#type="search"
                        attr:placeholder="Search..."
                        attr:aria-label="Search countries"
                        on:input=move |ev| set_search.set(event_target_value(&ev))
                    />
                    <Listbox value=picked on_value_change=pick on_select=close>
                        <ListboxContent label="Country">
                            {move || {
                                matching()
                                    .into_iter()
                                    .map(|(value, name)| {
                                        view! {
                                            <ListboxItem value=value>
                                                <ListboxItemText>{name}</ListboxItemText>
                                                <ListboxItemIndicator />
                                            </ListboxItem>
                                        }
                                    })
                                    .collect_view()
                            }}
                            <Show when=move || matching().is_empty()>
                                <ListboxEmpty>"No results found."</ListboxEmpty>
                            </Show>
                        </ListboxContent>
                    </Listbox>
                }
            }
        </PopoverButton>
    }
}
// </with_popover>
