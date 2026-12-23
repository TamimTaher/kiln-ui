//! Examples of Button Group: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, ARCHIVE, ARROW_DOWN, ARROW_UP, BELL, BOLD, CHART_COLUMN, CHECK, CHEVRON_DOWN, CHEVRON_LEFT, CHEVRON_RIGHT, CLIPBOARD_PASTE, COLUMNS, COPY, DOWNLOAD, ELLIPSIS, FLAG, FORK, HEART, ITALIC, LAYOUT_GRID, LIST, LIST_ORDERED, MESSAGE_CIRCLE, MESSAGE_SQUARE, MINUS, PAUSE, PENCIL, PIE_CHART, PLAY, PLUS, REDO, REPLY, SCISSORS, SHARE, SHOPPING_CART, SKIP_BACK, SKIP_FORWARD, STAR, STRIKETHROUGH, TRASH, TRENDING_UP, UNDERLINE, UNDO, VOLUME_1, VOLUME_2, VOLUME_OFF, ZOOM_IN, ZOOM_OUT};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::button_group::{ButtonGroup, ButtonGroupSeparator, ButtonGroupText, Orientation};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger, ItemVariant};
use crate::ui::input::Input;
use crate::ui::kbd::Kbd;
use crate::ui::select::Select;
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "button-group",
    title: "Button Group",
    summary: "Buttons joined into one control: choices where one is pressed, toolbars, steppers and split buttons, counts and badges, and controls for media, maps, charts and paging.",
    examples: &[
        ("basic-button-group", "Basic Button Group", "Standard", "Three outline buttons joined into one, then a small pair and a large pair."),
        ("button-group-bulk-actions", "Bulk Actions", "Actions", "Actions for a selection of rows, plain and then with the number each would touch."),
        ("button-group-variants", "Button Group Variants", "Standard", "Two groups of editing actions: the clipboard in one, undo and redo in the other."),
        ("button-group-with-select", "Button Group with Select", "Advanced", "A select joined to the front of a field: a country code before a phone number, and a scheme before a web address."),
        ("button-group-carousel-controls", "Carousel Controls", "Navigation", "Controls for five slides: previous, a dot for each, and next, with a line that reads the position back."),
        ("button-group-cart-button", "Cart Button", "Badges", "A cart button with a count badge, joined to the total; then the same as an icon with the number of items."),
        ("button-group-chart-controls", "Chart Controls", "Display", "A chart type to choose, as words and again as icons. Both rows show the same choice."),
        ("button-group-comment-actions", "Comment Actions", "Actions", "What you can do to a comment, as quiet ghost buttons, and again as icons only."),
        ("button-group-contextual-toolbar", "Contextual Toolbar", "Patterns", "A formatting bar that shows only while some of the sentence is selected."),
        ("button-group-date-selector", "Date Selector", "Forms", "Preset ranges to choose from, in two groups that share one choice."),
        ("button-group-density-controls", "Density Controls", "Display", "How tightly to pack a list, as words and as letters. Both rows show the same choice."),
        ("button-group-file-operations", "File Operations", "Actions", "Four things to do with a file, with labels and again as icons only."),
        ("button-group-filter-chips", "Filter Chips", "Interactive", "Filters where several can be on at once. Each button stays pressed until it is pressed again."),
        ("button-group-keyboard-shortcuts", "Keyboard Shortcuts", "Patterns", "Buttons that show their shortcut after the label, in a row and in a column."),
        ("button-group-like-with-count", "Like with Count", "Badges", "A Like button joined to its count: with a label, as an icon, and filled once you've liked it."),
        ("button-group-loading-states", "Loading States", "Patterns", "Each button shows that it is working for two seconds after a press. In the second group, one press locks them all."),
        ("button-group-map-controls", "Map Controls", "Display", "Map layers to choose from, in two groups that share one choice."),
        ("button-group-messages-and-followers", "Messages and Followers", "Badges", "A Messages button with an unread badge, then Follow and Following, each joined to a count."),
        ("nested-button-groups", "Nested Button Groups", "Standard", "Groups inside a group: Bold stays joined to Italic, then a gap, then Underline joined to Strikethrough."),
        ("button-group-notifications-button", "Notifications Button", "Badges", "Two bell buttons in one group, each with a count badge. The second has passed 99."),
        ("button-group-overflow-menu", "Overflow Menu", "Patterns", "Two actions kept in view, and the rest behind a More button at the end of the group."),
        ("button-group-pagination", "Pagination", "Navigation", "Paging as a button group: Previous and Next around five page numbers, and a compact form that only reads the page back."),
        ("button-group-playback-speed", "Playback Speed", "Media", "How fast to play, as rates and as words. Both rows show the same choice."),
        ("button-group-player-controls", "Player Controls", "Media", "Previous, play or pause, and next, as icons and as words. Both rows share whether it is playing."),
        ("button-group-priority-selector", "Priority Selector", "Forms", "A priority to choose, as words and as P1 to P4. Both rows show the same choice."),
        ("button-group-quantity-picker", "Quantity Picker", "Forms", "A count between a minus and a plus. Minus turns off at zero."),
        ("button-group-rich-text-toolbar", "Rich Text Toolbar", "Advanced", "An editor's toolbar in three groups. Bold, Italic and Underline stay pressed; the alignment and list buttons are plain."),
        ("button-group-segmented-control", "Segmented Control", "Interactive", "Ghost segments in a muted track. Each row keeps its own choice."),
        ("button-group-social-actions", "Social Actions", "Actions", "Like, Comment and Share with labels, and again as icons only."),
        ("button-group-sort-controls", "Sort Controls", "Interactive", "A field to sort by. Pressing the current one again flips its arrow; the second row is a plain choice."),
        ("button-group-split-button-with-dropdown", "Split Button with Dropdown", "Advanced", "Two split buttons. The label does the main thing; the chevron beside it opens a short menu of the others."),
        ("button-group-status-selector", "Status Selector", "Forms", "A status to choose, in two groups that share one choice."),
        ("stepper-button-group", "Stepper Button Group", "Advanced", "A number field between a minus and a plus. One steps by 1, the other by 10; both can also be typed in."),
        ("button-group-timeline-controls", "Timeline Controls", "Display", "A span of time to show, in two groups: by name, and by shorthand."),
        ("vertical-button-group", "Vertical Button Group", "Standard", "Buttons joined top to bottom, in two columns."),
        ("button-group-view-switcher", "View Switcher", "Interactive", "A way to lay out a list, as words and as icons. Both rows show the same choice."),
        ("button-group-volume-controls", "Volume Controls", "Media", "Mute, down and up, with a line that reads the level back, or says Muted."),
        ("button-group-wizard-steps", "Wizard Steps", "Navigation", "Back and Next around the name of the current step, in a wizard of four."),
        ("button-group-zoom-controls", "Zoom Controls", "Media", "Zoom out and in by 25 between 25% and 400%, with Reset and Fit that both go back to 100%."),
    ],
    source: include_str!("button_group.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "basic-button-group" => basic_button_group().into_any(),
        "button-group-bulk-actions" => button_group_bulk_actions().into_any(),
        "button-group-variants" => button_group_variants().into_any(),
        "button-group-with-select" => button_group_with_select().into_any(),
        "button-group-carousel-controls" => button_group_carousel_controls().into_any(),
        "button-group-cart-button" => button_group_cart_button().into_any(),
        "button-group-chart-controls" => button_group_chart_controls().into_any(),
        "button-group-comment-actions" => button_group_comment_actions().into_any(),
        "button-group-contextual-toolbar" => button_group_contextual_toolbar().into_any(),
        "button-group-date-selector" => button_group_date_selector().into_any(),
        "button-group-density-controls" => button_group_density_controls().into_any(),
        "button-group-file-operations" => button_group_file_operations().into_any(),
        "button-group-filter-chips" => button_group_filter_chips().into_any(),
        "button-group-keyboard-shortcuts" => button_group_keyboard_shortcuts().into_any(),
        "button-group-like-with-count" => button_group_like_with_count().into_any(),
        "button-group-loading-states" => button_group_loading_states().into_any(),
        "button-group-map-controls" => button_group_map_controls().into_any(),
        "button-group-messages-and-followers" => button_group_messages_and_followers().into_any(),
        "nested-button-groups" => nested_button_groups().into_any(),
        "button-group-notifications-button" => button_group_notifications_button().into_any(),
        "button-group-overflow-menu" => button_group_overflow_menu().into_any(),
        "button-group-pagination" => button_group_pagination().into_any(),
        "button-group-playback-speed" => button_group_playback_speed().into_any(),
        "button-group-player-controls" => button_group_player_controls().into_any(),
        "button-group-priority-selector" => button_group_priority_selector().into_any(),
        "button-group-quantity-picker" => button_group_quantity_picker().into_any(),
        "button-group-rich-text-toolbar" => button_group_rich_text_toolbar().into_any(),
        "button-group-segmented-control" => button_group_segmented_control().into_any(),
        "button-group-social-actions" => button_group_social_actions().into_any(),
        "button-group-sort-controls" => button_group_sort_controls().into_any(),
        "button-group-split-button-with-dropdown" => button_group_split_button_with_dropdown().into_any(),
        "button-group-status-selector" => button_group_status_selector().into_any(),
        "stepper-button-group" => stepper_button_group().into_any(),
        "button-group-timeline-controls" => button_group_timeline_controls().into_any(),
        "vertical-button-group" => vertical_button_group().into_any(),
        "button-group-view-switcher" => button_group_view_switcher().into_any(),
        "button-group-volume-controls" => button_group_volume_controls().into_any(),
        "button-group-wizard-steps" => button_group_wizard_steps().into_any(),
        "button-group-zoom-controls" => button_group_zoom_controls().into_any(),
        _ => ().into_any(),
    }
}

