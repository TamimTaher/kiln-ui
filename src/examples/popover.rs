//! Examples of Popover: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BELL, CIRCLE_HELP, FILTER, INFO, PENCIL, SHARE, TRASH};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::clipboard::CopyButton;
use crate::ui::field::{Field, FieldGroup, FieldLabel, FieldOrientation};
use crate::ui::input::Input;
use crate::ui::popover::{Align, Popover, PopoverClose, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger};
use crate::ui::separator::Separator;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "popover",
    title: "Popover",
    summary: "Small panels that open from a button: a tip, a form, filters, actions, notifications, a share sheet, a profile, and a short tour.",
    examples: &[
        ("compact-popover", "Compact Popover", "Standard", "A small question-mark button whose panel is only as wide as its two words."),
        ("feedback-popover", "Feedback Popover", "Standard", "A Feedback button that opens a short form: a heading, a line of encouragement, a message box and a button to send it."),
        ("filter-popover", "Filter Popover", "Standard", "A Filter button that opens three checkboxes and a button to apply them."),
        ("info-icon-popover", "Info Icon Popover", "Standard", "A quiet info button that opens one line of help. Its title is there for screen readers only."),
        ("notifications-popover", "Notifications Popover", "Standard", "A bell with a count that opens the latest notifications, each with when it happened, and a way to mark them all read."),
        ("popover-with-actions", "Popover with Actions", "Standard", "An Actions button that opens three full-width buttons, the last one destructive. Choosing any closes the panel."),
        ("popover-with-divider", "Popover with Divider", "Standard", "Two sections in one panel with a separator between them."),
        ("popover-with-footer", "Popover with Footer", "Standard", "A title, a line of content and two buttons at the bottom. Both close the panel."),
        ("popover-with-form", "Popover with Form", "Standard", "A Settings button that opens one field and a full-width Save."),
        ("popover-with-heading", "Popover with Heading", "Standard", "A panel with a title and a line under it."),
        ("popover-with-list", "Popover with List", "Standard", "A panel holding a short list. Its title is for screen readers only."),
        ("popover-with-steps", "Popover with Steps", "Standard", "A three-step tour in one panel. Previous is off on the first step and Next on the last."),
        ("share-popover", "Share Popover", "Standard", "A Share button that opens two places to post, and the link itself with a button that copies it and shows a check."),
        ("simple-text-popover", "Simple Text Popover", "Standard", "The least a popover can be: a button and a sentence."),
        ("user-profile-popover", "User Profile Popover", "Standard", "A handle that opens the person behind it: a photo, their name, the handle again and what they do."),
    ],
    source: include_str!("popover.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "compact-popover" => compact_popover().into_any(),
        "feedback-popover" => feedback_popover().into_any(),
        "filter-popover" => filter_popover().into_any(),
        "info-icon-popover" => info_icon_popover().into_any(),
        "notifications-popover" => notifications_popover().into_any(),
        "popover-with-actions" => popover_with_actions().into_any(),
        "popover-with-divider" => popover_with_divider().into_any(),
        "popover-with-footer" => popover_with_footer().into_any(),
        "popover-with-form" => popover_with_form().into_any(),
        "popover-with-heading" => popover_with_heading().into_any(),
        "popover-with-list" => popover_with_list().into_any(),
        "popover-with-steps" => popover_with_steps().into_any(),
        "share-popover" => share_popover().into_any(),
        "simple-text-popover" => simple_text_popover().into_any(),
        "user-profile-popover" => user_profile_popover().into_any(),
        _ => ().into_any(),
    }
}

// <compact-popover>
fn compact_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger size=Size::IconSm class="rounded-full" attr:aria-label="Help">
                <Icon d=CIRCLE_HELP />
            </PopoverTrigger>
            <PopoverContent class="w-auto px-3 py-2">
                <PopoverTitle class="sr-only">"Help"</PopoverTitle>
                <p class="text-sm">"Quick tip"</p>
            </PopoverContent>
        </Popover>
    }
}
// </compact-popover>

