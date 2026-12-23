//! Examples of Combobox: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BRANCH, BUILDING, CHECK, CHEVRON_DOWN, CHEVRON_RIGHT, EXTERNAL_LINK, EYE, GLOBE, PHONE, PLUS, SEARCH, SETTINGS, SPARKLES, STAR, TRIANGLE_ALERT, X, ZAP};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::collapsible::{Collapsible, CollapsibleContent, CollapsibleTrigger};
use crate::ui::combobox::{Combobox, ComboboxChips, ComboboxChipsInput, ComboboxContent, ComboboxEmpty, ComboboxGroup, ComboboxInput, ComboboxItem, ComboboxLabel, ComboboxList, ComboboxSeparator, ComboboxTrigger, ComboboxValue};
use crate::ui::input::Input;
use crate::ui::kbd::Kbd;
use crate::ui::skeleton::Skeleton;
use crate::ui::spinner::Spinner;
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "combobox",
    title: "Combobox",
    summary: "A button that opens a list you can search: one choice or several, in groups, with icons, avatars and badges on the rows, with their own empty, loading and error states, and with extras around the list.",
    examples: &[
        ("combobox-async-dynamic-search", "Async/Dynamic Search", "Custom Actions", "A list that isn't there yet when the combobox opens: a spinner shows for half a second, then three results arrive."),
        ("combobox-categories-with-separators", "Categories with Separators", "Grouped", "Pages in three unlabeled sections with a line between them."),
        ("combobox-clear-reset-button", "Clear/Reset Button", "Custom Actions", "A theme combobox with an X beside its chevron that clears the choice."),
        ("combobox-collapsible-groups", "Collapsible Groups", "Grouped", "Departments whose people fold away. One group starts open and one closed."),
        ("combobox-color-coded-items", "Color-Coded Items", "Rich Content", "Issue labels, each with its color as a dot before the name."),
        ("combobox-create-new-option-inline", "Create New Option Inline", "Custom Actions", "A tag combobox with a small form under its list that adds a tag of your own."),
        ("combobox-disabled-state", "Disabled State", "Standard", "A combobox that shows its value but won't open."),
        ("combobox-empty-state-with-action", "Empty State with Action", "With States", "A combobox with nothing in it yet, and a button in the empty panel that makes the first items."),
        ("combobox-error-state-with-retry", "Error State with Retry", "With States", "A list that failed to load: the panel says so, and Retry brings the options."),
        ("combobox-favorites-all-items", "Favorites + All Items", "Grouped", "Tools with the starred ones in a group of their own at the top."),
        ("combobox-full-width-variant", "Full Width Variant", "Standard", "A combobox whose button fills its container."),
        ("combobox-groups-with-item-counts", "Groups with Item Counts", "Grouped", "Roles in three groups, each heading with the number in it."),
        ("combobox-items-with-action-buttons", "Items with Action Buttons", "Rich Content", "Repositories where each row has a second button that opens the repository without choosing it."),
        ("combobox-items-with-avatars", "Items with Avatars", "Rich Content", "People, each with a small avatar that falls back to their initial."),
        ("combobox-items-with-descriptions", "Items with Descriptions", "Rich Content", "Integrations, each with a line under its name about what it connects."),
        ("combobox-items-with-icons-and-descriptions", "Items with Icons and Descriptions", "Rich Content", "Plans, each with an icon, a name and a line about who it is for."),
        ("combobox-items-with-metadata", "Items with Metadata", "Rich Content", "Members with an avatar, a name, an email and a role on each row. Only the name shows on the button."),
        ("combobox-items-with-status-indicators", "Items with Status Indicators", "Rich Content", "Tasks, each ending in a badge for where it stands."),
        ("combobox-keyboard-shortcuts-displayed", "Keyboard Shortcuts Displayed", "Custom Actions", "Commands with their shortcut at the end of each row."),
        ("combobox-large-size-variant", "Large Size Variant", "Standard", "A taller button with larger type."),
        ("combobox-loading-state", "Loading State", "With States", "Four gray rows stand in for the options for two seconds after the combobox opens."),
        ("combobox-multiple-groups-with-labels", "Multiple Groups with Labels", "Grouped", "Technologies in two labeled groups."),
        ("combobox-multiple-items-with-badges", "Multiple Items with Badges", "Multi Select", "Several picks at once, shown as chips in the field. Each chip has an X that removes it."),
        ("combobox-nested-hierarchical-groups", "Nested/Hierarchical Groups", "Grouped", "Countries under their regions, each set in with a chevron to mark it as a child."),
        ("combobox-no-results-variation", "No Results Variation", "With States", "An empty panel with more to it: an icon, a title and a hint. Type something that isn't a fruit to see it."),
        ("combobox-read-only-view-mode", "Read-Only/View Mode", "With States", "A value on show with an eye beside it and a note that it can't be changed here."),
        ("combobox-recent-selections-section", "Recent Selections Section", "Custom Actions", "Files with the two you opened last in a Recent group above the rest."),
        ("combobox-recent-vs-all-items", "Recent vs All Items", "Grouped", "Projects in two groups: the recent ones, then all the others."),
        ("combobox-selected-items-list-below", "Selected Items List Below", "Multi Select", "Several picks. The button counts them, and each shows as a badge under it."),
        ("combobox-simple-single-select", "Simple Single Select", "Standard", "The plain combobox: a button, a search field, and five frameworks."),
        ("combobox-small-size-variant", "Small Size Variant", "Standard", "A shorter button with smaller type, for a toolbar, a table row or a filter."),
        ("combobox-with-checkboxes-visible", "With Checkboxes Visible", "Multi Select", "Several picks, with a checkbox drawn on every row and the count on the button."),
        ("combobox-with-clear-all-functionality", "With Clear All Functionality", "Multi Select", "Several picks, and an X beside the combobox that clears them all at once."),
        ("combobox-with-default-selected-value", "With Default Selected Value", "Standard", "A combobox that opens on a value, so the button shows it from the first render."),
        ("combobox-with-disabled-items", "With Disabled Items", "With States", "Four services, two of which are shown but can't be chosen."),
        ("combobox-with-footer-actions", "With Footer Actions", "Custom Actions", "Workspaces, with a button under the list that leads to managing them."),
        ("combobox-with-item-count-in-trigger", "With Item Count in Trigger", "Multi Select", "Several picks, summed up on the button as a count."),
        ("combobox-with-item-icons", "With Item Icons", "Standard", "Platforms, each with an icon before its name."),
        ("combobox-with-max-selections-limit", "With Max Selections Limit", "Multi Select", "Up to three picks. At three, the rest turn off and a line says the limit is reached."),
        ("combobox-with-quick-filters", "With Quick Filters", "Custom Actions", "Issues, with four buttons above the list that narrow it to one kind before you search."),
        ("combobox-with-select-all-option", "With Select All Option", "Multi Select", "Permissions, with a row above the list that picks them all, or clears them all."),
        ("combobox-with-validation-feedback", "With Validation Feedback", "With States", "A required choice. The button has a red border and an error under it until a currency is picked."),
    ],
    source: include_str!("combobox.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "combobox-async-dynamic-search" => combobox_async_dynamic_search().into_any(),
        "combobox-categories-with-separators" => combobox_categories_with_separators().into_any(),
        "combobox-clear-reset-button" => combobox_clear_reset_button().into_any(),
        "combobox-collapsible-groups" => combobox_collapsible_groups().into_any(),
        "combobox-color-coded-items" => combobox_color_coded_items().into_any(),
        "combobox-create-new-option-inline" => combobox_create_new_option_inline().into_any(),
        "combobox-disabled-state" => combobox_disabled_state().into_any(),
        "combobox-empty-state-with-action" => combobox_empty_state_with_action().into_any(),
        "combobox-error-state-with-retry" => combobox_error_state_with_retry().into_any(),
        "combobox-favorites-all-items" => combobox_favorites_all_items().into_any(),
        "combobox-full-width-variant" => combobox_full_width_variant().into_any(),
        "combobox-groups-with-item-counts" => combobox_groups_with_item_counts().into_any(),
        "combobox-items-with-action-buttons" => combobox_items_with_action_buttons().into_any(),
        "combobox-items-with-avatars" => combobox_items_with_avatars().into_any(),
        "combobox-items-with-descriptions" => combobox_items_with_descriptions().into_any(),
        "combobox-items-with-icons-and-descriptions" => combobox_items_with_icons_and_descriptions().into_any(),
        "combobox-items-with-metadata" => combobox_items_with_metadata().into_any(),
        "combobox-items-with-status-indicators" => combobox_items_with_status_indicators().into_any(),
        "combobox-keyboard-shortcuts-displayed" => combobox_keyboard_shortcuts_displayed().into_any(),
        "combobox-large-size-variant" => combobox_large_size_variant().into_any(),
        "combobox-loading-state" => combobox_loading_state().into_any(),
        "combobox-multiple-groups-with-labels" => combobox_multiple_groups_with_labels().into_any(),
        "combobox-multiple-items-with-badges" => combobox_multiple_items_with_badges().into_any(),
        "combobox-nested-hierarchical-groups" => combobox_nested_hierarchical_groups().into_any(),
        "combobox-no-results-variation" => combobox_no_results_variation().into_any(),
        "combobox-read-only-view-mode" => combobox_read_only_view_mode().into_any(),
        "combobox-recent-selections-section" => combobox_recent_selections_section().into_any(),
        "combobox-recent-vs-all-items" => combobox_recent_vs_all_items().into_any(),
        "combobox-selected-items-list-below" => combobox_selected_items_list_below().into_any(),
        "combobox-simple-single-select" => combobox_simple_single_select().into_any(),
        "combobox-small-size-variant" => combobox_small_size_variant().into_any(),
        "combobox-with-checkboxes-visible" => combobox_with_checkboxes_visible().into_any(),
        "combobox-with-clear-all-functionality" => combobox_with_clear_all_functionality().into_any(),
        "combobox-with-default-selected-value" => combobox_with_default_selected_value().into_any(),
        "combobox-with-disabled-items" => combobox_with_disabled_items().into_any(),
        "combobox-with-footer-actions" => combobox_with_footer_actions().into_any(),
        "combobox-with-item-count-in-trigger" => combobox_with_item_count_in_trigger().into_any(),
        "combobox-with-item-icons" => combobox_with_item_icons().into_any(),
        "combobox-with-max-selections-limit" => combobox_with_max_selections_limit().into_any(),
        "combobox-with-quick-filters" => combobox_with_quick_filters().into_any(),
        "combobox-with-select-all-option" => combobox_with_select_all_option().into_any(),
        "combobox-with-validation-feedback" => combobox_with_validation_feedback().into_any(),
        _ => ().into_any(),
    }
}

