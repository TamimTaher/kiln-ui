//! Notification blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARCHIVE, BELL, CHECK, ROTATE_CCW, X};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "notification",
    title: "Notification",
    summary: "Ways an app taps you on the shoulder: a bell and its panel, a toast with a way back, and a request that wants an answer.",
    examples: &[
        ("notification-bell-dropdown", "Bell Dropdown Notification", "Bells and panels", "A bell with a count that opens a panel of notifications. Unread ones carry a dot, and one button reads them all."),
        ("notification-toast-action", "Action Toast Notification", "Toasts", "A toast that confirms what just happened and offers to undo it. A button brings it back so you can try it."),
        ("notification-approval-request", "Approval Request Notification", "Requests and tasks", "A notification that asks for a decision: who is asking and for what, with Approve and Decline in the card."),
    ],
    source: include_str!("notification.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "notification-bell-dropdown" => notification_bell_dropdown().into_any(),
        "notification-toast-action" => notification_toast_action().into_any(),
        "notification-approval-request" => notification_approval_request().into_any(),
        _ => ().into_any(),
    }
}

// <notification-bell-dropdown>
fn notification_bell_dropdown() -> impl IntoView {
    let (open, unread) = (RwSignal::new(true), RwSignal::new(2usize));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex max-w-sm flex-col items-end gap-2">
                <Button variant=Variant::Outline size=Size::Icon class="relative" attr:aria-expanded=move || open.get().to_string() attr:aria-label=move || format!("Notifications, {} unread", unread.get()) on:click=move |_| open.update(|open| *open = !*open)>
                    <Icon d=BELL />
                    <span class="absolute -right-1.5 -top-1.5 flex size-5 items-center justify-center rounded-full bg-destructive text-[10px] font-medium text-white" class:hidden=move || unread.get() == 0>{move || unread.get()}</span>
                </Button>
                <div class="w-full rounded-xl border border-border bg-popover shadow-lg" class:hidden=move || !open.get()>
                    <div class="flex items-center justify-between border-b border-border px-4 py-3">
                        <h2 class="text-sm font-semibold">"Notifications"</h2>
                        <button type="button" class="cursor-pointer text-xs text-muted-foreground hover:text-foreground disabled:opacity-50" disabled=move || unread.get() == 0 on:click=move |_| unread.set(0)>"Mark all as read"</button>
                    </div>
                    <ul class="divide-y divide-border">
                        <li class="flex items-start gap-3 px-4 py-3">
                            <Avatar class="size-8"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block">"Amara approved release 2.8"</span><span class="block text-xs text-muted-foreground">"2 min ago"</span></span>
                            <span class="mt-1.5 size-2 shrink-0 rounded-full bg-primary" class:hidden=move || unread.get() == 0 aria-label="Unread"></span>
                        </li>
                        <li class="flex items-start gap-3 px-4 py-3">
                            <Avatar class="size-8"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block">"Jonas mentioned you in #releases"</span><span class="block text-xs text-muted-foreground">"1 hour ago"</span></span>
                            <span class="mt-1.5 size-2 shrink-0 rounded-full bg-primary" class:hidden=move || unread.get() == 0 aria-label="Unread"></span>
                        </li>
                        <li class="flex items-start gap-3 px-4 py-3">
                            <Avatar class="size-8"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block">"Rina shared a dashboard with you"</span><span class="block text-xs text-muted-foreground">"Yesterday"</span></span>

                        </li>
                        <li class="flex items-start gap-3 px-4 py-3">
                            <Avatar class="size-8"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block">"Leo rolled back web@4.1.0"</span><span class="block text-xs text-muted-foreground">"Mon"</span></span>

                        </li>
                    </ul>
                    <div class="border-t border-border p-2"><Button variant=Variant::Ghost size=Size::Sm class="w-full">"See all notifications"</Button></div>
                </div>
            </div>
        </section>
    }
}
// </notification-bell-dropdown>

// <notification-toast-action>
fn notification_toast_action() -> impl IntoView {
    let state = RwSignal::new("shown");
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto flex max-w-sm flex-col items-center gap-6">
                <Button variant=Variant::Outline on:click=move |_| state.set("shown")>"Archive the conversation"</Button>
                <div role="status" class="flex w-full items-center gap-3 rounded-xl border border-border bg-popover p-4 shadow-lg" class:invisible=move || state.get() == "hidden">
                    {move || if state.get() == "undone" {
                        view! { <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=ROTATE_CCW /></span><p class="flex-1 text-sm font-medium">"Restored to your inbox."</p> }.into_any()
                    } else {
                        view! {
                            <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=ARCHIVE /></span>
                            <p class="flex-1 text-sm"><span class="block font-medium">"Conversation archived"</span><span class="block text-muted-foreground">"With Jonas Keller, 14 messages."</span></p>
                            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| state.set("undone")>"Undo"</Button>
                        }.into_any()
                    }}
                    <button type="button" class="flex cursor-pointer rounded-md p-1 text-muted-foreground hover:text-foreground [&_svg]:size-4" aria-label="Dismiss" on:click=move |_| state.set("hidden")><Icon d=X /></button>
                </div>
            </div>
        </section>
    }
}
// </notification-toast-action>

// <notification-approval-request>
fn notification_approval_request() -> impl IntoView {
    let answer = RwSignal::new("");
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto max-w-md rounded-xl border border-border bg-card p-5 shadow-sm">
                <div class="flex items-start gap-3">
                    <Avatar class="size-10"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                    <div class="min-w-0 flex-1">
                        <p class="text-sm"><span class="font-medium">"Jonas Keller"</span>" wants to deploy "<span class="font-mono text-xs">"api@2.8.1"</span>" to production."</p>
                        <p class="mt-1 text-xs text-muted-foreground">"Asked 4 minutes ago · 3 commits · all checks passed"</p>
                    </div>
                </div>
                <div class="mt-4" role="status">
                    {move || match answer.get() {
                        "" => view! {
                            <div class="flex gap-2">
                                <Button class="flex-1" on:click=move |_| answer.set("Approved")><Icon d=CHECK />"Approve"</Button>
                                <Button variant=Variant::Outline class="flex-1" on:click=move |_| answer.set("Declined")>"Decline"</Button>
                            </div>
                        }.into_any(),
                        done => view! {
                            <p class="flex items-center justify-between rounded-lg bg-muted px-3 py-2 text-sm"><span>{format!("{done} by you, just now.")}</span><button type="button" class="cursor-pointer text-muted-foreground underline underline-offset-4" on:click=move |_| answer.set("")>"Undo"</button></p>
                        }.into_any(),
                    }}
                </div>
            </div>
        </section>
    }
}
// </notification-approval-request>
