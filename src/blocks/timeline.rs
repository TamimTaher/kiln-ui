//! Timeline blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK, DOWNLOAD, MESSAGE_SQUARE, ROCKET, ROTATE_CCW, USER_PLUS};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "timeline",
    title: "Timeline",
    summary: "Things in the order they happened: a feed by day, cards either side of a spine, and a history of payments.",
    examples: &[
        ("timeline-activity-feed", "Activity Feed Timeline", "Time lenses", "A feed of events down a line, grouped under Today and Yesterday, each with its time."),
        ("timeline-alternating-cards", "Alternating Cards Timeline", "Layouts and spines", "A company's history down a center line, with a card for each year on alternating sides."),
        ("timeline-billing-history", "Billing History Timeline", "Money and accounts", "A subscription's history as a timeline: payments, a plan change and a failed charge, with the amount on each."),
    ],
    source: include_str!("timeline.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "timeline-activity-feed" => timeline_activity_feed().into_any(),
        "timeline-alternating-cards" => timeline_alternating_cards().into_any(),
        "timeline-billing-history" => timeline_billing_history().into_any(),
        _ => ().into_any(),
    }
}

// <timeline-activity-feed>
fn timeline_activity_feed() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Activity"</h2>
                    <p class="mt-5 text-xs font-medium uppercase tracking-wider text-muted-foreground">"Today"</p>
                    <ol class="mt-3 border-l border-border pl-6">
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.95rem] top-0.5 flex size-5 items-center justify-center rounded-full bg-background text-muted-foreground ring-1 ring-border [&_svg]:size-3"><Icon d=ROCKET /></span>
                            <p class="text-sm"><span class="font-medium">"Amara"</span>" deployed api@2.8.1 to production"</p>
                            <time class="text-xs text-muted-foreground">"10:42"</time>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.95rem] top-0.5 flex size-5 items-center justify-center rounded-full bg-background text-muted-foreground ring-1 ring-border [&_svg]:size-3"><Icon d=CHECK /></span>
                            <p class="text-sm"><span class="font-medium">"Jonas"</span>" approved the release"</p>
                            <time class="text-xs text-muted-foreground">"10:40"</time>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.95rem] top-0.5 flex size-5 items-center justify-center rounded-full bg-background text-muted-foreground ring-1 ring-border [&_svg]:size-3"><Icon d=MESSAGE_SQUARE /></span>
                            <p class="text-sm"><span class="font-medium">"Rina"</span>" commented on the pricing page review"</p>
                            <time class="text-xs text-muted-foreground">"09:15"</time>
                        </li>
                    </ol>
                    <p class="mt-5 text-xs font-medium uppercase tracking-wider text-muted-foreground">"Yesterday"</p>
                    <ol class="mt-3 border-l border-border pl-6">
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.95rem] top-0.5 flex size-5 items-center justify-center rounded-full bg-background text-muted-foreground ring-1 ring-border [&_svg]:size-3"><Icon d=ROTATE_CCW /></span>
                            <p class="text-sm"><span class="font-medium">"Leo"</span>" rolled back web@4.1.0"</p>
                            <time class="text-xs text-muted-foreground">"17:03"</time>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.95rem] top-0.5 flex size-5 items-center justify-center rounded-full bg-background text-muted-foreground ring-1 ring-border [&_svg]:size-3"><Icon d=USER_PLUS /></span>
                            <p class="text-sm"><span class="font-medium">"Dana"</span>" invited Priya to the workspace"</p>
                            <time class="text-xs text-muted-foreground">"11:20"</time>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </timeline-activity-feed>

