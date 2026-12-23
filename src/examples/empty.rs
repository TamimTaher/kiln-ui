//! Examples of Empty State: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_UP_RIGHT, BELL, BOOK_OPEN, CALENDAR, CHART_COLUMN, FILE_QUESTION, FILTER, FOLDER, FOLDER_OPEN, INBOX, MAIL, MESSAGE_SQUARE, PACKAGE, PLUS, SEARCH, STAR, TABLE, UPLOAD, USERS};
use crate::ui::button::{Button, Variant};
use crate::ui::empty::{Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant, EmptyTitle};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "empty",
    title: "Empty State",
    summary: "What to show when there is nothing to show: for a new account, an empty folder, a search with no results, and filters that match nothing, with or without something to do next.",
    examples: &[
        ("empty-clear-filters-suggestion", "Clear Filters Suggestion", "Search", "Filters that left nothing: say so, and offer to clear them or to browse everything."),
        ("empty-chart", "Empty Chart", "Data", "A chart with nothing to plot yet: a large chart icon and a line, with no button."),
        ("empty-table", "Empty Table", "Data", "A table with no rows: an icon, a line, and a button to add the first."),
        ("empty-with-description", "Empty with Description", "Standard", "An icon, a title and one sentence about what to do."),
        ("empty-with-input-action", "Empty with Input Action", "Actions", "An empty state whose action is a field: an email address and a button to subscribe."),
        ("empty-with-large-icon", "Empty with Large Icon", "Standard", "A large open-folder icon over the title, with no button."),
        ("empty-with-link-action", "Empty with Link Action", "Actions", "The action is a link, for somewhere to read first."),
        ("empty-with-link-in-description", "Empty with Link in Description", "Standard", "No button: the next step is a link inside the sentence."),
        ("empty-with-long-description", "Empty with Long Description", "Standard", "Two sentences of explanation, for when one isn't enough."),
        ("empty-with-multiple-actions", "Empty with Multiple Actions", "Actions", "Two ways forward side by side, the main one filled."),
        ("empty-with-multiple-paragraphs", "Empty with Multiple Paragraphs", "Standard", "The explanation in two short paragraphs."),
        ("empty-with-single-action", "Empty with Single Action", "Actions", "One thing to do: a button that makes the first one."),
        ("empty-with-stacked-actions", "Empty with Stacked Actions", "Actions", "Two full-width buttons, one above the other."),
        ("empty-without-icon", "Empty without Icon", "Standard", "Words only: a title and a line."),
        ("empty-no-files", "No Files", "Data", "An empty folder with two buttons: upload files, or make a document."),
        ("empty-no-filter-results", "No Filter Results", "Search", "Filters that match nothing, with one button to clear them."),
        ("empty-no-matches-found", "No Matches Found", "Search", "A search that found nothing. The title repeats what was searched for, and a button shows everything."),
        ("empty-no-messages", "No Messages", "Data", "An empty inbox with a button to write the first message."),
        ("empty-no-notifications", "No Notifications", "Data", "Nothing new: a bell and a line to say you're caught up."),
        ("empty-no-search-results", "No Search Results", "Search", "A search that found nothing, with a hint to try other words."),
        ("simple-empty-state", "Simple Empty State", "Standard", "The least an empty state can be: an icon and a title."),
        ("empty-try-different-keywords", "Try Different Keywords", "Search", "A large search icon over a title, with a hint to browse by category."),
    ],
    source: include_str!("empty.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "empty-clear-filters-suggestion" => empty_clear_filters_suggestion().into_any(),
        "empty-chart" => empty_chart().into_any(),
        "empty-table" => empty_table().into_any(),
        "empty-with-description" => empty_with_description().into_any(),
        "empty-with-input-action" => empty_with_input_action().into_any(),
        "empty-with-large-icon" => empty_with_large_icon().into_any(),
        "empty-with-link-action" => empty_with_link_action().into_any(),
        "empty-with-link-in-description" => empty_with_link_in_description().into_any(),
        "empty-with-long-description" => empty_with_long_description().into_any(),
        "empty-with-multiple-actions" => empty_with_multiple_actions().into_any(),
        "empty-with-multiple-paragraphs" => empty_with_multiple_paragraphs().into_any(),
        "empty-with-single-action" => empty_with_single_action().into_any(),
        "empty-with-stacked-actions" => empty_with_stacked_actions().into_any(),
        "empty-without-icon" => empty_without_icon().into_any(),
        "empty-no-files" => empty_no_files().into_any(),
        "empty-no-filter-results" => empty_no_filter_results().into_any(),
        "empty-no-matches-found" => empty_no_matches_found().into_any(),
        "empty-no-messages" => empty_no_messages().into_any(),
        "empty-no-notifications" => empty_no_notifications().into_any(),
        "empty-no-search-results" => empty_no_search_results().into_any(),
        "simple-empty-state" => simple_empty_state().into_any(),
        "empty-try-different-keywords" => empty_try_different_keywords().into_any(),
        _ => ().into_any(),
    }
}

