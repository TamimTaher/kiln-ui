//! Dashboard blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, DATABASE, DOWNLOAD};
use crate::icons::{CALENDAR, FOLDER, LAYOUT_DASHBOARD};
use crate::ui::area_chart::{Area, AreaChart};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::bar_chart::{Bar, BarChart, BarXAxis, BarYAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::{ChartTooltip, Grid, Row};
use crate::ui::data_table::{DataColumn, DataTable};
use crate::ui::progress::Progress;
use crate::ui::sidebar::{sidebar_menu_button_class, Collapsible, MenuButtonSize, Sidebar, SidebarContent, SidebarHeader, SidebarInset, SidebarMenu, SidebarMenuItem, SidebarProvider, SidebarTrigger, SidebarVariant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "dashboard",
    title: "Dashboard",
    summary: "A page of what is going on: how an API is used, what just happened, and whether the backups ran.",
    examples: &[
        ("dashboard-01", "Fieldwork Dashboard", "Overview and activity", "An inset workspace with activity metrics, an interactive area chart, and a sortable visit table."),
        ("dashboard-api-usage", "API Usage Dashboard", "API performance", "API traffic at a glance: four figures, requests per day as bars, and the busiest endpoints."),
        ("dashboard-activity-feed", "Activity Feed Dashboard", "Overview and activity", "An overview with three figures on the left and a feed of what just happened on the right."),
        ("dashboard-backup-status", "Backup Status Dashboard", "Storage and backups", "Whether the backups ran: three figures, then each database with its last backup, its size and its state."),
    ],
    source: include_str!("dashboard.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dashboard-01" => dashboard_01().into_any(),
        "dashboard-api-usage" => dashboard_api_usage().into_any(),
        "dashboard-activity-feed" => dashboard_activity_feed().into_any(),
        "dashboard-backup-status" => dashboard_backup_status().into_any(),
        _ => ().into_any(),
    }
}

// <dashboard-01>
fn dashboard_01() -> impl IntoView {
    #[derive(Clone, PartialEq)]
    struct Visit {
        id: &'static str,
        location: &'static str,
        lead: &'static str,
        status: &'static str,
        minutes: u32,
    }

    let period = RwSignal::new(false);
    let page = RwSignal::new("Overview");
    let data = Signal::derive(move || {
        let week = [7.0, 5.0, 12.0, 9.0, 15.0, 8.0, 10.0];
        let month = [5.0, 8.0, 7.0, 13.0, 11.0, 14.0, 9.0, 12.0, 15.0, 11.0, 16.0, 13.0, 17.0, 15.0];
        let visits: &[f64] = if period.get() { &month } else { &week };
        Row::daily((2026, 10, 5), &[("visits", visits)])
    });
    let table_rows = vec![
        Visit { id:"V1", location:"North Hall", lead:"Nora", status:"Confirmed", minutes:45 },
        Visit { id:"V2", location:"Studio 4", lead:"Mika", status:"In review", minutes:30 },
        Visit { id:"V3", location:"Courtyard", lead:"Lena", status:"Confirmed", minutes:75 },
        Visit { id:"V4", location:"West Annex", lead:"Jo", status:"Scheduled", minutes:60 },
        Visit { id:"V5", location:"Print Shop", lead:"Nora", status:"Confirmed", minutes:90 },
        Visit { id:"V6", location:"Reading Room", lead:"Mika", status:"Scheduled", minutes:50 },
    ];
    let columns = vec![
        DataColumn::new("location", "Location", |row: Visit| row.location.into_any())
            .searchable(|row| row.location.into()).sortable_by(|a,b| a.location.cmp(b.location)).hideable(false),
        DataColumn::new("lead", "Lead", |row: Visit| row.lead.into_any()).searchable(|row| row.lead.into()),
        DataColumn::new("status", "Status", |row: Visit| view! { <Badge variant=BadgeVariant::Outline>{row.status}</Badge> }.into_any()),
        DataColumn::new("duration", "Duration", |row: Visit| format!("{} min", row.minutes).into_any())
            .sortable_by(|a,b| a.minutes.cmp(&b.minutes)).class("text-end tabular-nums"),
    ];
    let nav = [("Overview", LAYOUT_DASHBOARD), ("Visits", CALENDAR), ("Collections", FOLDER)];
    let metrics = [("Planned visits", "24", "8 locations"), ("Confirmed", "18", "75% of planned visits"),
        ("In review", "4", "Awaiting approval"), ("Scheduled hours", "31", "Across all teams")];

    view! {
        <section data-block="dashboard-01" class="@container w-full bg-background text-foreground">
            <div class="mx-auto max-w-7xl overflow-hidden rounded-lg border">
                <SidebarProvider shortcut=false class="min-h-[34rem]">
                    <Sidebar variant=SidebarVariant::Inset collapsible=Collapsible::Icon>
                        <SidebarHeader class="border-b">
                            <div class="flex items-center gap-2 p-2 text-sm font-semibold"><Icon d=FOLDER attr:class="size-4 shrink-0" />"Fieldwork"</div>
                        </SidebarHeader>
                        <SidebarContent>
                            <nav aria-label="Dashboard sections" class="p-2">
                                <SidebarMenu>
                                    {nav.map(|(name,icon)| view! {
                                        <SidebarMenuItem>
                                            <button type="button" class=sidebar_menu_button_class(MenuButtonSize::Default)
                                                data-active=move || (page.get() == name).then_some("")
                                                aria-current=move || (page.get() == name).then_some("page")
                                                title=name on:click=move |_| page.set(name)><Icon d=icon /><span>{name}</span></button>
                                        </SidebarMenuItem>
                                    }).collect_view()}
                                </SidebarMenu>
                            </nav>
                        </SidebarContent>
                    </Sidebar>
                    <SidebarInset class="min-w-0">
                        <header class="flex flex-wrap items-center gap-2 border-b px-4 py-3">
                            <SidebarTrigger />
                            <h2 class="font-semibold">{page}</h2>
                            <Badge variant=BadgeVariant::Outline class="ms-auto">"Field surveys"</Badge>
                        </header>
                        <div class="grid min-w-0 gap-4 px-4 py-5 @2xl:px-6">
                            <div class="grid grid-cols-1 gap-3 @md:grid-cols-2 @4xl:grid-cols-4">
                                {metrics.map(|(label,number,note)| view! {
                                    <article class="min-w-0 rounded-lg border bg-card p-3">
                                        <h3 class="text-xs text-muted-foreground">{label}</h3>
                                        <p class="mt-1 text-xl font-semibold tabular-nums">{number}</p>
                                        <p class="mt-1 text-xs text-muted-foreground">{note}</p>
                                    </article>
                                }).collect_view()}
                            </div>
                            <section class="min-w-0 rounded-lg border bg-card p-3">
                                <div class="mb-2 flex flex-wrap items-center justify-between gap-3">
                                    <h3 class="text-sm font-semibold">"Visit activity"</h3>
                                    <div class="flex gap-1.5" role="group" aria-label="Activity period">
                                        <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (!period.get()).to_string()
                                            on:click=move |_| period.set(false)>"7 days"</Button>
                                        <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || period.get().to_string()
                                            on:click=move |_| period.set(true)>"14 days"</Button>
                                    </div>
                                </div>
                                <AreaChart data=data aria_label="Visits per day">
                                    <Grid horizontal=true />
                                    <Area data_key="visits" label="Visits" />
                                    <BarXAxis /><BarYAxis /><ChartTooltip />
                                </AreaChart>
                            </section>
                            <section class="min-w-0 rounded-lg border bg-card p-3">
                                <h3 class="mb-3 text-sm font-semibold">"Upcoming visits"</h3>
                                <DataTable rows=table_rows columns=columns row_key=|row: &Visit| row.id.into()
                                    label="Upcoming visits" filter_label="Filter visits" page_size=4 selectable=true header_menus=true />
                            </section>
                        </div>
                    </SidebarInset>
                </SidebarProvider>
            </div>
        </section>
    }
}
// </dashboard-01>

// <dashboard-api-usage>
fn dashboard_api_usage() -> impl IntoView {
    let rows = Row::daily((2026, 6, 1), &[("requests", &[640000.0, 655000.0, 671000.0, 668000.0, 702000.0, 410000.0, 388000.0, 690000.0, 714000.0, 731000.0, 725000.0, 760000.0, 441000.0, 402000.0])]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"API usage"</h2>
                        <p class="text-sm text-muted-foreground">"The last 14 days, all keys."</p>
                    </div>
                    <Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Export"</Button>
                </div>
                <div class="mt-5 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Requests, 14 days"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"8.42M"</p><p class="mt-1 text-xs text-emerald-600">"+12% on the 14 before"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Error rate"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"0.21%"</p><p class="mt-1 text-xs text-emerald-600">"-0.04 points"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Median latency"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"84 ms"</p><p class="mt-1 text-xs text-muted-foreground">"No change"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Active keys"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"37"</p><p class="mt-1 text-xs text-emerald-600">"+3 this week"</p></div>
                </div>
                <div class="mt-4 grid gap-4 @3xl:grid-cols-[1.6fr_1fr]">
                    <div class="rounded-xl border border-border bg-card p-5">
                        <p class="text-sm font-medium">"Requests per day"</p>
                        <div class="mt-4">
                            <BarChart data=rows aria_label="API requests per day over two weeks, lower at weekends">
                                <Grid horizontal=true />
                                <Bar data_key="requests" label="Requests" />
                                <BarXAxis />
                                <BarYAxis />
                                <ChartTooltip />
                            </BarChart>
                        </div>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5">
                        <p class="text-sm font-medium">"Busiest endpoints"</p>
                        <ul class="mt-4 grid gap-3 text-sm">
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"GET /releases"</span><span class="tabular-nums text-muted-foreground">"3.1M"</span></span><Progress aria_label="Share of requests to GET /releases" value=100.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"POST /releases"</span><span class="tabular-nums text-muted-foreground">"2.2M"</span></span><Progress aria_label="Share of requests to POST /releases" value=71.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"GET /projects"</span><span class="tabular-nums text-muted-foreground">"1.6M"</span></span><Progress aria_label="Share of requests to GET /projects" value=52.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"GET /audit"</span><span class="tabular-nums text-muted-foreground">"0.9M"</span></span><Progress aria_label="Share of requests to GET /audit" value=29.0 class="mt-1.5" /></li>
                            <li><span class="flex justify-between gap-3"><span class="truncate font-mono text-xs">"POST /rollback"</span><span class="tabular-nums text-muted-foreground">"0.2M"</span></span><Progress aria_label="Share of requests to POST /rollback" value=6.0 class="mt-1.5" /></li>
                        </ul>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </dashboard-api-usage>

// <dashboard-activity-feed>
fn dashboard_activity_feed() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Today"</h2>
                        <p class="text-sm text-muted-foreground">"Monday, June 15"</p>
                    </div>

                </div>
                <div class="mt-5 grid gap-4 @3xl:grid-cols-[1fr_1.4fr]">
                    <div class="grid content-start gap-4">
                        <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Releases today"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"23"</p><p class="mt-1 text-xs text-emerald-600">"4 in the last hour"</p></div>
                        <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Waiting for approval"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"2"</p><p class="mt-1 text-xs text-muted-foreground">"Oldest: 14 minutes"</p></div>
                        <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"On call"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"Jonas Keller"</p><p class="mt-1 text-xs text-muted-foreground">"Until Friday 09:00"</p></div>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-5">
                        <div class="flex items-center justify-between"><p class="text-sm font-medium">"Activity"</p><span class="flex items-center gap-1.5 text-xs text-muted-foreground"><span class="size-1.5 rounded-full bg-emerald-500"></span>"Live"</span></div>
                        <ol class="mt-4 grid gap-4">
                            <li class="flex gap-3 text-sm">
                                <Avatar class="size-7"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                                <span class="min-w-0 flex-1"><span class="font-medium">"Amara"</span>" deployed "<span class="font-mono text-xs">"api@2.8.1"</span></span>
                                <time class="shrink-0 text-xs text-muted-foreground">"2 min"</time>
                            </li>
                            <li class="flex gap-3 text-sm">
                                <Avatar class="size-7"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                                <span class="min-w-0 flex-1"><span class="font-medium">"Jonas"</span>" approved "<span class="font-mono text-xs">"web@4.1.2"</span></span>
                                <time class="shrink-0 text-xs text-muted-foreground">"9 min"</time>
                            </li>
                            <li class="flex gap-3 text-sm">
                                <Avatar class="size-7"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                                <span class="min-w-0 flex-1"><span class="font-medium">"Rina"</span>" opened a review on "<span class="font-mono text-xs">"pricing-page"</span></span>
                                <time class="shrink-0 text-xs text-muted-foreground">"26 min"</time>
                            </li>
                            <li class="flex gap-3 text-sm">
                                <Avatar class="size-7"><AvatarFallback>"LT"</AvatarFallback></Avatar>
                                <span class="min-w-0 flex-1"><span class="font-medium">"Leo"</span>" rolled back "<span class="font-mono text-xs">"billing-worker@1.4.0"</span></span>
                                <time class="shrink-0 text-xs text-muted-foreground">"1 h"</time>
                            </li>
                            <li class="flex gap-3 text-sm">
                                <Avatar class="size-7"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                                <span class="min-w-0 flex-1"><span class="font-medium">"Dana"</span>" invited "<span class="font-mono text-xs">"priya@lumen.dev"</span></span>
                                <time class="shrink-0 text-xs text-muted-foreground">"2 h"</time>
                            </li>
                        </ol>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </dashboard-activity-feed>

// <dashboard-backup-status>
fn dashboard_backup_status() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex flex-wrap items-center justify-between gap-3">
                    <div>
                        <h2 class="font-semibold">"Backups"</h2>
                        <p class="text-sm text-muted-foreground">"Four databases in Frankfurt."</p>
                    </div>
                    <Button size=Size::Sm>"Back up now"</Button>
                </div>
                <div class="mt-5 grid gap-4 @2xl:grid-cols-3">
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Last full backup"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"02:14 today"</p><p class="mt-1 text-xs text-muted-foreground">"Took 6 min 12 s"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Stored"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"184 GB"</p><p class="mt-1 text-xs text-muted-foreground">"30 days kept"</p></div>
                    <div class="rounded-xl border border-border bg-card p-4"><p class="text-sm text-muted-foreground">"Next run"</p><p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"In 5 h 46 min"</p><p class="mt-1 text-xs text-muted-foreground">"Every night at 02:00 UTC"</p></div>
                </div>
                <ul class="mt-4 divide-y divide-border rounded-xl border border-border bg-card">
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=DATABASE /></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"orders-primary"</span><span class="block text-muted-foreground">"Today, 02:14 · 92 GB"</span></span>
                        <Badge variant=BadgeVariant::Success>"Healthy"</Badge>
                        <Button variant=Variant::Outline size=Size::Sm>"Restore"</Button>
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=DATABASE /></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"analytics"</span><span class="block text-muted-foreground">"Today, 02:20 · 71 GB"</span></span>
                        <Badge variant=BadgeVariant::Success>"Healthy"</Badge>
                        <Button variant=Variant::Outline size=Size::Sm>"Restore"</Button>
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=DATABASE /></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"sessions"</span><span class="block text-muted-foreground">"Yesterday, 02:03 · 18 GB"</span></span>
                        <Badge variant=BadgeVariant::Warning>"Late"</Badge>
                        <Button size=Size::Sm>"Run now"</Button>
                    </li>
                    <li class="flex flex-wrap items-center gap-3 p-4">
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-5"><Icon d=DATABASE /></span>
                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"search-index"</span><span class="block text-muted-foreground">"3 days ago · 3 GB"</span></span>
                        <Badge variant=BadgeVariant::Destructive>"Failed"</Badge>
                        <Button size=Size::Sm>"Run now"</Button>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </dashboard-backup-status>
