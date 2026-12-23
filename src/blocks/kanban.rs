//! Kanban blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, PLUS};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "kanban",
    title: "Kanban",
    summary: "Work as cards in columns: a sprint, a queue of bugs, and the chores of a household.",
    examples: &[
        ("kanban-agile-board", "Agile Sprint Board Kanban", "Sprint boards", "A sprint board: four columns of stories with their points and owner, under a bar for how much of the sprint is done."),
        ("kanban-bug-reports", "Bug Reports Kanban", "Bugs, tests and reviews", "Bug reports from new to fixed, each card with its severity and where it was seen."),
        ("kanban-chore-organizer", "Chore Organizer Kanban", "Personal boards", "A household's chores in three columns. A button on each card moves it one column on, and the counts follow."),
    ],
    source: include_str!("kanban.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "kanban-agile-board" => kanban_agile_board().into_any(),
        "kanban-bug-reports" => kanban_bug_reports().into_any(),
        "kanban-chore-organizer" => kanban_chore_organizer().into_any(),
        _ => ().into_any(),
    }
}

// <kanban-agile-board>
fn kanban_agile_board() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-end justify-between gap-4">
                    <div><h2 class="text-xl font-semibold tracking-tight">"Sprint 48"</h2><p class="text-sm text-muted-foreground">"Jun 8 to Jun 19 · 4 days left"</p></div>
                    <div class="w-56"><p class="mb-1.5 flex justify-between text-xs text-muted-foreground"><span>"21 of 34 points"</span><span>"62%"</span></p><Progress aria_label="Sprint progress" value=62.0 /></div>
                </div>
                <div class="mt-6">
                    <div class="flex gap-4 overflow-x-auto pb-2" role="group" aria-label="Sprint 48 board">
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"To do"<span class="tabular-nums text-muted-foreground">"2"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Paginate the audit API"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"3"</span><span class="flex-1">"API-212"</span><Avatar class="size-5"><AvatarFallback>"LT"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Empty state for projects"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"2"</span><span class="flex-1">"WEB-88"</span><Avatar class="size-5"><AvatarFallback>"RS"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"In progress"<span class="tabular-nums text-muted-foreground">"2"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Let the worker pool grow"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"5"</span><span class="flex-1">"CORE-41"</span><Avatar class="size-5"><AvatarFallback>"JK"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Rollback keeps env vars"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"3"</span><span class="flex-1">"CORE-39"</span><Avatar class="size-5"><AvatarFallback>"AO"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"In review"<span class="tabular-nums text-muted-foreground">"1"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Weekly digest email"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"5"</span><span class="flex-1">"WEB-85"</span><Avatar class="size-5"><AvatarFallback>"DN"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"Done"<span class="tabular-nums text-muted-foreground">"3"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Approve from mobile"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"8"</span><span class="flex-1">"APP-17"</span><Avatar class="size-5"><AvatarFallback>"PS"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Faster cache keys"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"5"</span><span class="flex-1">"CORE-37"</span><Avatar class="size-5"><AvatarFallback>"JK"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Fix time zone slip"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><span class="rounded bg-muted px-1.5 py-0.5 font-mono">"3"</span><span class="flex-1">"CORE-40"</span><Avatar class="size-5"><AvatarFallback>"AO"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </kanban-agile-board>

