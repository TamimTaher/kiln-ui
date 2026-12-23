//! Stats blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, TRENDING_UP};
use crate::ui::area_chart::{Area, AreaChart};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis, compact};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "stats",
    title: "Stats",
    summary: "Numbers that make a case: a figure over its chart, a year of activity, and a leaderboard.",
    examples: &[
        ("stats-area-chart-hero", "Area Chart Hero Stats", "Area and line", "One headline figure and its change, over the area chart it comes from."),
        ("stats-activity-streak", "Activity Streak Stats", "Heatmaps", "A year of days as a grid of squares, darker on busier days, with the current streak and the longest one."),
        ("stats-leaderboard-with-avatars", "Avatar Podium Leaderboard Stats", "Leaderboards", "The top three on a podium, tallest in the middle, and the rest of the ranking in a list below."),
    ],
    source: include_str!("stats.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "stats-area-chart-hero" => stats_area_chart_hero().into_any(),
        "stats-activity-streak" => stats_activity_streak().into_any(),
        "stats-leaderboard-with-avatars" => stats_leaderboard_with_avatars().into_any(),
        _ => ().into_any(),
    }
}

// <stats-area-chart-hero>
fn stats_area_chart_hero() -> impl IntoView {
    let rows = Row::categories(&["Jul", "Aug", "Sep", "Oct", "Nov", "Dec", "Jan", "Feb", "Mar", "Apr", "May", "Jun"], &[("mrr", &[155600.0, 157900.0, 161200.0, 160400.0, 164800.0, 168300.0, 171000.0, 173900.0, 176500.0, 178200.0, 181400.0, 184200.0])]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-5xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-end justify-between gap-4">
                        <div>
                            <p class="text-sm text-muted-foreground">"Monthly recurring revenue"</p>
                            <p class="mt-1 text-5xl font-semibold tabular-nums tracking-tight">"$184,200"</p>
                        </div>
                        <p class="flex items-center gap-1.5 rounded-full bg-emerald-500/15 px-2.5 py-1 text-sm font-medium text-emerald-700 dark:text-emerald-400"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"+18.4% in 12 months"</p>
                    </div>
                    <div class="mt-6">
                        <AreaChart data=rows aspect_ratio="3 / 1" aria_label="Monthly recurring revenue over twelve months, up 18 percent">
                            <Grid horizontal=true />
                            <Area data_key="mrr" label="MRR" />
                            <XAxis />
                            <YAxis format_value=|value| format!("${}", compact(value)) />
                            <ChartTooltip />
                        </AreaChart>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </stats-area-chart-hero>

// <stats-activity-streak>
fn stats_activity_streak() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-4xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-4">
                        <div>
                            <p class="text-sm text-muted-foreground">"Current streak"</p>
                            <p class="mt-1 text-4xl font-semibold tabular-nums">"23 days"</p>
                        </div>
                        <dl class="flex gap-6 text-sm">
                            <div><dt class="text-muted-foreground">"Longest"</dt><dd class="font-medium tabular-nums">"41 days"</dd></div>
                            <div><dt class="text-muted-foreground">"Active days"</dt><dd class="font-medium tabular-nums">"287 of 364"</dd></div>
                        </dl>
                    </div>
                    <div class="mt-6 overflow-x-auto">
                        <div class="grid w-max grid-flow-col grid-rows-7 gap-1" role="img" aria-label="Activity on each of the last 364 days">
                            {(0..364)
                                .map(|day| {
                                    // A made-up year: quieter at weekends, busier lately.
                                    let t = day as f64;
                                    let level = if day % 7 >= 5 { ((t * 0.7).sin() + 0.4).max(0.0) } else { 1.2 + (t / 9.0).sin() + (t * 1.3).cos() * 0.6 + t / 300.0 };
                                    let opacity = [0.08, 0.3, 0.55, 0.8, 1.0][(level.max(0.0) * 1.6) as usize % 5];
                                    view! { <span class="size-3 rounded-[3px] bg-primary" style=format!("opacity:{opacity}")></span> }
                                })
                                .collect_view()}
                        </div>
                    </div>
                    <p class="mt-3 flex items-center justify-end gap-1.5 text-xs text-muted-foreground">
                        "Less"
                        <span class="size-3 rounded-[3px] bg-primary opacity-10"></span>
                        <span class="size-3 rounded-[3px] bg-primary opacity-30"></span>
                        <span class="size-3 rounded-[3px] bg-primary opacity-60"></span>
                        <span class="size-3 rounded-[3px] bg-primary"></span>
                        "More"
                    </p>
                </div>
            </div>
        </section>
    }
}
// </stats-activity-streak>

// <stats-leaderboard-with-avatars>
fn stats_leaderboard_with_avatars() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Leaderboard"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Closed this quarter"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Deals won, by account executive."</p>
                </div>
                <div class="mx-auto mt-10 flex max-w-md items-end justify-center gap-3">
                    <div class="flex flex-1 flex-col items-center">
                        <Avatar class="size-12"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                        <p class="mt-2 text-sm font-medium">"Jonas"</p>
                        <p class="text-xs tabular-nums text-muted-foreground">"$412k"</p>
                        <div class="mt-3 flex w-full items-start justify-center rounded-t-lg bg-primary/15 pt-2 text-lg font-semibold h-20">"2"</div>
                    </div>
                    <div class="flex flex-1 flex-col items-center">
                        <Avatar class="size-12"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                        <p class="mt-2 text-sm font-medium">"Amara"</p>
                        <p class="text-xs tabular-nums text-muted-foreground">"$538k"</p>
                        <div class="mt-3 flex w-full items-start justify-center rounded-t-lg bg-primary/15 pt-2 text-lg font-semibold h-28">"1"</div>
                    </div>
                    <div class="flex flex-1 flex-col items-center">
                        <Avatar class="size-12"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                        <p class="mt-2 text-sm font-medium">"Rina"</p>
                        <p class="text-xs tabular-nums text-muted-foreground">"$377k"</p>
                        <div class="mt-3 flex w-full items-start justify-center rounded-t-lg bg-primary/15 pt-2 text-lg font-semibold h-14">"3"</div>
                    </div>
                </div>
                <ol class="mx-auto mt-6 grid max-w-md divide-y divide-border rounded-xl border border-border bg-card text-sm">
                    <li class="flex items-center gap-3 px-4 py-3">
                        <span class="w-4 tabular-nums text-muted-foreground">"4"</span>
                        <Avatar class="size-7"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                        <span class="flex-1 font-medium">"Leo Tran"</span>
                        <span class="tabular-nums text-muted-foreground">"$301k"</span>
                    </li>
                    <li class="flex items-center gap-3 px-4 py-3">
                        <span class="w-4 tabular-nums text-muted-foreground">"5"</span>
                        <Avatar class="size-7"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                        <span class="flex-1 font-medium">"Dana Novak"</span>
                        <span class="tabular-nums text-muted-foreground">"$284k"</span>
                    </li>
                    <li class="flex items-center gap-3 px-4 py-3">
                        <span class="w-4 tabular-nums text-muted-foreground">"6"</span>
                        <Avatar class="size-7"><AvatarFallback>"PS"</AvatarFallback></Avatar>
                        <span class="flex-1 font-medium">"Priya Shah"</span>
                        <span class="tabular-nums text-muted-foreground">"$251k"</span>
                    </li>
                </ol>
            </div>
        </section>
    }
}
// </stats-leaderboard-with-avatars>
