//! Profile blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, MESSAGE_SQUARE};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::progress::Progress;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "profile",
    title: "Profile",
    summary: "A person's page: what they have been doing, how they are performing, and what they are reading.",
    examples: &[
        ("profile-activity-timeline", "Activity Timeline Profile", "Team dashboards", "A teammate's profile with a timeline of what they did lately, newest first."),
        ("profile-athlete-performance", "Athlete Performance Profile", "Personal stats", "An athlete's season: three headline figures, the last eight weeks as bars, and personal bests."),
        ("profile-book-reader", "Book Reader Reading Goal Profile", "Personal stats", "A reader's year: a ring for the goal, and the books in progress with how far along each is."),
    ],
    source: include_str!("profile.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "profile-activity-timeline" => profile_activity_timeline().into_any(),
        "profile-athlete-performance" => profile_athlete_performance().into_any(),
        "profile-book-reader" => profile_book_reader().into_any(),
        _ => ().into_any(),
    }
}

// <profile-activity-timeline>
fn profile_activity_timeline() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <header class="flex flex-wrap items-center gap-4">
                        <Avatar class="size-16"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                        <div class="min-w-0 flex-1">
                            <h1 class="text-xl font-semibold tracking-tight">"Jonas Keller"</h1>
                            <p class="text-sm text-muted-foreground">"Staff Engineer · Zurich"</p>
                        </div>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=MESSAGE_SQUARE />"Message"</Button>
                    </header>
                    <ol class="mt-6 border-l border-border pl-6">
                        <li class="relative pb-6 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 flex size-4 items-center justify-center rounded-full border-2 border-background bg-emerald-500"></span>
                            <p class="text-sm"><span class="font-medium">"Deployed"</span>" api@2.8.1 to production"</p>
                            <p class="text-xs text-muted-foreground">"Today, 10:42"</p>
                        </li>
                        <li class="relative pb-6 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 flex size-4 items-center justify-center rounded-full border-2 border-background bg-primary"></span>
                            <p class="text-sm"><span class="font-medium">"Reviewed"</span>" “Queue stalls after 500 jobs”"</p>
                            <p class="text-xs text-muted-foreground">"Today, 09:15"</p>
                        </li>
                        <li class="relative pb-6 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 flex size-4 items-center justify-center rounded-full border-2 border-background bg-amber-500"></span>
                            <p class="text-sm"><span class="font-medium">"Rolled back"</span>" web@4.1.0 after an error spike"</p>
                            <p class="text-xs text-muted-foreground">"Yesterday, 17:03"</p>
                        </li>
                        <li class="relative pb-6 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 flex size-4 items-center justify-center rounded-full border-2 border-background bg-primary"></span>
                            <p class="text-sm"><span class="font-medium">"Opened"</span>" a pull request: faster cache keys"</p>
                            <p class="text-xs text-muted-foreground">"Mon, 14:20"</p>
                        </li>
                        <li class="relative pb-6 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 flex size-4 items-center justify-center rounded-full border-2 border-background bg-muted-foreground"></span>
                            <p class="text-sm"><span class="font-medium">"Joined"</span>" the on-call rota for June"</p>
                            <p class="text-xs text-muted-foreground">"Jun 1"</p>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </profile-activity-timeline>