// <timeline-alternating-cards>
fn timeline_alternating_cards() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-4xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Timeline"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"How we got here"</h2>
                </div>
                <ol class="relative mt-12 grid gap-8 before:absolute before:left-3 before:top-0 before:h-full before:w-px before:bg-border @3xl:before:left-1/2">
                    <li class="relative grid gap-4 pl-10 @3xl:grid-cols-2 @3xl:gap-12 @3xl:pl-0">
                        <span class="absolute left-3 top-5 size-3 -translate-x-1/2 rounded-full bg-primary ring-4 ring-background @3xl:left-1/2" aria-hidden="true"></span>
                        <div class="rounded-xl border border-border bg-card p-5 ">
                            <p class="font-mono text-sm text-muted-foreground">"2020"</p>
                            <h3 class="mt-1 font-semibold">"A rollback script"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"Written on a train, to stop Friday outages at one company."</p>
                        </div>
                    </li>
                    <li class="relative grid gap-4 pl-10 @3xl:grid-cols-2 @3xl:gap-12 @3xl:pl-0">
                        <span class="absolute left-3 top-5 size-3 -translate-x-1/2 rounded-full bg-primary ring-4 ring-background @3xl:left-1/2" aria-hidden="true"></span>
                        <div class="rounded-xl border border-border bg-card p-5 @3xl:col-start-2">
                            <p class="font-mono text-sm text-muted-foreground">"2021"</p>
                            <h3 class="mt-1 font-semibold">"Forty teams"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"Friends asked for a copy. Then their friends did."</p>
                        </div>
                    </li>
                    <li class="relative grid gap-4 pl-10 @3xl:grid-cols-2 @3xl:gap-12 @3xl:pl-0">
                        <span class="absolute left-3 top-5 size-3 -translate-x-1/2 rounded-full bg-primary ring-4 ring-background @3xl:left-1/2" aria-hidden="true"></span>
                        <div class="rounded-xl border border-border bg-card p-5 ">
                            <p class="font-mono text-sm text-muted-foreground">"2022"</p>
                            <h3 class="mt-1 font-semibold">"A company"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"We gave it a name, a price and an office with a door."</p>
                        </div>
                    </li>
                    <li class="relative grid gap-4 pl-10 @3xl:grid-cols-2 @3xl:gap-12 @3xl:pl-0">
                        <span class="absolute left-3 top-5 size-3 -translate-x-1/2 rounded-full bg-primary ring-4 ring-background @3xl:left-1/2" aria-hidden="true"></span>
                        <div class="rounded-xl border border-border bg-card p-5 @3xl:col-start-2">
                            <p class="font-mono text-sm text-muted-foreground">"2024"</p>
                            <h3 class="mt-1 font-semibold">"The first audit"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"SOC 2, passed on the first attempt, after a very long spring."</p>
                        </div>
                    </li>
                    <li class="relative grid gap-4 pl-10 @3xl:grid-cols-2 @3xl:gap-12 @3xl:pl-0">
                        <span class="absolute left-3 top-5 size-3 -translate-x-1/2 rounded-full bg-primary ring-4 ring-background @3xl:left-1/2" aria-hidden="true"></span>
                        <div class="rounded-xl border border-border bg-card p-5 ">
                            <p class="font-mono text-sm text-muted-foreground">"2026"</p>
                            <h3 class="mt-1 font-semibold">"Two thousand teams"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"And four million releases that could each be taken back."</p>
                        </div>
                    </li>
                </ol>
            </div>
        </section>
    }
}
// </timeline-alternating-cards>

// <timeline-billing-history>
fn timeline_billing_history() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Billing history"</h2>
                            <p class="text-sm text-muted-foreground">"Team plan, 8 seats."</p>
                        </div>
                        <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Download all"</Button>
                    </div>
                    <ol class="mt-5 border-l border-border pl-6">
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 size-3.5 rounded-full border-2 border-background bg-emerald-500"></span>
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4">
                                <p class="text-sm font-medium">"Payment received"</p>
                                <p class="text-sm tabular-nums ">"$232.00"</p>
                            </div>
                            <p class="text-xs text-muted-foreground">"Jun 1, 2026 · Card ending 4242"</p>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 size-3.5 rounded-full border-2 border-background bg-primary"></span>
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4">
                                <p class="text-sm font-medium">"Upgraded to Team"</p>
                                <p class="text-sm tabular-nums text-muted-foreground">"+$17.00 a seat"</p>
                            </div>
                            <p class="text-xs text-muted-foreground">"May 14, 2026 · By Amara Okafor"</p>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 size-3.5 rounded-full border-2 border-background bg-emerald-500"></span>
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4">
                                <p class="text-sm font-medium">"Payment received"</p>
                                <p class="text-sm tabular-nums ">"$96.00"</p>
                            </div>
                            <p class="text-xs text-muted-foreground">"May 1, 2026 · Card ending 4242"</p>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 size-3.5 rounded-full border-2 border-background bg-destructive"></span>
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4">
                                <p class="text-sm font-medium">"Payment failed"</p>
                                <p class="text-sm tabular-nums text-destructive">"$96.00"</p>
                            </div>
                            <p class="text-xs text-muted-foreground">"Apr 1, 2026 · Card declined, retried Apr 3"</p>
                        </li>
                        <li class="relative pb-5 last:pb-0">
                            <span class="absolute -left-[1.85rem] top-1 size-3.5 rounded-full border-2 border-background bg-muted-foreground"></span>
                            <div class="flex flex-wrap items-baseline justify-between gap-x-4">
                                <p class="text-sm font-medium">"Trial started"</p>
                                <p class="text-sm tabular-nums text-muted-foreground">"$0.00"</p>
                            </div>
                            <p class="text-xs text-muted-foreground">"Mar 18, 2026 · 14 days"</p>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </timeline-billing-history>