// <basic-button-group>
fn basic_button_group() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Position">
                <Button variant=Variant::Outline>"Left"</Button>
                <Button variant=Variant::Outline>"Middle"</Button>
                <Button variant=Variant::Outline>"Right"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Small pair">
                <Button variant=Variant::Outline size=Size::Sm>"Small"</Button>
                <Button variant=Variant::Outline size=Size::Sm>"Pair"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Large pair">
                <Button variant=Variant::Outline size=Size::Lg>"Large"</Button>
                <Button variant=Variant::Outline size=Size::Lg>"Pair"</Button>
            </ButtonGroup>
        </div>
    }
}
// </basic-button-group>

// <button-group-bulk-actions>
fn button_group_bulk_actions() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Bulk actions">
                <Button variant=Variant::Outline><Icon d=CHECK attr:data-icon="inline-start" />"Select All"</Button>
                <Button variant=Variant::Outline><Icon d=TRASH attr:data-icon="inline-start" />"Delete"</Button>
                <Button variant=Variant::Outline><Icon d=ARCHIVE attr:data-icon="inline-start" />"Archive"</Button>
                <Button variant=Variant::Outline>"Move"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Bulk actions with counts">
                <Button variant=Variant::Outline>"Select All (12)"</Button>
                <Button variant=Variant::Outline>"Delete (3)"</Button>
                <Button variant=Variant::Outline>"Archive (3)"</Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-bulk-actions>

