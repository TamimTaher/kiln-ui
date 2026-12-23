//! Monitoring blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, PLUS};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size};
use crate::ui::charts::{ChartTooltip, Grid, Row, XAxis, YAxis, YDomain, date, format_time};
use crate::ui::gauge_chart::{ArcStyle, Gauge};
use crate::ui::line_chart::{Line, LineChart};
use crate::ui::progress::Progress;
use crate::ui::sparkline_chart::AreaSparkline;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "monitoring",
    title: "Monitoring",
    summary: "Watching a system: how fast it answers, what wakes someone up, and how well a cache is doing.",
    examples: &[
        ("monitoring-api-latency", "API Latency Monitoring", "Latency", "Median and p95 latency over a day against a target line, with the worst endpoints listed underneath."),
        ("monitoring-alert-rules", "Alert Rules Monitoring", "Alerts and on-call", "The rules that page someone: what each watches, how severe it is, when it last fired, and a switch to silence it."),
        ("monitoring-cache-hit-rate", "Cache Hit Rate Monitoring", "Databases and storage", "A cache's hit rate on a gauge, how it moved over the day, and the keys that miss the most."),
    ],
    source: include_str!("monitoring.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "monitoring-api-latency" => monitoring_api_latency().into_any(),
        "monitoring-alert-rules" => monitoring_alert_rules().into_any(),
        "monitoring-cache-hit-rate" => monitoring_cache_hit_rate().into_any(),
        _ => ().into_any(),
    }
}

// <monitoring-api-latency>
fn monitoring_api_latency() -> impl IntoView {
    let rows: Vec<Row> = (0..24)
        .map(|hour| {
            let t = f64::from(hour);
            // Busiest, and slowest, in the evening.
            let load = (1.0 + ((t - 19.0) / 24.0 * 6.283).cos()) / 2.0;
            Row::at(date(2026, 6, 15) + t * 3_600_000.0, &[("p50", 70.0 + 30.0 * load + 4.0 * (t * 1.7).sin()), ("p95", 190.0 + 105.0 * load + 12.0 * (t * 2.3).cos())])
        })
        .collect();
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"API latency"</h2>
                        <p class="text-sm text-muted-foreground">"Last 24 hours, all regions."</p>
                    </div>
                    <Badge variant=BadgeVariant::Success>"Within target"</Badge>
                </div>
                <div class="mt-5 grid gap-4 @2xl:grid-cols-3">
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Median"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"84 ms"</p><p class="mt-1 text-xs text-emerald-600">"-3 ms on yesterday"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"p95"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"262 ms"</p><p class="mt-1 text-xs text-emerald-600">"Under the 300 ms target"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"p99"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"540 ms"</p><p class="mt-1 text-xs text-destructive">"+38 ms on yesterday"</p></div>
                </div>
                <div class="mt-4 rounded-xl border border-border bg-card p-5">
                    <LineChart data=rows y_domains=vec![("left", YDomain::Fixed(0.0, 400.0))] aria_label="Median and p95 latency over 24 hours, with p95 touching the 300 millisecond target in the evening">
                        <Grid horizontal=true row_tick_values=vec![0.0, 100.0, 200.0, 300.0, 400.0] highlight_row_values=vec![300.0] highlight_row_stroke="var(--destructive)" />
                        <Line data_key="p50" label="Median" stroke="var(--chart-3)" stroke_width=1.5 />
                        <Line data_key="p95" label="p95" />
                        <XAxis format_value=format_time />
                        <YAxis format_value=|value| format!("{value:.0} ms") width=48.0 />
                        <ChartTooltip format_value=|value| format!("{value:.0} ms") />
                    </LineChart>
                </div>
            </div>
        </section>
    }
}
// </monitoring-api-latency>

