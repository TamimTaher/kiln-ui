//! Examples of Scroll Area: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::resizable::{Resizable, ResizablePanel, ResizableResizeTrigger};
use crate::ui::scroll_area::{ScrollArea, ScrollBar, ScrollBarOrientation};
use crate::ui::separator::Separator;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "scroll-area",
    title: "Scroll Area",
    summary: "Panels that scroll: long text, a chat, notifications, a wide table, a row of pictures or tags, a growing list, and two resizable panes.",
    examples: &[
        ("scroll-area-basic-scrollarea", "Basic ScrollArea", "Standard", "A bordered panel shorter than the text in it, so the text scrolls."),
        ("scroll-area-both-orientations", "Both Orientations", "Advanced", "A table of twenty people, taller and wider than its panel, with a scrollbar on each axis."),
        ("scroll-area-chat-messages", "Chat Messages", "Layout", "A conversation in a panel of fixed height: each message has an avatar, a name, a time and its text."),
        ("scroll-area-dynamic-content", "Dynamic Content", "Advanced", "A list that starts with ten items. Load More adds five, and the panel keeps its height and scrolls further."),
        ("scroll-area-fixed-height-scrollarea", "Fixed Height ScrollArea", "Layout", "Ten notifications in a panel 200 pixels tall."),
        ("scroll-area-horizontal-scrollarea", "Horizontal ScrollArea", "Standard", "Five portrait pictures in one row that scrolls sideways, each with a caption."),
        ("scroll-area-scrollable-tags", "Scrollable Tags", "Layout", "A heading over one row of badges that scrolls sideways when it runs out of room."),
        ("scroll-area-with-resizablehandle", "With Resizable Panels", "Advanced", "Files and Preview side by side with a handle to drag between them. Each side scrolls by itself."),
    ],
    source: include_str!("scroll_area.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "scroll-area-basic-scrollarea" => scroll_area_basic_scrollarea().into_any(),
        "scroll-area-both-orientations" => scroll_area_both_orientations().into_any(),
        "scroll-area-chat-messages" => scroll_area_chat_messages().into_any(),
        "scroll-area-dynamic-content" => scroll_area_dynamic_content().into_any(),
        "scroll-area-fixed-height-scrollarea" => scroll_area_fixed_height_scrollarea().into_any(),
        "scroll-area-horizontal-scrollarea" => scroll_area_horizontal_scrollarea().into_any(),
        "scroll-area-scrollable-tags" => scroll_area_scrollable_tags().into_any(),
        "scroll-area-with-resizablehandle" => scroll_area_with_resizablehandle().into_any(),
        _ => ().into_any(),
    }
}

// <scroll-area-basic-scrollarea>
fn scroll_area_basic_scrollarea() -> impl IntoView {
    view! {
        <ScrollArea class="h-56 w-full max-w-sm rounded-lg border">
            <div class="flex flex-col gap-3 p-4 text-sm">
                <h4 class="font-medium leading-none">"Terms of Service"</h4>
                <p class="text-muted-foreground">"By using this service you agree to these terms. Read them before you go on; they say what you can expect from us and what we expect from you."</p>
                <p class="text-muted-foreground">"You may use the service for any lawful purpose. You keep the rights to what you upload, and you give us permission to store and show it so the service can work."</p>
                <p class="text-muted-foreground">"We may change the service or these terms. When a change matters we will tell you ahead of time, and if you keep using the service you accept it."</p>
                <p class="text-muted-foreground">"You can close your account whenever you like. We can suspend an account that breaks these terms, after a warning where that is possible."</p>
            </div>
        </ScrollArea>
    }
}
// </scroll-area-basic-scrollarea>