// <empty-clear-filters-suggestion>
fn empty_clear_filters_suggestion() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FILTER /></EmptyMedia>
                <EmptyTitle>"No results with current filters"</EmptyTitle>
                <EmptyDescription>"Try removing some filters to see more."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="flex-row justify-center gap-2">
                <Button>"Clear All Filters"</Button>
                <Button variant=Variant::Outline>"Browse All"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-clear-filters-suggestion>

// <empty-chart>
fn empty_chart() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia class="size-16 [&_svg]:size-10 text-muted-foreground"><Icon d=CHART_COLUMN /></EmptyMedia>
                <EmptyTitle>"No data available"</EmptyTitle>
                <EmptyDescription>"Data will show here once there is some to plot."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-chart>

// <empty-table>
fn empty_table() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=TABLE /></EmptyMedia>
                <EmptyTitle>"No data to display"</EmptyTitle>
                <EmptyDescription>"Add your first entry to get started."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button><Icon d=PLUS />"Add Entry"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-table>

// <empty-with-description>
fn empty_with_description() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=INBOX /></EmptyMedia>
                <EmptyTitle>"Nothing here yet"</EmptyTitle>
                <EmptyDescription>"Create your first item and it will show up here."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-with-description>

// <empty-with-input-action>
fn empty_with_input_action() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=MAIL /></EmptyMedia>
                <EmptyTitle>"Stay in the loop"</EmptyTitle>
                <EmptyDescription>"Subscribe and we'll tell you when there's something new."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <form class="flex w-full max-w-xs gap-2" on:submit=|ev| ev.prevent_default()>
                    <Input attr:r#type="email" attr:aria-label="Email" attr:placeholder="you@example.com" />
                    <Button attr:r#type="submit">"Subscribe"</Button>
                </form>
            </EmptyContent>
        </Empty>
    }
}
// </empty-with-input-action>

// <empty-with-large-icon>
fn empty_with_large_icon() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia class="size-16 [&_svg]:size-10 text-muted-foreground"><Icon d=FOLDER_OPEN /></EmptyMedia>
                <EmptyTitle>"This folder is empty"</EmptyTitle>
                <EmptyDescription>"Files you add to this folder will show here."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-with-large-icon>

// <empty-with-link-action>
fn empty_with_link_action() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=BOOK_OPEN /></EmptyMedia>
                <EmptyTitle>"Getting started"</EmptyTitle>
                <EmptyDescription>"New here? The guide takes five minutes."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button href="#" variant=Variant::Link>"Read the documentation"<Icon d=ARROW_UP_RIGHT attr:data-icon="inline-end" /></Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-with-link-action>

// <empty-with-link-in-description>
fn empty_with_link_in_description() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=STAR /></EmptyMedia>
                <EmptyTitle>"No favorites yet"</EmptyTitle>
                <EmptyDescription>"Star an item to find it here later. "<a href="#">"Learn more"</a></EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-with-link-in-description>

// <empty-with-long-description>
fn empty_with_long_description() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=PACKAGE /></EmptyMedia>
                <EmptyTitle>"No products available"</EmptyTitle>
                <EmptyDescription>"There are no products in your catalog at the moment. Add products one at a time, or import them from a spreadsheet, and they will be listed here."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-with-long-description>

// <empty-with-multiple-actions>
fn empty_with_multiple_actions() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=UPLOAD /></EmptyMedia>
                <EmptyTitle>"No files uploaded"</EmptyTitle>
                <EmptyDescription>"Upload a file from your computer, or bring one in by its address."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="flex-row justify-center gap-2">
                <Button>"Upload File"</Button>
                <Button variant=Variant::Outline>"Import from URL"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-with-multiple-actions>