// <monitoring-alert-rules>
fn monitoring_alert_rules() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Alert rules"</h2>
                        <p class="text-sm text-muted-foreground">"Four on, one silenced. Jonas is on call."</p>
                    </div>
                    <Button size=Size::Sm><Icon d=PLUS />"New rule"</Button>
                </div>
                <ul class="mt-5 divide-y divide-border rounded-xl border border-border bg-card">
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="size-2.5 shrink-0 rounded-full bg-destructive" aria-hidden="true"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Error rate"</span><span class="block font-mono text-xs text-muted-foreground">"errors / requests > 2% for 5 min"</span></span>
                        <Badge variant=BadgeVariant::Destructive>"Page"</Badge>
                        <span class="w-28 text-right text-xs text-muted-foreground">"Firing now"</span>
                        <Switch label="Alert: Error rate" default_checked=true />
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="size-2.5 shrink-0 rounded-full bg-emerald-500" aria-hidden="true"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"p95 latency"</span><span class="block font-mono text-xs text-muted-foreground">"p95 > 300 ms for 10 min"</span></span>
                        <Badge variant=BadgeVariant::Destructive>"Page"</Badge>
                        <span class="w-28 text-right text-xs text-muted-foreground">"Fired 2 days ago"</span>
                        <Switch label="Alert: p95 latency" default_checked=true />
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="size-2.5 shrink-0 rounded-full bg-emerald-500" aria-hidden="true"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Queue depth"</span><span class="block font-mono text-xs text-muted-foreground">"queued jobs > 500"</span></span>
                        <Badge variant=BadgeVariant::Warning>"Warn"</Badge>
                        <span class="w-28 text-right text-xs text-muted-foreground">"Fired last week"</span>
                        <Switch label="Alert: Queue depth" default_checked=true />
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="size-2.5 shrink-0 rounded-full bg-muted-foreground/40" aria-hidden="true"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Disk space"</span><span class="block font-mono text-xs text-muted-foreground">"disk used > 85%"</span></span>
                        <Badge variant=BadgeVariant::Warning>"Warn"</Badge>
                        <span class="w-28 text-right text-xs text-muted-foreground">"Silenced"</span>
                        <Switch label="Alert: Disk space" />
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="size-2.5 shrink-0 rounded-full bg-emerald-500" aria-hidden="true"></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Certificate expiry"</span><span class="block font-mono text-xs text-muted-foreground">"days left < 14"</span></span>
                        <Badge variant=BadgeVariant::Secondary>"Notice"</Badge>
                        <span class="w-28 text-right text-xs text-muted-foreground">"Never fired"</span>
                        <Switch label="Alert: Certificate expiry" default_checked=true />
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </monitoring-alert-rules>

// <monitoring-cache-hit-rate>
fn monitoring_cache_hit_rate() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Cache"</h2>
                        <p class="text-sm text-muted-foreground">"redis-primary, Frankfurt."</p>
                    </div>

                </div>
                <div class="mt-5 grid gap-4 @3xl:grid-cols-[1fr_1.5fr]">
                    <div class="rounded-xl border border-border bg-card p-5">
                        <Gauge value=94.2 center_value=Some(94.2) suffix="%" format_value=|value| format!("{value:.1}") default_label="Hit rate" arc_style=ArcStyle::Solid aria_label="Cache hit rate 94.2 percent" />
                        <div class="mt-2">
                            <AreaSparkline data=vec![91.0, 92.4, 93.1, 92.8, 94.0, 95.2, 94.8, 93.9, 94.6, 95.0, 94.4, 94.2] height=40.0 aria_label="Hit rate over the last twelve hours" />
                        </div>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5">
                        <p class="text-sm font-medium">"Keys that miss most"</p>
                        <ul class="mt-4 grid gap-3 text-sm">
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"session:*"</span><span class="tabular-nums text-muted-foreground">"31% miss"</span></span><Progress aria_label="Miss rate of session:*" value=31.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"project:list:*"</span><span class="tabular-nums text-muted-foreground">"18% miss"</span></span><Progress aria_label="Miss rate of project:list:*" value=18.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"release:{id}:checks"</span><span class="tabular-nums text-muted-foreground">"12% miss"</span></span><Progress aria_label="Miss rate of release:{id}:checks" value=12.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"user:{id}:avatar"</span><span class="tabular-nums text-muted-foreground">"4% miss"</span></span><Progress aria_label="Miss rate of user:{id}:avatar" value=4.0 class="mt-1.5" /></li>
                        </ul>
                        <p class="mt-4 text-xs text-muted-foreground">"1.8 GB of 4 GB used · 212k keys · evictions: 40 a minute"</p>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </monitoring-cache-hit-rate>