// <kanban-bug-reports>
fn kanban_bug_reports() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Bugs"</h2>
                        <p class="text-sm text-muted-foreground">"Nine open, two critical."</p>
                    </div>
                    <Button size=Size::Sm><Icon d=PLUS />"Report a bug"</Button>
                </div>
                <div class="mt-6">
                    <div class="flex gap-4 overflow-x-auto pb-2" role="group" aria-label="Bug reports by state">
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"New"<span class="tabular-nums text-muted-foreground">"2"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Queue stalls after 500 jobs"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Destructive>"Critical"</Badge><span class="flex-1">"api · 3 reports"</span></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Digest email shows UTC"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Secondary>"Low"</Badge><span class="flex-1">"web · 1 report"</span></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"Confirmed"<span class="tabular-nums text-muted-foreground">"2"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Rollback loses env vars"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Warning>"High"</Badge><span class="flex-1">"core · 2 reports"</span><Avatar class="size-5"><AvatarFallback>"AO"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Avatar upload fails on 5 MB"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Info>"Medium"</Badge><span class="flex-1">"web · 4 reports"</span><Avatar class="size-5"><AvatarFallback>"RS"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"Fixing"<span class="tabular-nums text-muted-foreground">"1"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Approve button double-fires"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Destructive>"Critical"</Badge><span class="flex-1">"app · 6 reports"</span><Avatar class="size-5"><AvatarFallback>"PS"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                        <section class="w-64 shrink-0 rounded-xl bg-muted/50 p-3">
                            <h3 class="flex items-center justify-between px-1 text-sm font-medium">"Fixed"<span class="tabular-nums text-muted-foreground">"2"</span></h3>
                            <ul class="mt-3 grid gap-2">
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Slow first load of pipelines"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Info>"Medium"</Badge><span class="flex-1">"web"</span><Avatar class="size-5"><AvatarFallback>"JK"</AvatarFallback></Avatar></div>
                                </li>
                                <li class="rounded-lg border border-border bg-card p-3 shadow-xs">
                                    <p class="text-sm font-medium">"Wrong plan on invoice"</p>
                                    <div class="mt-2 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Warning>"High"</Badge><span class="flex-1">"billing"</span><Avatar class="size-5"><AvatarFallback>"DN"</AvatarFallback></Avatar></div>
                                </li>
                            </ul>
                        </section>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </kanban-bug-reports>

// <kanban-chore-organizer>
fn kanban_chore_organizer() -> impl IntoView {
    // A chore, who does it, and the column it is in.
    let chores = RwSignal::new(vec![
        ("Take out the recycling", "Leo", 0usize),
        ("Water the plants", "Rina", 0),
        ("Book the plumber", "Amara", 0),
        ("Laundry", "Leo", 1),
        ("Groceries", "Rina", 2),
    ]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <h2 class="text-xl font-semibold tracking-tight">"This week at home"</h2>
                <div class="mt-6 grid gap-4 @2xl:grid-cols-3">
                    {["To do", "Doing", "Done"]
                        .into_iter()
                        .enumerate()
                        .map(|(column, name)| view! {
                            <section class="rounded-xl bg-muted/50 p-3">
                                <h3 class="flex items-center justify-between px-1 text-sm font-medium">{name}<span class="tabular-nums text-muted-foreground">{move || chores.with(|all| all.iter().filter(|chore| chore.2 == column).count())}</span></h3>
                                <ul class="mt-3 grid gap-2">
                                    {move || chores.get()
                                        .into_iter()
                                        .enumerate()
                                        .filter(|(_, chore)| chore.2 == column)
                                        .map(|(i, (what, who, _))| view! {
                                            <li class="flex items-center gap-2 rounded-lg border border-border bg-card p-3 shadow-xs">
                                                <span class="min-w-0 flex-1 text-sm" class:line-through={column == 2} class:text-muted-foreground={column == 2}><span class="block font-medium">{what}</span><span class="block text-xs text-muted-foreground">{who}</span></span>
                                                {(column < 2).then(|| view! {
                                                    <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label=format!("Move “{what}” on") on:click=move |_| chores.update(|all| all[i].2 += 1)><Icon d=ARROW_RIGHT /></Button>
                                                })}
                                            </li>
                                        })
                                        .collect_view()}
                                </ul>
                            </section>
                        })
                        .collect_view()}
                </div>
                <div class="mt-4">
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| chores.update(|all| all.iter_mut().for_each(|chore| chore.2 = 0))>"Start the week again"</Button>
                </div>
            </div>
        </section>
    }
}
// </kanban-chore-organizer>