// <empty-with-multiple-paragraphs>
fn empty_with_multiple_paragraphs() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=CALENDAR /></EmptyMedia>
                <EmptyTitle>"No upcoming events"</EmptyTitle>
                <EmptyDescription>"Your calendar is clear for the next two weeks."</EmptyDescription>
                <EmptyDescription>"Events you create or are invited to will show here."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-with-multiple-paragraphs>

// <empty-with-single-action>
fn empty_with_single_action() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=PLUS /></EmptyMedia>
                <EmptyTitle>"No projects yet"</EmptyTitle>
                <EmptyDescription>"Create a project to start organizing your work."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button>"Create Project"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-with-single-action>

// <empty-with-stacked-actions>
fn empty_with_stacked_actions() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=USERS /></EmptyMedia>
                <EmptyTitle>"No team members yet"</EmptyTitle>
                <EmptyDescription>"Invite people one by one, or bring in a list."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="w-full max-w-xs gap-2">
                <Button class="w-full">"Invite Team Member"</Button>
                <Button variant=Variant::Outline class="w-full">"Import from CSV"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-with-stacked-actions>

// <empty-without-icon>
fn empty_without_icon() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyTitle>"No content available"</EmptyTitle>
                <EmptyDescription>"There is nothing to show here right now."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-without-icon>

// <empty-no-files>
fn empty_no_files() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FOLDER /></EmptyMedia>
                <EmptyTitle>"No files uploaded"</EmptyTitle>
                <EmptyDescription>"This folder has no files yet."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent class="flex-row justify-center gap-2">
                <Button><Icon d=UPLOAD />"Upload Files"</Button>
                <Button variant=Variant::Outline>"Create Document"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-no-files>

// <empty-no-filter-results>
fn empty_no_filter_results() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FILTER /></EmptyMedia>
                <EmptyTitle>"No items match your filters"</EmptyTitle>
                <EmptyDescription>"Change or clear your filters to see items."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=Variant::Outline>"Clear Filters"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-no-filter-results>

// <empty-no-matches-found>
fn empty_no_matches_found() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=SEARCH /></EmptyMedia>
                <EmptyTitle>"No matches found for “quarterly report”"</EmptyTitle>
                <EmptyDescription>"Check the spelling, or try a shorter search."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button variant=Variant::Outline>"View All Items"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-no-matches-found>

// <empty-no-messages>
fn empty_no_messages() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=MESSAGE_SQUARE /></EmptyMedia>
                <EmptyTitle>"No messages yet"</EmptyTitle>
                <EmptyDescription>"When someone writes to you, it will show here."</EmptyDescription>
            </EmptyHeader>
            <EmptyContent>
                <Button>"New Message"</Button>
            </EmptyContent>
        </Empty>
    }
}
// </empty-no-messages>

// <empty-no-notifications>
fn empty_no_notifications() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=BELL /></EmptyMedia>
                <EmptyTitle>"No notifications"</EmptyTitle>
                <EmptyDescription>"You're all caught up."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-no-notifications>

// <empty-no-search-results>
fn empty_no_search_results() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=SEARCH /></EmptyMedia>
                <EmptyTitle>"No results found"</EmptyTitle>
                <EmptyDescription>"Try different keywords, or fewer of them."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-no-search-results>

// <simple-empty-state>
fn simple_empty_state() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia variant=EmptyMediaVariant::Icon><Icon d=FILE_QUESTION /></EmptyMedia>
                <EmptyTitle>"No items found"</EmptyTitle>
            </EmptyHeader>
        </Empty>
    }
}
// </simple-empty-state>

// <empty-try-different-keywords>
fn empty_try_different_keywords() -> impl IntoView {
    view! {
        <Empty class="w-full max-w-md">
            <EmptyHeader>
                <EmptyMedia class="size-16 [&_svg]:size-10 text-muted-foreground"><Icon d=SEARCH /></EmptyMedia>
                <EmptyTitle>"No results for your search"</EmptyTitle>
                <EmptyDescription>"Try different keywords, or browse the categories."</EmptyDescription>
            </EmptyHeader>
        </Empty>
    }
}
// </empty-try-different-keywords>