// <button-group-variants>
fn button_group_variants() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Clipboard">
                <Button variant=Variant::Outline><Icon d=COPY attr:data-icon="inline-start" />"Copy"</Button>
                <Button variant=Variant::Outline><Icon d=CLIPBOARD_PASTE attr:data-icon="inline-start" />"Paste"</Button>
                <Button variant=Variant::Outline><Icon d=SCISSORS attr:data-icon="inline-start" />"Cut"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="History">
                <Button variant=Variant::Outline><Icon d=UNDO attr:data-icon="inline-start" />"Undo"</Button>
                <Button variant=Variant::Outline><Icon d=REDO attr:data-icon="inline-start" />"Redo"</Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-variants>

// <button-group-with-select>
fn button_group_with_select() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs flex-col gap-4">
            <ButtonGroup>
                <Select label="Country code" class="font-mono">
                    <option value="+1">"+1"</option>
                    <option value="+44">"+44"</option>
                    <option value="+49">"+49"</option>
                </Select>
                <Input attr:r#type="tel" attr:aria-label="Phone number" attr:placeholder="(555) 123-4567" />
            </ButtonGroup>
            <ButtonGroup>
                <Select label="Scheme" class="font-mono">
                    <option value="https://">"https://"</option>
                    <option value="http://">"http://"</option>
                </Select>
                <Input attr:aria-label="Address" attr:placeholder="example.com" />
            </ButtonGroup>
        </div>
    }
}
// </button-group-with-select>

// <button-group-carousel-controls>
fn button_group_carousel_controls() -> impl IntoView {
    let slide = RwSignal::new(0usize);
    view! {
        <div class="flex flex-col items-center gap-3">
            <ButtonGroup attr:aria-label="Slides">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Previous slide" on:click=move |_| slide.update(|slide| *slide = (*slide + 4) % 5)>
                    <Icon d=CHEVRON_LEFT />
                </Button>
                {(0..5)
                    .map(|n| view! {
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label=format!("Slide {}", n + 1) attr:aria-current=move || (slide.get() == n).then_some("true") on:click=move |_| slide.set(n)>
                            <span class="size-2 rounded-full bg-muted-foreground/40" class:bg-foreground=move || slide.get() == n></span>
                        </Button>
                    })
                    .collect_view()}
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Next slide" on:click=move |_| slide.update(|slide| *slide = (*slide + 1) % 5)>
                    <Icon d=CHEVRON_RIGHT />
                </Button>
            </ButtonGroup>
            <p class="text-sm tabular-nums text-muted-foreground" aria-live="polite">{move || format!("{} / 5", slide.get() + 1)}</p>
        </div>
    }
}
// </button-group-carousel-controls>

// <button-group-cart-button>
fn button_group_cart_button() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup>
                <Button variant=Variant::Outline class="relative">
                    <Icon d=SHOPPING_CART attr:data-icon="inline-start" />
                    "Cart"
                    <Badge class="absolute -end-1.5 -top-1.5 z-10 h-4 min-w-4 px-1 text-[10px] tabular-nums">"3"</Badge>
                </Button>
                <ButtonGroupText>"$127.50"</ButtonGroupText>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon class="relative" attr:aria-label="Cart, 5 items">
                    <Icon d=SHOPPING_CART />
                    <Badge class="absolute -end-1.5 -top-1.5 z-10 h-4 min-w-4 px-1 text-[10px] tabular-nums">"5"</Badge>
                </Button>
                <ButtonGroupText>"5 items"</ButtonGroupText>
            </ButtonGroup>
        </div>
    }
}
// </button-group-cart-button>