// <combobox-async-dynamic-search>
fn combobox_async_dynamic_search() -> impl IntoView {
    let loading = RwSignal::new(false);
    let search = move || {
        loading.set(true);
        set_timeout(move || loading.set(false), Duration::from_millis(500));
    };
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56" on:click=move |_| search()>
                <ComboboxValue placeholder="Search items..." />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {move || if loading.get() {
                        view! { <div class="flex items-center justify-center gap-2 p-4 text-sm text-muted-foreground" role="status"><Spinner decorative=true />"Searching..."</div> }.into_any()
                    } else {
                        view! {
                            <ComboboxItem value="Result 1">"Result 1"</ComboboxItem>
                            <ComboboxItem value="Result 2">"Result 2"</ComboboxItem>
                            <ComboboxItem value="Result 3">"Result 3"</ComboboxItem>
                        }.into_any()
                    }}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-async-dynamic-search>

// <combobox-categories-with-separators>
fn combobox_categories_with_separators() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Go to page..." />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxGroup>
                        <ComboboxItem value="Home">"Home"</ComboboxItem>
                        <ComboboxItem value="Dashboard">"Dashboard"</ComboboxItem>
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxItem value="Settings">"Settings"</ComboboxItem>
                        <ComboboxItem value="Profile">"Profile"</ComboboxItem>
                        <ComboboxItem value="Billing">"Billing"</ComboboxItem>
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxItem value="Help">"Help"</ComboboxItem>
                        <ComboboxItem value="Contact">"Contact"</ComboboxItem>
                    </ComboboxGroup>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-categories-with-separators>

// <combobox-clear-reset-button>
fn combobox_clear_reset_button() -> impl IntoView {
    view! {
        <Combobox default_value=&["System"]>
            <ComboboxInput label="Theme" placeholder="Select a theme" show_clear=true />
            <ComboboxContent>
                <ComboboxEmpty>"No themes found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Light">"Light"</ComboboxItem>
                    <ComboboxItem value="Dark">"Dark"</ComboboxItem>
                    <ComboboxItem value="System">"System"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-clear-reset-button>

// <combobox-collapsible-groups>
fn combobox_collapsible_groups() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a person" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Engineering", true, ["Ada Lindqvist", "Marcus Oyelaran"]), ("Marketing", false, ["Priya Raman", "Hayden Bleasel"])]
                        .map(|(department, open, people)| view! {
                            <ComboboxGroup>
                                <Collapsible default_open=open>
                                    <CollapsibleTrigger class="group flex w-full cursor-pointer items-center justify-between px-2 py-1.5 text-xs font-medium text-muted-foreground outline-none [&_svg]:size-3">
                                        {department}
                                        <span class="flex transition-transform group-aria-expanded:rotate-180"><Icon d=CHEVRON_DOWN /></span>
                                    </CollapsibleTrigger>
                                    <CollapsibleContent>
                                        {people.map(|person| view! { <ComboboxItem value=person>{person}</ComboboxItem> }).collect_view()}
                                    </CollapsibleContent>
                                </Collapsible>
                            </ComboboxGroup>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-collapsible-groups>

// <combobox-color-coded-items>
fn combobox_color_coded_items() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a label" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Bug", "bg-red-500"), ("Feature", "bg-blue-500"), ("Improvement", "bg-emerald-500"), ("Documentation", "bg-amber-500"), ("Question", "bg-purple-500")]
                        .map(|(label, dot)| view! {
                            <ComboboxItem value=label>
                                <span class=format!("size-2 shrink-0 rounded-full {dot}") aria-hidden="true"></span>
                                {label}
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-color-coded-items>

// <combobox-create-new-option-inline>
fn combobox_create_new_option_inline() -> impl IntoView {
    let tags = RwSignal::new(vec!["Design".to_string(), "Development".to_string(), "Marketing".to_string()]);
    let draft = RwSignal::new(String::new());
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a tag" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <For each=move || tags.get() key=|tag| tag.clone() let:tag>
                        <ComboboxItem value=tag.clone()>{tag.clone()}</ComboboxItem>
                    </For>
                </ComboboxList>
                <form
                    class="flex gap-2 border-t border-border p-2"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        let name = draft.get().trim().to_string();
                        if !name.is_empty() && !tags.with(|tags| tags.contains(&name)) {
                            tags.update(|tags| tags.push(name));
                        }
                        draft.set(String::new());
                    }
                >
                    <Input class="h-8" attr:aria-label="New tag" attr:placeholder="New tag" prop:value=move || draft.get() on:input=move |ev| draft.set(event_target_value(&ev)) />
                    <Button attr:r#type="submit" size=Size::Sm variant=Variant::Outline><Icon d=PLUS />"Create"</Button>
                </form>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-create-new-option-inline>

// <combobox-disabled-state>
fn combobox_disabled_state() -> impl IntoView {
    view! {
        <Combobox default_value=&["Option 1"] disabled=true>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select an option" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Option 1">"Option 1"</ComboboxItem>
                    <ComboboxItem value="Option 2">"Option 2"</ComboboxItem>
                    <ComboboxItem value="Option 3">"Option 3"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-disabled-state>

// <combobox-empty-state-with-action>
fn combobox_empty_state_with_action() -> impl IntoView {
    let list = RwSignal::new(Vec::<&'static str>::new());
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select an item" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"Nothing matches."</ComboboxEmpty>
                <ComboboxList>
                    <Show
                        when=move || !list.with(Vec::is_empty)
                        fallback=move || view! {
                            <div class="flex flex-col items-center gap-3 p-6 text-center text-sm">
                                <p class="text-muted-foreground">"No items yet."</p>
                                <Button size=Size::Sm on:click=move |_| list.set(vec!["Item 1", "Item 2", "Item 3"])><Icon d=PLUS />"Create Item"</Button>
                            </div>
                        }
                    >
                        {move || list.get().into_iter().map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                    </Show>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-empty-state-with-action>

// <combobox-error-state-with-retry>
fn combobox_error_state_with_retry() -> impl IntoView {
    let loaded = RwSignal::new(false);
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select an option" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <Show
                        when=move || loaded.get()
                        fallback=move || view! {
                            <div class="flex flex-col items-center gap-2 p-6 text-center text-sm" role="alert">
                                <span class="flex text-destructive [&_svg]:size-5"><Icon d=TRIANGLE_ALERT /></span>
                                <p class="font-medium">"Failed to load"</p>
                                <p class="text-muted-foreground">"Could not fetch data."</p>
                                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| loaded.set(true)>"Retry"</Button>
                            </div>
                        }
                    >
                        <ComboboxItem value="Option 1">"Option 1"</ComboboxItem>
                        <ComboboxItem value="Option 2">"Option 2"</ComboboxItem>
                        <ComboboxItem value="Option 3">"Option 3"</ComboboxItem>
                    </Show>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-error-state-with-retry>

// <combobox-favorites-all-items>
fn combobox_favorites_all_items() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a tool" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxGroup>
                        <ComboboxLabel>"Favorites"</ComboboxLabel>
                        {["VS Code", "Figma"].map(|tool| view! { <ComboboxItem value=tool><span class="flex text-amber-500 [&_svg]:size-3.5 [&_svg]:fill-current"><Icon d=STAR /></span>{tool}</ComboboxItem> }).collect_view()}
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxLabel>"All Tools"</ComboboxLabel>
                        {["Slack", "Notion", "GitHub", "Linear"].map(|tool| view! { <ComboboxItem value=tool>{tool}</ComboboxItem> }).collect_view()}
                    </ComboboxGroup>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-favorites-all-items>

// <combobox-full-width-variant>
fn combobox_full_width_variant() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <Combobox>
                <ComboboxTrigger class="w-full">
                    <ComboboxValue placeholder="Select a country" />
                </ComboboxTrigger>
                <ComboboxContent>
                    <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                    <ComboboxEmpty>"No results found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="United States">"United States"</ComboboxItem>
                        <ComboboxItem value="United Kingdom">"United Kingdom"</ComboboxItem>
                        <ComboboxItem value="Canada">"Canada"</ComboboxItem>
                        <ComboboxItem value="Australia">"Australia"</ComboboxItem>
                        <ComboboxItem value="Germany">"Germany"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </div>
    }
}
// </combobox-full-width-variant>

// <combobox-groups-with-item-counts>
fn combobox_groups_with_item_counts() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select a role" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Development", ["Frontend Developer", "Backend Developer", "DevOps Engineer"].as_slice()), ("Design", ["UI Designer", "UX Researcher"].as_slice()), ("Management", ["Product Manager", "Engineering Manager", "Team Lead"].as_slice())]
                        .map(|(heading, roles)| view! {
                            <ComboboxGroup>
                                <ComboboxLabel class="flex justify-between">{heading}<span class="tabular-nums">{roles.len()}</span></ComboboxLabel>
                                {roles.iter().map(|&role| view! { <ComboboxItem value=role>{role}</ComboboxItem> }).collect_view()}
                            </ComboboxGroup>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-groups-with-item-counts>

// <combobox-items-with-action-buttons>
fn combobox_items_with_action_buttons() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select a repository" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {["kiln/ui", "kiln/docs", "kiln/examples"]
                        .map(|repo| view! {
                            <ComboboxItem value=repo>
                                {repo}
                                <a
                                    href="#"
                                    class="ms-auto flex rounded-sm p-1 text-muted-foreground hover:bg-background hover:text-foreground [&_svg]:size-3.5"
                                    aria-label=format!("Open {repo}")
                                    on:click=|ev| ev.stop_propagation()
                                    on:pointerdown=|ev| ev.stop_propagation()
                                >
                                    <Icon d=EXTERNAL_LINK />
                                </a>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-action-buttons>

// <combobox-items-with-avatars>
fn combobox_items_with_avatars() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a person" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {["Ada Lindqvist", "Marcus Oyelaran", "Priya Raman", "Hayden Bleasel"]
                        .map(|person| view! {
                            <ComboboxItem value=person>
                                <Avatar class="size-5">
                                    <AvatarImage alt="" src=format!("https://avatar.vercel.sh/{person}") />
                                    <AvatarFallback>{&person[..1]}</AvatarFallback>
                                </Avatar>
                                {person}
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-avatars>

// <combobox-items-with-descriptions>
fn combobox_items_with_descriptions() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select an integration" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("GitHub", "Sync issues and pull requests."), ("Slack", "Post updates to a channel."), ("Notion", "Link pages and databases.")]
                        .map(|(name, line)| view! {
                            <ComboboxItem value=name>
                                <span class="flex flex-col">
                                    <span class="font-medium">{name}</span>
                                    <span class="text-xs text-muted-foreground">{line}</span>
                                </span>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-descriptions>

// <combobox-items-with-icons-and-descriptions>
fn combobox_items_with_icons_and_descriptions() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select a plan" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Basic", ZAP, "For one person getting started."), ("Pro", SPARKLES, "For a team that ships weekly."), ("Enterprise", BUILDING, "For the whole company.")]
                        .map(|(name, icon, line)| view! {
                            <ComboboxItem value=name>
                                <span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                                <span class="flex flex-col">
                                    <span class="font-medium">{name}</span>
                                    <span class="text-xs text-muted-foreground">{line}</span>
                                </span>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-icons-and-descriptions>

// <combobox-items-with-metadata>
fn combobox_items_with_metadata() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-72">
                <ComboboxValue placeholder="Select a member" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Ada Lindqvist", "ada@example.com", "Admin"), ("Marcus Oyelaran", "marcus@example.com", "Member"), ("Priya Raman", "priya@example.com", "Viewer")]
                        .map(|(name, email, role)| view! {
                            <ComboboxItem value=name>
                                <Avatar class="size-6">
                                    <AvatarImage alt="" src=format!("https://avatar.vercel.sh/{email}") />
                                    <AvatarFallback>{&name[..1]}</AvatarFallback>
                                </Avatar>
                                <span class="flex min-w-0 flex-col">
                                    <span class="font-medium">{name}</span>
                                    <span class="truncate text-xs text-muted-foreground">{email}</span>
                                </span>
                                <span class="ms-auto text-xs text-muted-foreground">{role}</span>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-metadata>

// <combobox-items-with-status-indicators>
fn combobox_items_with_status_indicators() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-72">
                <ComboboxValue placeholder="Select a task" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Design the landing page", "Done"), ("Write the API docs", "In Progress"), ("Review pull requests", "To Do")]
                        .map(|(task, status)| view! {
                            <ComboboxItem value=task>
                                {task}
                                <Badge variant=if status == "Done" { BadgeVariant::Secondary } else { BadgeVariant::Outline } class="ms-auto">{status}</Badge>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-items-with-status-indicators>

// <combobox-keyboard-shortcuts-displayed>
fn combobox_keyboard_shortcuts_displayed() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Run a command" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Copy", "⌘C"), ("Paste", "⌘V"), ("Cut", "⌘X"), ("Undo", "⌘Z"), ("Redo", "⇧⌘Z")]
                        .map(|(command, keys)| view! {
                            <ComboboxItem value=command>
                                {command}
                                <Kbd class="ms-auto">{keys}</Kbd>
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-keyboard-shortcuts-displayed>

// <combobox-large-size-variant>
fn combobox_large_size_variant() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="h-11 w-64 text-base">
                <ComboboxValue placeholder="Select a priority" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Low">"Low"</ComboboxItem>
                    <ComboboxItem value="Medium">"Medium"</ComboboxItem>
                    <ComboboxItem value="High">"High"</ComboboxItem>
                    <ComboboxItem value="Urgent">"Urgent"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-large-size-variant>

// <combobox-loading-state>
fn combobox_loading_state() -> impl IntoView {
    let ready = RwSignal::new(false);
    let load = move || {
        if !ready.get_untracked() {
            set_timeout(move || ready.set(true), Duration::from_secs(2));
        }
    };
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56" on:click=move |_| load()>
                <ComboboxValue placeholder="Select an option" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {move || if ready.get() {
                        view! {
                            <ComboboxItem value="Option 1">"Option 1"</ComboboxItem>
                            <ComboboxItem value="Option 2">"Option 2"</ComboboxItem>
                            <ComboboxItem value="Option 3">"Option 3"</ComboboxItem>
                            <ComboboxItem value="Option 4">"Option 4"</ComboboxItem>
                        }.into_any()
                    } else {
                        view! {
                            <div class="flex flex-col gap-2 p-2" role="status" aria-label="Loading">
                                {(0..4).map(|_| view! { <Skeleton class="h-6 w-full" /> }).collect_view()}
                            </div>
                        }.into_any()
                    }}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-loading-state>

// <combobox-multiple-groups-with-labels>
fn combobox_multiple_groups_with_labels() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a technology" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxGroup>
                        <ComboboxLabel>"Frontend"</ComboboxLabel>
                        <ComboboxItem value="React">"React"</ComboboxItem>
                        <ComboboxItem value="Vue">"Vue"</ComboboxItem>
                        <ComboboxItem value="Angular">"Angular"</ComboboxItem>
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxLabel>"Backend"</ComboboxLabel>
                        <ComboboxItem value="Node.js">"Node.js"</ComboboxItem>
                        <ComboboxItem value="Python">"Python"</ComboboxItem>
                        <ComboboxItem value="Ruby">"Ruby"</ComboboxItem>
                    </ComboboxGroup>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-multiple-groups-with-labels>

// <combobox-multiple-items-with-badges>
fn combobox_multiple_items_with_badges() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Combobox multiple=true default_value=&["React", "Vue"]>
                <ComboboxChips>
                    <ComboboxChipsInput label="Frameworks" placeholder="Add framework" />
                </ComboboxChips>
                <ComboboxContent>
                    <ComboboxEmpty>"No frameworks found."</ComboboxEmpty>
                    <ComboboxList>
                        {["React", "Vue", "Angular", "Svelte", "Solid"].map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </div>
    }
}
// </combobox-multiple-items-with-badges>

// <combobox-nested-hierarchical-groups>
fn combobox_nested_hierarchical_groups() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select a country" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("North America", ["United States", "Canada", "Mexico"]), ("Europe", ["United Kingdom", "France", "Germany"]), ("Asia", ["Japan", "South Korea", "India"])]
                        .map(|(region, countries)| view! {
                            <ComboboxGroup>
                                <ComboboxLabel>{region}</ComboboxLabel>
                                {countries
                                    .map(|country| view! {
                                        <ComboboxItem value=country>
                                            <span class="ms-2 flex text-muted-foreground [&_svg]:size-3"><Icon d=CHEVRON_RIGHT /></span>
                                            {country}
                                        </ComboboxItem>
                                    })
                                    .collect_view()}
                            </ComboboxGroup>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-nested-hierarchical-groups>

// <combobox-no-results-variation>
fn combobox_no_results_variation() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a fruit" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search fruit..." show_trigger=false />
                <ComboboxEmpty class="flex flex-col items-center gap-1 py-6">
                    <span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=SEARCH /></span>
                    <span class="font-medium">"No results"</span>
                    <span class="text-xs text-muted-foreground">"Try another fruit."</span>
                </ComboboxEmpty>
                <ComboboxList>
                    {["Apple", "Banana", "Cherry", "Grape", "Orange"].map(|fruit| view! { <ComboboxItem value=fruit>{fruit}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-no-results-variation>

// <combobox-read-only-view-mode>
fn combobox_read_only_view_mode() -> impl IntoView {
    view! {
        <div class="flex flex-col gap-2">
            <Combobox default_value=&["Option 2"] disabled=true>
                <ComboboxTrigger class="w-56 opacity-100!">
                    <span class="flex items-center gap-2 [&_svg]:size-4 [&_svg]:text-muted-foreground"><Icon d=EYE /><ComboboxValue placeholder="No value" /></span>
                </ComboboxTrigger>
                <ComboboxContent>
                    <ComboboxList>
                        <ComboboxItem value="Option 1">"Option 1"</ComboboxItem>
                        <ComboboxItem value="Option 2">"Option 2"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <p class="text-xs text-muted-foreground">"This value is read-only and cannot be changed."</p>
        </div>
    }
}
// </combobox-read-only-view-mode>

// <combobox-recent-selections-section>
fn combobox_recent_selections_section() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Open a file" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search files..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxGroup>
                        <ComboboxLabel>"Recent"</ComboboxLabel>
                        <ComboboxItem value="package.json">"package.json"</ComboboxItem>
                        <ComboboxItem value="index.tsx">"index.tsx"</ComboboxItem>
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxLabel>"All Files"</ComboboxLabel>
                        <ComboboxItem value="README.md">"README.md"</ComboboxItem>
                        <ComboboxItem value="tsconfig.json">"tsconfig.json"</ComboboxItem>
                        <ComboboxItem value="styles.css">"styles.css"</ComboboxItem>
                        <ComboboxItem value="app.tsx">"app.tsx"</ComboboxItem>
                    </ComboboxGroup>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-recent-selections-section>

// <combobox-recent-vs-all-items>
fn combobox_recent_vs_all_items() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a project" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxGroup>
                        <ComboboxLabel>"Recent"</ComboboxLabel>
                        <ComboboxItem value="Project Alpha">"Project Alpha"</ComboboxItem>
                        <ComboboxItem value="Project Beta">"Project Beta"</ComboboxItem>
                        <ComboboxSeparator />
                    </ComboboxGroup>
                    <ComboboxGroup>
                        <ComboboxLabel>"All Projects"</ComboboxLabel>
                        <ComboboxItem value="Project Gamma">"Project Gamma"</ComboboxItem>
                        <ComboboxItem value="Project Delta">"Project Delta"</ComboboxItem>
                        <ComboboxItem value="Project Epsilon">"Project Epsilon"</ComboboxItem>
                    </ComboboxGroup>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-recent-vs-all-items>

// <combobox-selected-items-list-below>
fn combobox_selected_items_list_below() -> impl IntoView {
    let topics = RwSignal::new(vec!["Frontend".to_string(), "Backend".to_string()]);
    view! {
        <div class="flex w-64 flex-col gap-3">
            <Combobox multiple=true value=topics on_value_change=Callback::new(move |next| topics.set(next))>
                <ComboboxTrigger class="w-full">
                    {move || format!("{} selected", topics.with(Vec::len))}
                </ComboboxTrigger>
                <ComboboxContent>
                    <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                    <ComboboxEmpty>"No results found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Frontend">"Frontend"</ComboboxItem>
                        <ComboboxItem value="Backend">"Backend"</ComboboxItem>
                        <ComboboxItem value="DevOps">"DevOps"</ComboboxItem>
                        <ComboboxItem value="Design">"Design"</ComboboxItem>
                        <ComboboxItem value="Testing">"Testing"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <div class="flex flex-wrap gap-1" aria-live="polite">
                <For each=move || topics.get() key=|topic| topic.clone() let:topic>
                    <Badge variant=BadgeVariant::Secondary>{topic}</Badge>
                </For>
            </div>
        </div>
    }
}
// </combobox-selected-items-list-below>

// <combobox-simple-single-select>
fn combobox_simple_single_select() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a framework" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search framework..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
                    <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
                    <ComboboxItem value="Nuxt.js">"Nuxt.js"</ComboboxItem>
                    <ComboboxItem value="Remix">"Remix"</ComboboxItem>
                    <ComboboxItem value="Astro">"Astro"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-simple-single-select>

// <combobox-small-size-variant>
fn combobox_small_size_variant() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="h-8 w-40 text-xs">
                <ComboboxValue placeholder="Status" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Active">"Active"</ComboboxItem>
                    <ComboboxItem value="Pending">"Pending"</ComboboxItem>
                    <ComboboxItem value="Archived">"Archived"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-small-size-variant>

// <combobox-with-checkboxes-visible>
fn combobox_with_checkboxes_visible() -> impl IntoView {
    let picked = RwSignal::new(Vec::<String>::new());
    view! {
        <Combobox multiple=true value=picked on_value_change=Callback::new(move |next| picked.set(next))>
            <ComboboxTrigger class="w-56">
                {move || match picked.with(Vec::len) { 0 => "Select categories".to_string(), n => format!("{n} selected") }}
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {["Electronics", "Clothing", "Books", "Home", "Sports"]
                        .map(|category| view! {
                            <ComboboxItem value=category>
                                <span
                                    aria-hidden="true"
                                    class="flex size-4 shrink-0 items-center justify-center rounded-[4px] border border-input [&_svg]:size-3"
                                    class=("border-primary bg-primary text-primary-foreground", move || picked.with(|picked| picked.iter().any(|value| value == category)))
                                >
                                    <Show when=move || picked.with(|picked| picked.iter().any(|value| value == category))><Icon d=CHECK /></Show>
                                </span>
                                {category}
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-checkboxes-visible>

// <combobox-with-clear-all-functionality>
fn combobox_with_clear_all_functionality() -> impl IntoView {
    let colors = RwSignal::new(vec!["Red".to_string(), "Blue".to_string()]);
    view! {
        <div class="flex items-center gap-2">
            <Combobox multiple=true value=colors on_value_change=Callback::new(move |next| colors.set(next))>
                <ComboboxTrigger class="w-56">
                    {move || colors.with(|colors| if colors.is_empty() { "Select colors".to_string() } else { colors.join(", ") })}
                </ComboboxTrigger>
                <ComboboxContent>
                    <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                    <ComboboxEmpty>"No results found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="Red">"Red"</ComboboxItem>
                        <ComboboxItem value="Blue">"Blue"</ComboboxItem>
                        <ComboboxItem value="Green">"Green"</ComboboxItem>
                        <ComboboxItem value="Yellow">"Yellow"</ComboboxItem>
                        <ComboboxItem value="Purple">"Purple"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <Show when=move || !colors.with(Vec::is_empty)>
                <Button variant=Variant::Ghost size=Size::Icon attr:aria-label="Clear all colors" on:click=move |_| colors.set(Vec::new())><Icon d=X /></Button>
            </Show>
        </div>
    }
}
// </combobox-with-clear-all-functionality>

// <combobox-with-default-selected-value>
fn combobox_with_default_selected_value() -> impl IntoView {
    view! {
        <Combobox default_value=&["English"]>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a language" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="English">"English"</ComboboxItem>
                    <ComboboxItem value="Spanish">"Spanish"</ComboboxItem>
                    <ComboboxItem value="French">"French"</ComboboxItem>
                    <ComboboxItem value="German">"German"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-default-selected-value>

// <combobox-with-disabled-items>
fn combobox_with_disabled_items() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a service" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Basic">"Basic"</ComboboxItem>
                    <ComboboxItem value="Standard">"Standard"</ComboboxItem>
                    <ComboboxItem value="Premium" disabled=true>"Premium"</ComboboxItem>
                    <ComboboxItem value="Enterprise" disabled=true>"Enterprise"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-disabled-items>

// <combobox-with-footer-actions>
fn combobox_with_footer_actions() -> impl IntoView {
    view! {
        <Combobox default_value=&["Personal Workspace"]>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select a workspace" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Personal Workspace">"Personal Workspace"</ComboboxItem>
                    <ComboboxItem value="Acme Inc">"Acme Inc"</ComboboxItem>
                    <ComboboxItem value="Studio">"Studio"</ComboboxItem>
                </ComboboxList>
                <div class="border-t border-border p-1">
                    <Button variant=Variant::Ghost size=Size::Sm class="w-full justify-start"><Icon d=SETTINGS />"Manage Workspaces"</Button>
                </div>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-footer-actions>

// <combobox-with-item-count-in-trigger>
fn combobox_with_item_count_in_trigger() -> impl IntoView {
    let skills = RwSignal::new(vec!["JavaScript".to_string(), "TypeScript".to_string()]);
    view! {
        <Combobox multiple=true value=skills on_value_change=Callback::new(move |next| skills.set(next))>
            <ComboboxTrigger class="w-56">
                {move || match skills.with(Vec::len) { 0 => "Select skills".to_string(), 1 => "1 skill selected".to_string(), n => format!("{n} skills selected") }}
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="JavaScript">"JavaScript"</ComboboxItem>
                    <ComboboxItem value="TypeScript">"TypeScript"</ComboboxItem>
                    <ComboboxItem value="Rust">"Rust"</ComboboxItem>
                    <ComboboxItem value="Python">"Python"</ComboboxItem>
                    <ComboboxItem value="Go">"Go"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-item-count-in-trigger>

// <combobox-with-item-icons>
fn combobox_with_item_icons() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-56">
                <ComboboxValue placeholder="Select a platform" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Web", GLOBE), ("Mobile", PHONE), ("GitHub", BRANCH)]
                        .map(|(platform, icon)| view! {
                            <ComboboxItem value=platform>
                                <span class="flex text-muted-foreground [&_svg]:size-4"><Icon d=icon /></span>
                                {platform}
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-item-icons>

// <combobox-with-max-selections-limit>
fn combobox_with_max_selections_limit() -> impl IntoView {
    let chosen = RwSignal::new(Vec::<String>::new());
    view! {
        <Combobox multiple=true value=chosen on_value_change=Callback::new(move |next| chosen.set(next))>
            <ComboboxTrigger class="w-56">
                {move || format!("{}/3 interests", chosen.with(Vec::len))}
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {["Music", "Travel", "Cooking", "Reading", "Gaming", "Sports"]
                        .map(|interest| view! {
                            <ComboboxItem value=interest disabled=Signal::derive(move || chosen.with(|chosen| chosen.len() >= 3 && !chosen.iter().any(|value| value == interest)))>
                                {interest}
                            </ComboboxItem>
                        })
                        .collect_view()}
                </ComboboxList>
                <Show when=move || chosen.with(|chosen| chosen.len() >= 3)>
                    <p class="border-t border-border p-2 text-xs text-muted-foreground" role="status">"Maximum of 3 reached."</p>
                </Show>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-max-selections-limit>

// <combobox-with-quick-filters>
fn combobox_with_quick_filters() -> impl IntoView {
    let filter = RwSignal::new("All");
    view! {
        <Combobox>
            <ComboboxTrigger class="w-72">
                <ComboboxValue placeholder="Select an issue" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <div class="flex gap-1 border-b border-border p-2" role="group" aria-label="Kind">
                    {["All", "Bugs", "Features", "Docs"]
                        .map(|kind| view! {
                            <Button variant=Variant::Outline size=Size::Xs class="aria-pressed:bg-muted" attr:aria-pressed=move || (filter.get() == kind).to_string() on:click=move |_| filter.set(kind)>{kind}</Button>
                        })
                        .collect_view()}
                </div>
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    {[("Login fails on Safari", "Bugs"), ("Crash when uploading", "Bugs"), ("Dark mode", "Features"), ("Export to CSV", "Features"), ("Update the README", "Docs")]
                        .map(|(issue, kind)| view! {
                            <Show when=move || filter.get() == "All" || filter.get() == kind>
                                <ComboboxItem value=issue>{issue}<span class="ms-auto text-xs text-muted-foreground">{kind}</span></ComboboxItem>
                            </Show>
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-quick-filters>

// <combobox-with-select-all-option>
fn combobox_with_select_all_option() -> impl IntoView {
    const ALL: [&str; 4] = ["Read", "Write", "Delete", "Admin"];
    let granted = RwSignal::new(Vec::<String>::new());
    view! {
        <Combobox multiple=true value=granted on_value_change=Callback::new(move |next| granted.set(next))>
            <ComboboxTrigger class="w-56">
                {move || match granted.with(Vec::len) { 0 => "Select permissions".to_string(), n => format!("{n} of 4 selected") }}
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                <div class="border-b border-border p-1">
                    <Button
                        variant=Variant::Ghost
                        size=Size::Sm
                        class="w-full justify-start"
                        on:click=move |_| granted.update(|granted| *granted = if granted.len() == 4 { Vec::new() } else { ALL.map(String::from).to_vec() })
                    >
                        {move || if granted.with(|granted| granted.len() == 4) { "Clear All" } else { "Select All" }}
                    </Button>
                </div>
                <ComboboxEmpty>"No results found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="Read">"Read"</ComboboxItem>
                    <ComboboxItem value="Write">"Write"</ComboboxItem>
                    <ComboboxItem value="Delete">"Delete"</ComboboxItem>
                    <ComboboxItem value="Admin">"Admin"</ComboboxItem>
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </combobox-with-select-all-option>

// <combobox-with-validation-feedback>
fn combobox_with_validation_feedback() -> impl IntoView {
    let currency = RwSignal::new(Vec::<String>::new());
    view! {
        <div class="flex flex-col gap-1.5">
            <Combobox value=currency on_value_change=Callback::new(move |next| currency.set(next)) invalid=Signal::derive(move || currency.with(Vec::is_empty))>
                <ComboboxTrigger class="w-56 aria-invalid:border-destructive" attr:aria-invalid=move || currency.with(Vec::is_empty).then_some("true")>
                    <ComboboxValue placeholder="Select a currency" />
                </ComboboxTrigger>
                <ComboboxContent>
                    <ComboboxInput label="Search" placeholder="Search..." show_trigger=false />
                    <ComboboxEmpty>"No results found."</ComboboxEmpty>
                    <ComboboxList>
                        <ComboboxItem value="USD">"USD"</ComboboxItem>
                        <ComboboxItem value="EUR">"EUR"</ComboboxItem>
                        <ComboboxItem value="GBP">"GBP"</ComboboxItem>
                        <ComboboxItem value="JPY">"JPY"</ComboboxItem>
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <Show when=move || currency.with(Vec::is_empty)>
                <p class="text-sm text-destructive" role="alert">"Please select a currency."</p>
            </Show>
        </div>
    }
}
// </combobox-with-validation-feedback>