// <scroll-area-both-orientations>
fn scroll_area_both_orientations() -> impl IntoView {
    let roles = ["Engineer", "Designer", "Manager", "Analyst"];
    let departments = ["Product", "Marketing", "Operations"];
    let places = ["New York", "London", "Berlin", "Tokyo", "Sydney"];
    view! {
        <ScrollArea class="h-72 w-full max-w-md rounded-lg border">
            <Table class="min-w-[44rem]">
                <TableHeader>
                    <TableRow>
                        <TableHead>"Name"</TableHead>
                        <TableHead>"Email"</TableHead>
                        <TableHead>"Role"</TableHead>
                        <TableHead>"Department"</TableHead>
                        <TableHead>"Location"</TableHead>
                        <TableHead>"Status"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {(1..=20)
                        .map(|n| view! {
                            <TableRow>
                                <TableCell class="font-medium">{format!("Person {n}")}</TableCell>
                                <TableCell>{format!("person{n}@example.com")}</TableCell>
                                <TableCell>{roles[n % 4]}</TableCell>
                                <TableCell>{departments[n % 3]}</TableCell>
                                <TableCell>{places[n % 5]}</TableCell>
                                <TableCell>{if n % 6 == 0 { "Away" } else { "Active" }}</TableCell>
                            </TableRow>
                        })
                        .collect_view()}
                </TableBody>
            </Table>
            <ScrollBar orientation=ScrollBarOrientation::Horizontal />
        </ScrollArea>
    }
}
// </scroll-area-both-orientations>

// <scroll-area-chat-messages>
fn scroll_area_chat_messages() -> impl IntoView {
    let messages = [
        ("Alice", "A", "10:30 AM", "Morning! Did the build go through?"),
        ("Bob", "B", "10:32 AM", "It did. Staging is on the new version."),
        ("Alice", "A", "10:33 AM", "Great. I'll start on the release notes."),
        ("Carol", "C", "10:41 AM", "Can someone look at the signup form on mobile?"),
        ("Bob", "B", "10:44 AM", "On it. The keyboard covers the button on small screens."),
        ("Carol", "C", "10:45 AM", "That's the one. Thanks!"),
        ("Alice", "A", "11:02 AM", "Notes are in the doc. Have a read when you can."),
        ("Bob", "B", "11:15 AM", "Fix is up for review."),
    ];
    view! {
        <ScrollArea class="h-72 w-full max-w-sm rounded-lg border">
            <div class="flex flex-col gap-4 p-4">
                {messages
                    .map(|(name, initials, time, text)| view! {
                        <div class="flex gap-3">
                            <Avatar>
                                <AvatarImage alt="" src=format!("https://avatar.vercel.sh/{name}") />
                                <AvatarFallback>{initials}</AvatarFallback>
                            </Avatar>
                            <div class="flex min-w-0 flex-col gap-0.5 text-sm">
                                <p class="flex items-baseline gap-2">
                                    <span class="font-medium">{name}</span>
                                    <span class="text-xs text-muted-foreground">{time}</span>
                                </p>
                                <p class="text-muted-foreground">{text}</p>
                            </div>
                        </div>
                    })
                    .collect_view()}
            </div>
        </ScrollArea>
    }
}
// </scroll-area-chat-messages>

// <scroll-area-dynamic-content>
fn scroll_area_dynamic_content() -> impl IntoView {
    let count = RwSignal::new(10);
    view! {
        <div class="flex w-full max-w-sm flex-col gap-3">
            <ScrollArea class="h-64 rounded-lg border">
                <div class="flex flex-col p-4">
                    <For each=move || 1..=count.get() key=|n| *n children=|n| view! {
                        <div class="border-b border-border py-2 text-sm last:border-0">
                            <p class="font-medium">{format!("Item {n}")}</p>
                            <p class="text-muted-foreground">{format!("Description for item {n}")}</p>
                        </div>
                    } />
                </div>
            </ScrollArea>
            <Button variant=Variant::Outline on:click=move |_| count.update(|n| *n += 5)>"Load More"</Button>
        </div>
    }
}
// </scroll-area-dynamic-content>

// <scroll-area-fixed-height-scrollarea>
fn scroll_area_fixed_height_scrollarea() -> impl IntoView {
    view! {
        <ScrollArea class="h-[200px] w-full max-w-xs rounded-lg border">
            <div class="p-4">
                <h4 class="mb-3 text-sm font-medium leading-none">"Notifications"</h4>
                {(1..=10)
                    .map(|n| view! {
                        <div class="text-sm">{format!("Notification {n}")}</div>
                        <Separator class="my-2" />
                    })
                    .collect_view()}
            </div>
        </ScrollArea>
    }
}
// </scroll-area-fixed-height-scrollarea>

