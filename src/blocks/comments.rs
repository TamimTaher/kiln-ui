//! Comments blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BRANCH, CHECK, CIRCLE_CHECK, CLOCK, PENCIL, TAG};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::label::Label;
use crate::ui::switch::Switch;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "comments",
    title: "Comments",
    summary: "Discussion under a piece of work: comments among the events around them, a review that needs approval, and a way to speak without a name.",
    examples: &[
        ("comments-activity-stream", "Activity Stream Comments", "Views and records", "Comments and events in one stream, in the order they happened, with a box to add to it."),
        ("comments-approval-workflow", "Approval Workflow Comments", "Approvals and ownership", "A review thread with who has to approve and who has. Your own verdict is a choice of two buttons."),
        ("comments-anonymous-posting", "Anonymous Posting Comments", "Privacy and access", "A comment box with a switch for posting without your name. The preview above it shows how you will appear."),
    ],
    source: include_str!("comments.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "comments-activity-stream" => comments_activity_stream().into_any(),
        "comments-approval-workflow" => comments_approval_workflow().into_any(),
        "comments-anonymous-posting" => comments_anonymous_posting().into_any(),
        _ => ().into_any(),
    }
}

// <comments-activity-stream>
fn comments_activity_stream() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Activity"</h2>
                    <ol class="mt-5 grid gap-5">
                        <li class="flex items-center gap-3 text-sm text-muted-foreground"><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=BRANCH /></span><span>"Jonas opened this pull request"</span><span class="ml-auto shrink-0 text-xs">"Mon 14:20"</span></li>
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Rina Sato"</span><span class="text-muted-foreground">" · Mon 15:02"</span></p>
                                <p class="mt-1 text-pretty text-sm">"The empty state still says “No releases”. Can we say what to do instead?"</p>

                            </div>
                        </li>
                        <li class="flex items-center gap-3 text-sm text-muted-foreground"><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=TAG /></span><span>"Jonas added the label design-review"</span><span class="ml-auto shrink-0 text-xs">"Mon 15:10"</span></li>
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Jonas Keller"</span><span class="text-muted-foreground">" · Mon 16:45"</span></p>
                                <p class="mt-1 text-pretty text-sm">"Good catch. Changed to “Ship your first release”, with the button under it."</p>

                            </div>
                        </li>
                        <li class="flex items-center gap-3 text-sm text-muted-foreground"><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-muted [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"All checks passed"</span><span class="ml-auto shrink-0 text-xs">"Mon 16:52"</span></li>
                    </ol>
                    <form class="mt-5 flex gap-3 border-t border-border pt-5" on:submit=|ev| ev.prevent_default()>
                        <Avatar class="size-8"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                        <div class="grid flex-1 gap-2"><Textarea attr:rows="2" attr:aria-label="Add a comment" attr:placeholder="Add a comment" /><Button size=Size::Sm class="justify-self-end" attr:r#type="submit">"Comment"</Button></div>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </comments-activity-stream>

// <comments-approval-workflow>
fn comments_approval_workflow() -> impl IntoView {
    let verdict = RwSignal::new("");
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <h2 class="font-semibold">"Review: pricing page copy"</h2>
                        <p class="text-sm text-muted-foreground" role="status">{move || match verdict.get() { "approve" => "2 of 3 approvals", _ => "1 of 3 approvals" }}</p>
                    </div>
                    <ul class="mt-4 flex flex-wrap gap-2">
                        <li class="flex items-center gap-2 rounded-full border border-border py-1 pl-1 pr-3 text-sm"><Avatar class="size-6"><AvatarFallback>"RS"</AvatarFallback></Avatar>"Rina"<span class="flex shrink-0 text-emerald-600 [&_svg]:size-3.5"><Icon d=CHECK /></span></li>
                        <li class="flex items-center gap-2 rounded-full border border-border py-1 pl-1 pr-3 text-sm"><Avatar class="size-6"><AvatarFallback>"LT"</AvatarFallback></Avatar>"Leo"<span class="flex shrink-0 text-muted-foreground [&_svg]:size-3.5"><Icon d=CLOCK /></span></li>
                        <li class="flex items-center gap-2 rounded-full border border-border py-1 pl-1 pr-3 text-sm"><Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>"You"{move || match verdict.get() { "approve" => view! { <span class="flex shrink-0 text-emerald-600 [&_svg]:size-3.5"><Icon d=CHECK /></span> }.into_any(), "changes" => view! { <span class="flex shrink-0 text-amber-600 [&_svg]:size-3.5"><Icon d=PENCIL /></span> }.into_any(), _ => view! { <span class="flex shrink-0 text-muted-foreground [&_svg]:size-3.5"><Icon d=CLOCK /></span> }.into_any() }}</li>
                    </ul>
                    <ol class="mt-5 grid gap-5 border-t border-border pt-5">
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Rina Sato"</span><span class="text-muted-foreground">" · 2 hours ago"</span></p>
                                <p class="mt-1 text-pretty text-sm">"Approved. The second headline is the stronger one."</p>

                            </div>
                        </li>
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Leo Tran"</span><span class="text-muted-foreground">" · 1 hour ago"</span></p>
                                <p class="mt-1 text-pretty text-sm">"Not sure about “no card needed”. Legal wanted that reworded last time."</p>

                            </div>
                        </li>
                    </ol>
                    <div class="mt-5 grid gap-3 border-t border-border pt-5">
                        <Textarea attr:rows="2" attr:aria-label="Your review" attr:placeholder="Leave a note with your verdict" />
                        <div class="flex justify-end gap-2" role="group" aria-label="Your verdict">
                            <Button variant=Variant::Outline attr:aria-pressed=move || (verdict.get() == "changes").to_string() on:click=move |_| verdict.set("changes")>"Request changes"</Button>
                            <Button attr:aria-pressed=move || (verdict.get() == "approve").to_string() on:click=move |_| verdict.set("approve")><Icon d=CHECK />"Approve"</Button>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </comments-approval-workflow>

// <comments-anonymous-posting>
fn comments_anonymous_posting() -> impl IntoView {
    let hidden = RwSignal::new(true);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Feedback on the reorg"</h2>
                    <ol class="mt-5 grid gap-5">
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"?"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Anonymous"</span><span class="text-muted-foreground">" · Yesterday"</span></p>
                                <p class="mt-1 text-pretty text-sm">"Two teams now own the same service. Who is on call for it?"</p>

                            </div>
                        </li>
                        <li class="flex gap-3">
                            <Avatar class="size-8"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                            <div class="min-w-0 flex-1">
                                <p class="text-sm"><span class="font-medium">"Dana Novak"</span><span class="text-muted-foreground">" · Today"</span></p>
                                <p class="mt-1 text-pretty text-sm">"Fair question. We will publish the rota by Friday."</p>

                            </div>
                        </li>
                    </ol>
                    <form class="mt-5 grid gap-3 border-t border-border pt-5" on:submit=|ev| ev.prevent_default()>
                        <p class="flex items-center gap-2 text-sm">
                            <span class="flex size-8 items-center justify-center rounded-full bg-muted text-xs font-medium">{move || if hidden.get() { "?" } else { "AO" }}</span>
                            <span>"Posting as "<span class="font-medium">{move || if hidden.get() { "Anonymous" } else { "Amara Okafor" }}</span></span>
                        </p>
                        <Textarea attr:rows="3" attr:aria-label="Your comment" attr:placeholder="Say what you think" />
                        <div class="flex flex-wrap items-center justify-between gap-3">
                            <div class="flex items-center gap-2"><Switch id="comments-anon" checked=hidden on_checked_change=Callback::new(move |on| hidden.set(on)) /><Label html_for="comments-anon">"Post without my name"</Label></div>
                            <Button attr:r#type="submit">"Post"</Button>
                        </div>
                        <p class="text-xs text-muted-foreground" class:invisible=move || !hidden.get()>"Moderators cannot see who wrote an anonymous comment."</p>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </comments-anonymous-posting>