// <profile-athlete-performance>
fn profile_athlete_performance() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <header class="flex flex-wrap items-center gap-4">
                        <Avatar class="size-16"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                        <div class="min-w-0 flex-1">
                            <h1 class="text-xl font-semibold tracking-tight">"Rina Sato"</h1>
                            <p class="text-sm text-muted-foreground">"Distance runner · Kyoto"</p>
                        </div>
                        <Badge variant=BadgeVariant::Success>"In season"</Badge>
                    </header>
                    <dl class="mt-6 grid grid-cols-3 gap-3 text-center">
                        <div class="rounded-lg border border-border p-3"><dd class="text-2xl font-semibold tabular-nums">"412 km"</dd><dt class="text-xs text-muted-foreground">"This season"</dt></div>
                        <div class="rounded-lg border border-border p-3"><dd class="text-2xl font-semibold tabular-nums">"4:38"</dd><dt class="text-xs text-muted-foreground">"Average pace"</dt></div>
                        <div class="rounded-lg border border-border p-3"><dd class="text-2xl font-semibold tabular-nums">"52"</dd><dt class="text-xs text-muted-foreground">"Resting pulse"</dt></div>
                    </dl>
                    <div class="mt-6">
                        <p class="text-sm font-medium">"Kilometers a week"</p>
                        <div class="mt-3 flex h-28 items-end gap-2" role="img" aria-label="Weekly distance over eight weeks, from 38 to 64 kilometers">
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:57.0%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"38"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:66.0%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"44"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:61.5%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"41"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:78.0%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"52"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:73.5%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"49"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:87.0%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"58"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:82.5%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"55"</span></span>
                            <span class="flex flex-1 flex-col items-center gap-1"><span class="w-full rounded-t bg-primary/70" style="height:96.0%"></span><span class="text-[10px] tabular-nums text-muted-foreground">"64"</span></span>
                        </div>
                    </div>
                    <ul class="mt-6 grid gap-2 border-t border-border pt-4 text-sm">
                        <li class="flex justify-between"><span class="text-muted-foreground">"5 km"</span><span class="font-medium tabular-nums">"17:52"</span></li>
                        <li class="flex justify-between"><span class="text-muted-foreground">"10 km"</span><span class="font-medium tabular-nums">"37:08"</span></li>
                        <li class="flex justify-between"><span class="text-muted-foreground">"Half marathon"</span><span class="font-medium tabular-nums">"1:21:40"</span></li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </profile-athlete-performance>

// <profile-book-reader>
fn profile_book_reader() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <header class="flex flex-wrap items-center gap-4">
                        <Avatar class="size-16"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                        <div class="min-w-0 flex-1">
                            <h1 class="text-xl font-semibold tracking-tight">"Leo Tran"</h1>
                            <p class="text-sm text-muted-foreground">"Reads on trains"</p>
                        </div>

                    </header>
                    <div class="mt-6 flex flex-wrap items-center gap-6">
                        <div class="relative flex size-28 shrink-0 items-center justify-center rounded-full" style="background:conic-gradient(var(--primary) 60%, var(--muted) 0)" role="img" aria-label="18 of 30 books read this year">
                            <div class="flex size-22 flex-col items-center justify-center rounded-full bg-card"><span class="text-2xl font-semibold tabular-nums">"18"</span><span class="text-xs text-muted-foreground">"of 30"</span></div>
                        </div>
                        <div>
                            <p class="font-medium">"2026 reading goal"</p>
                            <p class="text-sm text-muted-foreground">"Two books ahead of schedule."</p>
                            <p class="mt-2 text-sm text-muted-foreground">"5,940 pages so far"</p>
                        </div>
                    </div>
                    <p class="mt-6 text-sm font-medium">"Reading now"</p>
                    <ul class="mt-3 grid gap-4">
                        <li class="flex items-center gap-3">
                            <span class="h-14 w-10 shrink-0 rounded-sm border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"The Salt Road"</span><span class="block text-sm text-muted-foreground">"Ines Marlowe"</span><Progress aria_label="The Salt Road, progress" value=72.0 class="mt-2" /></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"72%"</span>
                        </li>
                        <li class="flex items-center gap-3">
                            <span class="h-14 w-10 shrink-0 rounded-sm border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"A Field Guide to Getting Lost Again"</span><span class="block text-sm text-muted-foreground">"Tomas Reyes"</span><Progress aria_label="A Field Guide to Getting Lost Again, progress" value=35.0 class="mt-2" /></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"35%"</span>
                        </li>
                        <li class="flex items-center gap-3">
                            <span class="h-14 w-10 shrink-0 rounded-sm border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Small Engines"</span><span class="block text-sm text-muted-foreground">"Aiko Mori"</span><Progress aria_label="Small Engines, progress" value=8.0 class="mt-2" /></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"8%"</span>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </profile-book-reader>