// <scroll-area-horizontal-scrollarea>
fn scroll_area_horizontal_scrollarea() -> impl IntoView {
    let works = [
        ("Photo by Ornella Binni", "https://images.unsplash.com/photo-1465869185982-5a1a7522cbcb?auto=format&fit=crop&w=300&q=80"),
        ("Photo by Tom Byrom", "https://images.unsplash.com/photo-1548516173-3cabfa4607e9?auto=format&fit=crop&w=300&q=80"),
        ("Photo by Vladimir Malyavko", "https://images.unsplash.com/photo-1494337480532-3725c85fd2ab?auto=format&fit=crop&w=300&q=80"),
        ("From Unsplash", "https://images.unsplash.com/photo-1650804068570-7fb2e3dbf888?auto=format&fit=crop&w=300&q=80"),
        ("From Unsplash", "https://images.unsplash.com/photo-1602146057681-08560aee8cde?auto=format&fit=crop&w=300&q=80"),
    ];
    view! {
        <ScrollArea class="w-full max-w-sm whitespace-nowrap rounded-lg border">
            <div class="flex w-max gap-4 p-4">
                {works
                    .map(|(caption, art)| view! {
                        <figure class="shrink-0">
                            <div class="overflow-hidden rounded-lg">
                                <img alt="" class="aspect-[3/4] h-48 w-36 object-cover" height="400" width="300" src=art />
                            </div>
                            <figcaption class="pt-2 text-xs text-muted-foreground">{caption}</figcaption>
                        </figure>
                    })
                    .collect_view()}
            </div>
            <ScrollBar orientation=ScrollBarOrientation::Horizontal />
        </ScrollArea>
    }
}
// </scroll-area-horizontal-scrollarea>

// <scroll-area-scrollable-tags>
fn scroll_area_scrollable_tags() -> impl IntoView {
    let tags = ["React", "Next.js", "Leptos", "Rust", "TypeScript", "Tailwind CSS", "WebAssembly", "PostgreSQL", "GraphQL", "Docker"];
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <h4 class="text-sm font-medium leading-none">"Technologies"</h4>
            <ScrollArea class="whitespace-nowrap rounded-lg border">
                <div class="flex w-max gap-2 p-3">
                    {tags.map(|tag| view! { <Badge variant=BadgeVariant::Secondary>{tag}</Badge> }).collect_view()}
                </div>
                <ScrollBar orientation=ScrollBarOrientation::Horizontal />
            </ScrollArea>
        </div>
    }
}
// </scroll-area-scrollable-tags>

// <scroll-area-with-resizablehandle>
fn scroll_area_with_resizablehandle() -> impl IntoView {
    view! {
        <Resizable class="h-64 w-full max-w-lg rounded-lg border">
            <ResizablePanel default_size=40.0 min_size=20.0>
                <ScrollArea class="h-64">
                    <div class="p-4 text-sm">
                        <h4 class="mb-3 font-medium leading-none">"Files"</h4>
                        {(1..=20).map(|n| view! { <div class="py-1 text-muted-foreground">{format!("file-{n}.rs")}</div> }).collect_view()}
                    </div>
                </ScrollArea>
            </ResizablePanel>
            <ResizableResizeTrigger with_handle=true />
            <ResizablePanel default_size=60.0 min_size=20.0>
                <ScrollArea class="h-64">
                    <div class="flex flex-col gap-3 p-4 text-sm">
                        <h4 class="font-medium leading-none">"Preview"</h4>
                        {(1..=8)
                            .map(|n| view! {
                                <p class="text-muted-foreground">{format!("Paragraph {n}. Pick a file on the left to read it here; this side scrolls without moving the list.")}</p>
                            })
                            .collect_view()}
                    </div>
                </ScrollArea>
            </ResizablePanel>
        </Resizable>
    }
}
// </scroll-area-with-resizablehandle>