// <button-group-chart-controls>
fn button_group_chart_controls() -> impl IntoView {
    let chart = RwSignal::new("line");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Chart type">
                {[("line", "Line"), ("bar", "Bar"), ("pie", "Pie")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (chart.get() == value).to_string() on:click=move |_| chart.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Chart type">
                {[("line", TRENDING_UP, "Line"), ("bar", CHART_COLUMN, "Bar"), ("pie", PIE_CHART, "Pie")]
                    .map(|(value, icon, label)| view! {
                        <Button variant=Variant::Outline size=Size::Icon class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-label=label attr:aria-pressed=move || (chart.get() == value).to_string() on:click=move |_| chart.set(value)>
                            <Icon d=icon />
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-chart-controls>

// <button-group-comment-actions>
fn button_group_comment_actions() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Comment actions">
                <Button variant=Variant::Ghost><Icon d=REPLY attr:data-icon="inline-start" />"Reply"</Button>
                <Button variant=Variant::Ghost><Icon d=PENCIL attr:data-icon="inline-start" />"Edit"</Button>
                <Button variant=Variant::Ghost><Icon d=TRASH attr:data-icon="inline-start" />"Delete"</Button>
                <Button variant=Variant::Ghost><Icon d=FLAG attr:data-icon="inline-start" />"Report"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Comment actions">
                <Button variant=Variant::Ghost size=Size::Icon attr:aria-label="Reply"><Icon d=REPLY /></Button>
                <Button variant=Variant::Ghost size=Size::Icon attr:aria-label="Edit"><Icon d=PENCIL /></Button>
                <Button variant=Variant::Ghost size=Size::Icon attr:aria-label="Delete"><Icon d=TRASH /></Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-comment-actions>

// <button-group-contextual-toolbar>
fn button_group_contextual_toolbar() -> impl IntoView {
    let selecting = RwSignal::new(false);
    let check = move || selecting.set(window().get_selection().ok().flatten().is_some_and(|selection| !selection.is_collapsed()));
    view! {
        <div class="flex flex-col items-center gap-3">
            <div class="h-9">
                <Show when=move || selecting.get()>
                    <ButtonGroup attr:aria-label="Formatting">
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Bold"><Icon d=BOLD /></Button>
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Italic"><Icon d=ITALIC /></Button>
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Underline"><Icon d=UNDERLINE /></Button>
                    </ButtonGroup>
                </Show>
            </div>
            <p class="max-w-xs text-center text-sm" on:mouseup=move |_| check() on:keyup=move |_| check()>"Select some of this sentence to show the toolbar."</p>
        </div>
    }
}
// </button-group-contextual-toolbar>

// <button-group-date-selector>
fn button_group_date_selector() -> impl IntoView {
    let range = RwSignal::new("today");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Date range">
                {[("today", "Today"), ("yesterday", "Yesterday"), ("7d", "Last 7 Days"), ("custom", "Custom")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (range.get() == value).to_string() on:click=move |_| range.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Date range">
                {[("week", "This Week"), ("month", "This Month"), ("year", "This Year")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (range.get() == value).to_string() on:click=move |_| range.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-date-selector>

// <button-group-density-controls>
fn button_group_density_controls() -> impl IntoView {
    let density = RwSignal::new("comfortable");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Density">
                {[("compact", "Compact"), ("comfortable", "Comfortable"), ("spacious", "Spacious")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (density.get() == value).to_string() on:click=move |_| density.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Density">
                {[("compact", "S"), ("comfortable", "M"), ("spacious", "L")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (density.get() == value).to_string() on:click=move |_| density.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-density-controls>

// <button-group-file-operations>
fn button_group_file_operations() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="File operations">
                <Button variant=Variant::Outline><Icon d=DOWNLOAD attr:data-icon="inline-start" />"Download"</Button>
                <Button variant=Variant::Outline><Icon d=SHARE attr:data-icon="inline-start" />"Share"</Button>
                <Button variant=Variant::Outline><Icon d=PENCIL attr:data-icon="inline-start" />"Edit"</Button>
                <Button variant=Variant::Outline><Icon d=TRASH attr:data-icon="inline-start" />"Delete"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="File operations">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Download"><Icon d=DOWNLOAD /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Share"><Icon d=SHARE /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Edit"><Icon d=PENCIL /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Delete"><Icon d=TRASH /></Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-file-operations>

// <button-group-filter-chips>
fn button_group_filter_chips() -> impl IntoView {
    let on = RwSignal::new(vec!["Active", "Bug"]);
    view! {
        <div class="flex flex-col items-center gap-4">
            {[["All", "Active", "Pending", "Completed"].as_slice(), ["Bug", "Feature", "Enhancement"].as_slice()]
                .map(|filters| view! {
                    <ButtonGroup attr:aria-label="Filters">
                        {filters
                            .iter()
                            .map(|&filter| view! {
                                <Button
                                    variant=Variant::Outline
                                    class="aria-pressed:bg-muted aria-pressed:text-foreground"
                                    attr:aria-pressed=move || on.with(|on| on.contains(&filter)).to_string()
                                    on:click=move |_| on.update(|on| if on.contains(&filter) { on.retain(|other| *other != filter) } else { on.push(filter) })
                                >
                                    {filter}
                                </Button>
                            })
                            .collect_view()}
                    </ButtonGroup>
                })
                .collect_view()}
        </div>
    }
}
// </button-group-filter-chips>

// <button-group-keyboard-shortcuts>
fn button_group_keyboard_shortcuts() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            {[Orientation::Horizontal, Orientation::Vertical]
                .map(|orientation| view! {
                    <ButtonGroup orientation=orientation attr:aria-label="Actions">
                        {[("Copy", "⌘C"), ("Save", "⌘S"), ("Export", "⌘E")]
                            .map(|(label, keys)| view! { <Button variant=Variant::Outline class="justify-between gap-4">{label}<Kbd>{keys}</Kbd></Button> })
                            .collect_view()}
                    </ButtonGroup>
                })
                .collect_view()}
        </div>
    }
}
// </button-group-keyboard-shortcuts>

// <button-group-like-with-count>
fn button_group_like_with_count() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup>
                <Button variant=Variant::Outline><Icon d=HEART attr:data-icon="inline-start" />"Like"</Button>
                <ButtonGroupText>"1.2k"</ButtonGroupText>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Like"><Icon d=HEART /></Button>
                <ButtonGroupText>"342"</ButtonGroupText>
            </ButtonGroup>
            <ButtonGroup>
                <Button attr:aria-pressed="true"><Icon d=HEART attr:data-icon="inline-start" attr:class="fill-current" />"Liked"</Button>
                <ButtonGroupText>"1.2k"</ButtonGroupText>
            </ButtonGroup>
        </div>
    }
}
// </button-group-like-with-count>

// <button-group-loading-states>
fn button_group_loading_states() -> impl IntoView {
    let busy = RwSignal::new(None::<&'static str>);
    let locked = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Actions">
                {[("Copy", "Copying..."), ("Download", "Downloading..."), ("Share", "Sharing...")]
                    .map(|(label, pending)| view! {
                        <Button
                            variant=Variant::Outline
                            disabled=Signal::derive(move || busy.get() == Some(label))
                            on:click=move |_| {
                                busy.set(Some(label));
                                set_timeout(move || busy.set(None), Duration::from_secs(2));
                            }
                        >
                            {move || if busy.get() == Some(label) { pending } else { label }}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Locked actions">
                {["Save", "Publish", "Archive"]
                    .map(|label| view! {
                        <Button
                            variant=Variant::Outline
                            disabled=locked
                            on:click=move |_| {
                                locked.set(true);
                                set_timeout(move || locked.set(false), Duration::from_secs(2));
                            }
                        >
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-loading-states>

// <button-group-map-controls>
fn button_group_map_controls() -> impl IntoView {
    let layer = RwSignal::new("satellite");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Map layer">
                {[("satellite", "Satellite"), ("road", "Road"), ("terrain", "Terrain"), ("hybrid", "Hybrid")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (layer.get() == value).to_string() on:click=move |_| layer.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Map view">
                {[("road", "Map"), ("street", "Street")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (layer.get() == value).to_string() on:click=move |_| layer.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-map-controls>

// <button-group-messages-and-followers>
fn button_group_messages_and_followers() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup>
                <Button variant=Variant::Outline class="relative">
                    <Icon d=MESSAGE_SQUARE attr:data-icon="inline-start" />
                    "Messages"
                    <Badge class="absolute -end-1.5 -top-1.5 z-10 h-4 min-w-4 px-1 text-[10px] tabular-nums">"8"</Badge>
                </Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline>"Follow"</Button>
                <ButtonGroupText>"2.4k"</ButtonGroupText>
            </ButtonGroup>
            <ButtonGroup>
                <Button attr:aria-pressed="true">"Following"</Button>
                <ButtonGroupText>"2.4k"</ButtonGroupText>
            </ButtonGroup>
        </div>
    }
}
// </button-group-messages-and-followers>

// <nested-button-groups>
fn nested_button_groups() -> impl IntoView {
    view! {
        <ButtonGroup attr:aria-label="Formatting">
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Bold"><Icon d=BOLD /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Italic"><Icon d=ITALIC /></Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Underline"><Icon d=UNDERLINE /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Strikethrough"><Icon d=STRIKETHROUGH /></Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </nested-button-groups>

// <button-group-notifications-button>
fn button_group_notifications_button() -> impl IntoView {
    view! {
        <ButtonGroup>
            <Button variant=Variant::Outline size=Size::Icon class="relative" attr:aria-label="Notifications, 12 unread">
                <Icon d=BELL />
                <Badge class="absolute -end-1.5 -top-1.5 z-10 h-4 min-w-4 px-1 text-[10px] tabular-nums">"12"</Badge>
            </Button>
            <Button variant=Variant::Outline size=Size::Icon class="relative" attr:aria-label="Mentions, more than 99 unread">
                <Icon d=MESSAGE_SQUARE />
                <Badge variant=BadgeVariant::Destructive class="absolute -end-1.5 -top-1.5 z-10 h-4 min-w-4 px-1 text-[10px] tabular-nums">"99+"</Badge>
            </Button>
        </ButtonGroup>
    }
}
// </button-group-notifications-button>

// <button-group-overflow-menu>
fn button_group_overflow_menu() -> impl IntoView {
    view! {
        <ButtonGroup attr:aria-label="Actions">
            <Button variant=Variant::Outline><Icon d=COPY attr:data-icon="inline-start" />"Copy"</Button>
            <Button variant=Variant::Outline><Icon d=PENCIL attr:data-icon="inline-start" />"Edit"</Button>
            <DropdownMenu>
                <DropdownMenuTrigger size=Size::Icon attr:aria-label="More"><Icon d=ELLIPSIS /></DropdownMenuTrigger>
                <DropdownMenuContent class="w-40 max-w-full">
                    <DropdownMenuItem>"Duplicate"</DropdownMenuItem>
                    <DropdownMenuItem>"Share"</DropdownMenuItem>
                    <DropdownMenuItem>"Archive"</DropdownMenuItem>
                    <DropdownMenuSeparator />
                    <DropdownMenuItem variant=ItemVariant::Destructive>"Delete"</DropdownMenuItem>
                </DropdownMenuContent>
            </DropdownMenu>
        </ButtonGroup>
    }
}
// </button-group-overflow-menu>

// <button-group-pagination>
fn button_group_pagination() -> impl IntoView {
    let page = RwSignal::new(3);
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Pages">
                <Button variant=Variant::Outline disabled=Signal::derive(move || page.get() == 1) on:click=move |_| page.update(|page| *page -= 1)>"Previous"</Button>
                {(1..=5)
                    .map(|n| view! {
                        <Button variant=Variant::Outline size=Size::Icon class="aria-pressed:bg-muted aria-pressed:text-foreground tabular-nums" attr:aria-current=move || (page.get() == n).then_some("page") attr:aria-pressed=move || (page.get() == n).to_string() on:click=move |_| page.set(n)>
                            {n}
                        </Button>
                    })
                    .collect_view()}
                <Button variant=Variant::Outline disabled=Signal::derive(move || page.get() == 10) on:click=move |_| page.update(|page| *page += 1)>"Next"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Pages, compact">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Previous page" disabled=Signal::derive(move || page.get() == 1) on:click=move |_| page.update(|page| *page -= 1)><Icon d=CHEVRON_LEFT /></Button>
                <ButtonGroupText><span class="tabular-nums" aria-live="polite">{move || format!("Page {} of 10", page.get())}</span></ButtonGroupText>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Next page" disabled=Signal::derive(move || page.get() == 10) on:click=move |_| page.update(|page| *page += 1)><Icon d=CHEVRON_RIGHT /></Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-pagination>

// <button-group-playback-speed>
fn button_group_playback_speed() -> impl IntoView {
    let speed = RwSignal::new("1");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Playback rate">
                {[("0.5", "0.5x"), ("1", "1x"), ("1.5", "1.5x"), ("2", "2x")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (speed.get() == value).to_string() on:click=move |_| speed.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Playback rate">
                {[("0.5", "Slow"), ("1", "Normal"), ("1.5", "Fast"), ("2", "Faster")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (speed.get() == value).to_string() on:click=move |_| speed.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-playback-speed>

// <button-group-player-controls>
fn button_group_player_controls() -> impl IntoView {
    let playing = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Player">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Previous"><Icon d=SKIP_BACK /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label=move || if playing.get() { "Pause" } else { "Play" } on:click=move |_| playing.update(|playing| *playing = !*playing)>
                    {move || if playing.get() { view! { <Icon d=PAUSE /> } } else { view! { <Icon d=PLAY /> } }}
                </Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Next"><Icon d=SKIP_FORWARD /></Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Player, labeled">
                <Button variant=Variant::Outline>"Previous"</Button>
                <Button variant=Variant::Outline on:click=move |_| playing.update(|playing| *playing = !*playing)>{move || if playing.get() { "Pause" } else { "Play" }}</Button>
                <Button variant=Variant::Outline>"Next"</Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-player-controls>

// <button-group-priority-selector>
fn button_group_priority_selector() -> impl IntoView {
    let priority = RwSignal::new("medium");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Priority">
                {[("low", "Low"), ("medium", "Medium"), ("high", "High"), ("urgent", "Urgent")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (priority.get() == value).to_string() on:click=move |_| priority.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Priority">
                {[("urgent", "P1"), ("high", "P2"), ("medium", "P3"), ("low", "P4")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (priority.get() == value).to_string() on:click=move |_| priority.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-priority-selector>

// <button-group-quantity-picker>
fn button_group_quantity_picker() -> impl IntoView {
    let one = RwSignal::new(1u32);
    let five = RwSignal::new(5u32);
    view! {
        <div class="flex flex-col items-center gap-4">
            {[(one, ""), (five, "Qty: ")]
                .map(|(count, prefix)| view! {
                    <ButtonGroup attr:aria-label="Quantity">
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Decrease" disabled=Signal::derive(move || count.get() == 0) on:click=move |_| count.update(|count| *count -= 1)><Icon d=MINUS /></Button>
                        <ButtonGroupText><span class="min-w-6 text-center tabular-nums" aria-live="polite">{move || format!("{prefix}{}", count.get())}</span></ButtonGroupText>
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Increase" on:click=move |_| count.update(|count| *count += 1)><Icon d=PLUS /></Button>
                    </ButtonGroup>
                })
                .collect_view()}
        </div>
    }
}
// </button-group-quantity-picker>

// <button-group-rich-text-toolbar>
fn button_group_rich_text_toolbar() -> impl IntoView {
    let marks = RwSignal::new(Vec::<&str>::new());
    view! {
        <ButtonGroup attr:aria-label="Formatting">
            <ButtonGroup>
                {[("Bold", BOLD), ("Italic", ITALIC), ("Underline", UNDERLINE)]
                    .map(|(name, icon)| view! {
                        <Button
                            variant=Variant::Outline
                            size=Size::Icon
                            class="aria-pressed:bg-muted aria-pressed:text-foreground"
                            attr:aria-label=name
                            attr:aria-pressed=move || marks.with(|marks| marks.contains(&name)).to_string()
                            on:click=move |_| marks.update(|marks| if marks.contains(&name) { marks.retain(|other| *other != name) } else { marks.push(name) })
                        >
                            <Icon d=icon />
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Align left"><Icon d=ALIGN_LEFT /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Align center"><Icon d=ALIGN_CENTER /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Align right"><Icon d=ALIGN_RIGHT /></Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Bulleted list"><Icon d=LIST /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Numbered list"><Icon d=LIST_ORDERED /></Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </button-group-rich-text-toolbar>

// <button-group-segmented-control>
fn button_group_segmented_control() -> impl IntoView {
    let section = RwSignal::new("overview");
    let period = RwSignal::new("week");
    view! {
        <div class="flex flex-col items-center gap-4">
            <div class="rounded-lg bg-muted p-1">
                <ButtonGroup attr:aria-label="Section">
                    {[("overview", "Overview"), ("analytics", "Analytics"), ("reports", "Reports"), ("settings", "Settings")]
                        .map(|(value, label)| view! {
                            <Button variant=Variant::Ghost class="aria-pressed:bg-background aria-pressed:shadow-xs" attr:aria-pressed=move || (section.get() == value).to_string() on:click=move |_| section.set(value)>
                                {label}
                            </Button>
                        })
                        .collect_view()}
                </ButtonGroup>
            </div>
            <div class="rounded-lg bg-muted p-1">
                <ButtonGroup attr:aria-label="Period">
                    {[("day", "Day"), ("week", "Week"), ("month", "Month"), ("year", "Year")]
                        .map(|(value, label)| view! {
                            <Button variant=Variant::Ghost class="aria-pressed:bg-background aria-pressed:shadow-xs" attr:aria-pressed=move || (period.get() == value).to_string() on:click=move |_| period.set(value)>
                                {label}
                            </Button>
                        })
                        .collect_view()}
                </ButtonGroup>
            </div>
        </div>
    }
}
// </button-group-segmented-control>

// <button-group-social-actions>
fn button_group_social_actions() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Post actions">
                <Button variant=Variant::Outline><Icon d=HEART attr:data-icon="inline-start" />"Like"</Button>
                <Button variant=Variant::Outline><Icon d=MESSAGE_CIRCLE attr:data-icon="inline-start" />"Comment"</Button>
                <Button variant=Variant::Outline><Icon d=SHARE attr:data-icon="inline-start" />"Share"</Button>
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Post actions">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Like"><Icon d=HEART /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Comment"><Icon d=MESSAGE_CIRCLE /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Share"><Icon d=SHARE /></Button>
            </ButtonGroup>
        </div>
    }
}
// </button-group-social-actions>

// <button-group-sort-controls>
fn button_group_sort_controls() -> impl IntoView {
    let by = RwSignal::new("Name");
    let up = RwSignal::new(true);
    let order = RwSignal::new("price");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Sort by">
                {["Name", "Date", "Size"]
                    .map(|field| view! {
                        <Button
                            variant=Variant::Outline
                            class="aria-pressed:bg-muted aria-pressed:text-foreground"
                            attr:aria-pressed=move || (by.get() == field).to_string()
                            on:click=move |_| if by.get() == field { up.update(|up| *up = !*up) } else { by.set(field) }
                        >
                            {field}
                            <Show when=move || by.get() == field>
                                {move || if up.get() { view! { <Icon d=ARROW_UP /> } } else { view! { <Icon d=ARROW_DOWN /> } }}
                                <span class="sr-only">{move || if up.get() { ", ascending" } else { ", descending" }}</span>
                            </Show>
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Order by">
                {[("price", "Price"), ("rating", "Rating"), ("popular", "Popular")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (order.get() == value).to_string() on:click=move |_| order.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-sort-controls>

// <button-group-split-button-with-dropdown>
fn button_group_split_button_with_dropdown() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup>
                <Button variant=Variant::Outline><Icon d=FORK attr:data-icon="inline-start" />"Fork"</Button>
                <DropdownMenu>
                    <DropdownMenuTrigger size=Size::Icon attr:aria-label="More fork options"><Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-48 max-w-full">
                        <DropdownMenuItem>"Fork to your account"</DropdownMenuItem>
                        <DropdownMenuItem>"Fork to an organization"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
            <ButtonGroup>
                <Button><Icon d=STAR attr:data-icon="inline-start" />"Star"</Button>
                <ButtonGroupSeparator />
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Default size=Size::Icon attr:aria-label="More star options"><Icon d=CHEVRON_DOWN /></DropdownMenuTrigger>
                    <DropdownMenuContent class="w-44 max-w-full">
                        <DropdownMenuItem>"Add to a list"</DropdownMenuItem>
                        <DropdownMenuItem>"Watch releases"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            </ButtonGroup>
        </div>
    }
}
// </button-group-split-button-with-dropdown>

// <button-group-status-selector>
fn button_group_status_selector() -> impl IntoView {
    let status = RwSignal::new("todo");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Status">
                {[("todo", "To Do"), ("progress", "In Progress"), ("review", "In Review"), ("done", "Done")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (status.get() == value).to_string() on:click=move |_| status.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Status">
                {[("backlog", "Backlog"), ("progress", "Active"), ("done", "Completed")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (status.get() == value).to_string() on:click=move |_| status.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-status-selector>

// <stepper-button-group>
fn stepper_button_group() -> impl IntoView {
    let quantity = RwSignal::new(1);
    let price = RwSignal::new(100);
    view! {
        <div class="flex flex-col items-center gap-4">
            {[(quantity, 1, "Quantity"), (price, 10, "Price")]
                .map(|(value, step, name)| view! {
                    <ButtonGroup attr:aria-label=name>
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label=format!("Decrease {}", name.to_lowercase()) on:click=move |_| value.update(|value| *value = (*value - step).max(0))><Icon d=MINUS /></Button>
                        <Input
                            class="w-20 text-center tabular-nums"
                            attr:r#type="number"
                            attr:aria-label=name
                            attr:step=step.to_string()
                            prop:value=move || value.get().to_string()
                            on:change=move |ev| value.set(event_target_value(&ev).parse::<i32>().unwrap_or(0).max(0))
                        />
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label=format!("Increase {}", name.to_lowercase()) on:click=move |_| value.update(|value| *value += step)><Icon d=PLUS /></Button>
                    </ButtonGroup>
                })
                .collect_view()}
        </div>
    }
}
// </stepper-button-group>

// <button-group-timeline-controls>
fn button_group_timeline_controls() -> impl IntoView {
    let span = RwSignal::new("week");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="Time range">
                {[("day", "Day"), ("week", "Week"), ("month", "Month"), ("year", "Year")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (span.get() == value).to_string() on:click=move |_| span.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="Time range">
                {[("1h", "1H"), ("day", "24H"), ("week", "7D"), ("month", "30D"), ("all", "All")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (span.get() == value).to_string() on:click=move |_| span.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-timeline-controls>

// <vertical-button-group>
fn vertical_button_group() -> impl IntoView {
    view! {
        <div class="flex gap-6">
            <ButtonGroup orientation=Orientation::Vertical attr:aria-label="Position">
                <Button variant=Variant::Outline>"Top"</Button>
                <Button variant=Variant::Outline>"Middle"</Button>
                <Button variant=Variant::Outline>"Bottom"</Button>
            </ButtonGroup>
            <ButtonGroup orientation=Orientation::Vertical attr:aria-label="Options">
                <Button variant=Variant::Outline>"Option 1"</Button>
                <Button variant=Variant::Outline>"Option 2"</Button>
                <Button variant=Variant::Outline>"Option 3"</Button>
                <Button variant=Variant::Outline>"Option 4"</Button>
            </ButtonGroup>
        </div>
    }
}
// </vertical-button-group>

// <button-group-view-switcher>
fn button_group_view_switcher() -> impl IntoView {
    let layout = RwSignal::new("grid");
    view! {
        <div class="flex flex-col items-center gap-4">
            <ButtonGroup attr:aria-label="View">
                {[("grid", "Grid"), ("list", "List"), ("cards", "Cards")]
                    .map(|(value, label)| view! {
                        <Button variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-pressed=move || (layout.get() == value).to_string() on:click=move |_| layout.set(value)>
                            {label}
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
            <ButtonGroup attr:aria-label="View">
                {[("grid", LAYOUT_GRID, "Grid"), ("list", LIST, "List"), ("cards", COLUMNS, "Cards")]
                    .map(|(value, icon, label)| view! {
                        <Button variant=Variant::Outline size=Size::Icon class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-label=label attr:aria-pressed=move || (layout.get() == value).to_string() on:click=move |_| layout.set(value)>
                            <Icon d=icon />
                        </Button>
                    })
                    .collect_view()}
            </ButtonGroup>
        </div>
    }
}
// </button-group-view-switcher>

// <button-group-volume-controls>
fn button_group_volume_controls() -> impl IntoView {
    let level = RwSignal::new(50u32);
    let muted = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-3">
            <ButtonGroup attr:aria-label="Volume">
                <Button variant=Variant::Outline size=Size::Icon class="aria-pressed:bg-muted aria-pressed:text-foreground" attr:aria-label="Mute" attr:aria-pressed=move || muted.get().to_string() on:click=move |_| muted.update(|muted| *muted = !*muted)>
                    <Icon d=VOLUME_OFF />
                </Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Volume down" on:click=move |_| level.update(|level| *level = level.saturating_sub(10))><Icon d=VOLUME_1 /></Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Volume up" on:click=move |_| level.update(|level| *level = (*level + 10).min(100))><Icon d=VOLUME_2 /></Button>
            </ButtonGroup>
            <p class="text-sm tabular-nums text-muted-foreground" aria-live="polite">{move || if muted.get() { "Muted".to_string() } else { format!("{}%", level.get()) }}</p>
        </div>
    }
}
// </button-group-volume-controls>

// <button-group-wizard-steps>
fn button_group_wizard_steps() -> impl IntoView {
    let steps = ["Account", "Profile", "Preferences", "Review"];
    let step = RwSignal::new(1usize);
    view! {
        <div class="flex flex-col items-center gap-3">
            <ButtonGroup attr:aria-label="Wizard">
                <Button variant=Variant::Outline disabled=Signal::derive(move || step.get() == 0) on:click=move |_| step.update(|step| *step -= 1)>"Back"</Button>
                <ButtonGroupText><span aria-live="polite">{move || steps[step.get()]}</span></ButtonGroupText>
                <Button variant=Variant::Outline disabled=Signal::derive(move || step.get() == 3) on:click=move |_| step.update(|step| *step += 1)>"Next"</Button>
            </ButtonGroup>
            <p class="text-sm tabular-nums text-muted-foreground">{move || format!("Step {} of 4", step.get() + 1)}</p>
        </div>
    }
}
// </button-group-wizard-steps>

// <button-group-zoom-controls>
fn button_group_zoom_controls() -> impl IntoView {
    let zoom = RwSignal::new(100);
    view! {
        <ButtonGroup attr:aria-label="Zoom">
            <ButtonGroup>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Zoom out" disabled=Signal::derive(move || zoom.get() <= 25) on:click=move |_| zoom.update(|zoom| *zoom -= 25)><Icon d=ZOOM_OUT /></Button>
                <ButtonGroupText><span class="min-w-10 text-center tabular-nums" aria-live="polite">{move || format!("{}%", zoom.get())}</span></ButtonGroupText>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Zoom in" disabled=Signal::derive(move || zoom.get() >= 400) on:click=move |_| zoom.update(|zoom| *zoom += 25)><Icon d=ZOOM_IN /></Button>
            </ButtonGroup>
            <ButtonGroup>
                <Button variant=Variant::Outline on:click=move |_| zoom.set(100)>"Reset"</Button>
                <Button variant=Variant::Outline on:click=move |_| zoom.set(100)>"Fit"</Button>
            </ButtonGroup>
        </ButtonGroup>
    }
}
// </button-group-zoom-controls>