// <feedback-popover>
fn feedback_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Feedback"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full">
                <PopoverHeader>
                    <PopoverTitle>"Send Feedback"</PopoverTitle>
                    <PopoverDescription>"Tell us what works and what doesn't. We read all of it."</PopoverDescription>
                </PopoverHeader>
                <Textarea attr:aria-label="Your feedback" attr:placeholder="Your feedback" />
                <PopoverClose variant=Variant::Default class="w-full">"Submit Feedback"</PopoverClose>
            </PopoverContent>
        </Popover>
    }
}
// </feedback-popover>

// <filter-popover>
fn filter_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>
                <Icon d=FILTER />
                "Filter"
            </PopoverTrigger>
            <PopoverContent class="w-56 max-w-full">
                <PopoverTitle>"Status"</PopoverTitle>
                <FieldGroup class="gap-3">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="filter-active" default_checked=true />
                        <FieldLabel html_for="filter-active" class="font-normal">"Active"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="filter-pending" />
                        <FieldLabel html_for="filter-pending" class="font-normal">"Pending"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="filter-archived" />
                        <FieldLabel html_for="filter-archived" class="font-normal">"Archived"</FieldLabel>
                    </Field>
                </FieldGroup>
                <PopoverClose variant=Variant::Default size=Size::Sm class="w-full">"Apply Filters"</PopoverClose>
            </PopoverContent>
        </Popover>
    }
}
// </filter-popover>

// <info-icon-popover>
fn info_icon_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger variant=Variant::Ghost size=Size::IconSm attr:aria-label="More information">
                <Icon d=INFO />
            </PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverTitle class="sr-only">"More information"</PopoverTitle>
                <p class="text-sm">"This value is used to work out your monthly bill."</p>
            </PopoverContent>
        </Popover>
    }
}
// </info-icon-popover>

// <notifications-popover>
fn notifications_popover() -> impl IntoView {
    let notes = [
        ("Ada commented on your pull request", "2 minutes ago"),
        ("Your export is ready to download", "1 hour ago"),
        ("Marcus invited you to a project", "Yesterday"),
    ];
    view! {
        <Popover>
            <PopoverTrigger size=Size::Icon class="relative" attr:aria-label="Notifications, 3 unread">
                <Icon d=BELL />
                <Badge class="absolute -end-1.5 -top-1.5 h-4 min-w-4 px-1 text-[10px] tabular-nums">"3"</Badge>
            </PopoverTrigger>
            <PopoverContent class="w-80 max-w-full" align=Align::End>
                <div class="flex items-center justify-between">
                    <PopoverTitle>"Notifications"</PopoverTitle>
                    <Button variant=Variant::Link size=Size::Sm class="h-auto p-0">"Mark all as read"</Button>
                </div>
                <ul class="flex flex-col divide-y divide-border text-sm">
                    {notes
                        .map(|(what, when)| view! {
                            <li class="flex flex-col gap-0.5 py-2">
                                <span>{what}</span>
                                <span class="text-xs text-muted-foreground">{when}</span>
                            </li>
                        })
                        .collect_view()}
                </ul>
            </PopoverContent>
        </Popover>
    }
}
// </notifications-popover>

// <popover-with-actions>
fn popover_with_actions() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Actions"</PopoverTrigger>
            <PopoverContent class="w-44 max-w-full gap-1 p-1">
                <PopoverTitle class="sr-only">"Actions"</PopoverTitle>
                <PopoverClose variant=Variant::Ghost size=Size::Sm class="w-full justify-start"><Icon d=PENCIL />"Edit"</PopoverClose>
                <PopoverClose variant=Variant::Ghost size=Size::Sm class="w-full justify-start"><Icon d=SHARE />"Share"</PopoverClose>
                <PopoverClose variant=Variant::Ghost size=Size::Sm class="w-full justify-start text-destructive hover:text-destructive"><Icon d=TRASH />"Delete"</PopoverClose>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-actions>

// <popover-with-divider>
fn popover_with_divider() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Options"</PopoverTrigger>
            <PopoverContent class="w-56 max-w-full">
                <PopoverTitle class="sr-only">"Options"</PopoverTitle>
                <p class="text-sm">"Section 1"</p>
                <Separator />
                <p class="text-sm">"Section 2"</p>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-divider>

// <popover-with-footer>
fn popover_with_footer() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Open"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverHeader>
                    <PopoverTitle>"Title"</PopoverTitle>
                    <PopoverDescription>"Content goes here."</PopoverDescription>
                </PopoverHeader>
                <div class="flex justify-end gap-2">
                    <PopoverClose size=Size::Sm>"Cancel"</PopoverClose>
                    <PopoverClose variant=Variant::Default size=Size::Sm>"Confirm"</PopoverClose>
                </div>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-footer>

// <popover-with-form>
fn popover_with_form() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Settings"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverTitle>"Settings"</PopoverTitle>
                <Input attr:aria-label="Value" attr:placeholder="Enter value" />
                <PopoverClose variant=Variant::Default class="w-full">"Save"</PopoverClose>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-form>

// <popover-with-heading>
fn popover_with_heading() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"View Details"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverHeader>
                    <PopoverTitle>"Details"</PopoverTitle>
                    <PopoverDescription>"Additional information about this item."</PopoverDescription>
                </PopoverHeader>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-heading>

// <popover-with-list>
fn popover_with_list() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"View Items"</PopoverTrigger>
            <PopoverContent class="w-48 max-w-full">
                <PopoverTitle class="sr-only">"Items"</PopoverTitle>
                <ul class="flex flex-col gap-2 text-sm">
                    <li>"Item 1"</li>
                    <li>"Item 2"</li>
                    <li>"Item 3"</li>
                </ul>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-list>

// <popover-with-steps>
fn popover_with_steps() -> impl IntoView {
    let step = RwSignal::new(0usize);
    let steps = ["Create a project from the dashboard.", "Invite the people you work with.", "Ship your first change."];
    view! {
        <Popover>
            <PopoverTrigger>"Start Tour"</PopoverTrigger>
            <PopoverContent class="w-72 max-w-full">
                <PopoverHeader>
                    <PopoverTitle>{move || format!("Step {} of 3", step.get() + 1)}</PopoverTitle>
                    <PopoverDescription>{move || steps[step.get()]}</PopoverDescription>
                </PopoverHeader>
                <div class="flex justify-between">
                    <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || step.get() == 0) on:click=move |_| step.update(|n| *n -= 1)>"Previous"</Button>
                    <Button size=Size::Sm disabled=Signal::derive(move || step.get() == 2) on:click=move |_| step.update(|n| *n += 1)>"Next"</Button>
                </div>
            </PopoverContent>
        </Popover>
    }
}
// </popover-with-steps>

// <share-popover>
fn share_popover() -> impl IntoView {
    let link = "https://example.com/share/abc123";
    view! {
        <Popover>
            <PopoverTrigger>
                <Icon d=SHARE />
                "Share"
            </PopoverTrigger>
            <PopoverContent class="w-80 max-w-full">
                <PopoverTitle>"Share this page"</PopoverTitle>
                <div class="grid grid-cols-2 gap-2">
                    <Button variant=Variant::Outline size=Size::Sm>"Facebook"</Button>
                    <Button variant=Variant::Outline size=Size::Sm>"Twitter"</Button>
                </div>
                <div class="flex gap-2">
                    <Input attr:aria-label="Link" attr:readonly=true attr:value=link />
                    <CopyButton value=link variant=Variant::Outline />
                </div>
            </PopoverContent>
        </Popover>
    }
}
// </share-popover>

// <simple-text-popover>
fn simple_text_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger>"Open"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <PopoverTitle class="sr-only">"Details"</PopoverTitle>
                <p class="text-sm">"This is a simple popover with a sentence of text in it."</p>
            </PopoverContent>
        </Popover>
    }
}
// </simple-text-popover>

// <user-profile-popover>
fn user_profile_popover() -> impl IntoView {
    view! {
        <Popover>
            <PopoverTrigger variant=Variant::Ghost>"@username"</PopoverTrigger>
            <PopoverContent class="w-64 max-w-full">
                <div class="flex items-center gap-3">
                    <Avatar>
                        <AvatarImage alt="" src="https://avatar.vercel.sh/username" />
                        <AvatarFallback>"JD"</AvatarFallback>
                    </Avatar>
                    <div class="flex flex-col">
                        <PopoverTitle>"John Doe"</PopoverTitle>
                        <span class="text-sm text-muted-foreground">"@username"</span>
                    </div>
                </div>
                <p class="text-sm text-muted-foreground">"Software Developer"</p>
            </PopoverContent>
        </Popover>
    }
}
// </user-profile-popover>
