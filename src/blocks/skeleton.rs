//! Skeleton blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::skeleton::Skeleton;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "skeleton",
    title: "Skeleton",
    summary: "The shape of a screen while it loads: a card, a table and a dashboard.",
    examples: &[
        ("skeleton-card-basic", "Basic Card Skeleton", "Cards", "A card that is still loading: a picture, two lines of text, and a person at the bottom."),
        ("skeleton-table-basic", "Basic Table Skeleton", "Tables", "A table that is still loading: a header and five rows of bars of different lengths."),
        ("skeleton-analytics-dashboard", "Analytics Dashboard Skeleton", "Dashboards and stats", "A dashboard that is still loading: four figures, a chart, and a list beside it."),
    ],
    source: include_str!("skeleton.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "skeleton-card-basic" => skeleton_card_basic().into_any(),
        "skeleton-table-basic" => skeleton_table_basic().into_any(),
        "skeleton-analytics-dashboard" => skeleton_analytics_dashboard().into_any(),
        _ => ().into_any(),
    }
}

// <skeleton-card-basic>
fn skeleton_card_basic() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto grid max-w-3xl gap-4 @2xl:grid-cols-3" aria-busy="true" aria-label="Loading cards">
                <div class="rounded-xl border border-border bg-card p-4">
                    <Skeleton class="aspect-video w-full rounded-lg" />
                    <Skeleton class="mt-4 h-4 w-3/4" />
                    <Skeleton class="mt-2 h-4 w-1/2" />
                    <div class="mt-5 flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><Skeleton class="h-3 w-24" /></div>
                </div>
                <div class="rounded-xl border border-border bg-card p-4">
                    <Skeleton class="aspect-video w-full rounded-lg" />
                    <Skeleton class="mt-4 h-4 w-3/4" />
                    <Skeleton class="mt-2 h-4 w-1/2" />
                    <div class="mt-5 flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><Skeleton class="h-3 w-24" /></div>
                </div>
                <div class="rounded-xl border border-border bg-card p-4">
                    <Skeleton class="aspect-video w-full rounded-lg" />
                    <Skeleton class="mt-4 h-4 w-3/4" />
                    <Skeleton class="mt-2 h-4 w-1/2" />
                    <div class="mt-5 flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><Skeleton class="h-3 w-24" /></div>
                </div>
            </div>
        </section>
    }
}
// </skeleton-card-basic>

// <skeleton-table-basic>
fn skeleton_table_basic() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-3xl">
                <div class="overflow-hidden rounded-xl border border-border bg-card" aria-busy="true" aria-label="Loading table">
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] gap-4 border-b border-border bg-muted/40 px-4 py-3"><Skeleton class="h-3 w-20" /><Skeleton class="h-3 w-16" /><Skeleton class="h-3 w-14" /><Skeleton class="h-3 w-10" /></div>
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] items-center gap-4 border-b border-border px-4 py-3 last:border-0">
                        <div class="flex items-center gap-3"><Skeleton class="size-7 rounded-full" /><Skeleton class="h-4 w-32" /></div>
                        <Skeleton class="h-4 w-20" />
                        <Skeleton class="h-4 w-12" />
                        <Skeleton class="h-6 w-14 rounded-full" />
                    </div>
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] items-center gap-4 border-b border-border px-4 py-3 last:border-0">
                        <div class="flex items-center gap-3"><Skeleton class="size-7 rounded-full" /><Skeleton class="h-4 w-40" /></div>
                        <Skeleton class="h-4 w-16" />
                        <Skeleton class="h-4 w-16" />
                        <Skeleton class="h-6 w-14 rounded-full" />
                    </div>
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] items-center gap-4 border-b border-border px-4 py-3 last:border-0">
                        <div class="flex items-center gap-3"><Skeleton class="size-7 rounded-full" /><Skeleton class="h-4 w-28" /></div>
                        <Skeleton class="h-4 w-24" />
                        <Skeleton class="h-4 w-10" />
                        <Skeleton class="h-6 w-14 rounded-full" />
                    </div>
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] items-center gap-4 border-b border-border px-4 py-3 last:border-0">
                        <div class="flex items-center gap-3"><Skeleton class="size-7 rounded-full" /><Skeleton class="h-4 w-36" /></div>
                        <Skeleton class="h-4 w-14" />
                        <Skeleton class="h-4 w-14" />
                        <Skeleton class="h-6 w-14 rounded-full" />
                    </div>
                    <div class="grid grid-cols-[2fr_1fr_1fr_auto] items-center gap-4 border-b border-border px-4 py-3 last:border-0">
                        <div class="flex items-center gap-3"><Skeleton class="size-7 rounded-full" /><Skeleton class="h-4 w-24" /></div>
                        <Skeleton class="h-4 w-20" />
                        <Skeleton class="h-4 w-12" />
                        <Skeleton class="h-6 w-14 rounded-full" />
                    </div>
                </div>
            </div>
        </section>
    }
}
// </skeleton-table-basic>

// <skeleton-analytics-dashboard>
fn skeleton_analytics_dashboard() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <div aria-busy="true" aria-label="Loading dashboard">
                    <div class="flex items-center justify-between"><Skeleton class="h-6 w-40" /><Skeleton class="h-8 w-24 rounded-md" /></div>
                    <div class="mt-5 grid grid-cols-2 gap-4 @3xl:grid-cols-4">
                        <div class="rounded-xl border border-border bg-card p-4"><Skeleton class="h-3 w-20" /><Skeleton class="mt-3 h-7 w-24" /><Skeleton class="mt-3 h-3 w-16" /></div>
                        <div class="rounded-xl border border-border bg-card p-4"><Skeleton class="h-3 w-20" /><Skeleton class="mt-3 h-7 w-24" /><Skeleton class="mt-3 h-3 w-16" /></div>
                        <div class="rounded-xl border border-border bg-card p-4"><Skeleton class="h-3 w-20" /><Skeleton class="mt-3 h-7 w-24" /><Skeleton class="mt-3 h-3 w-16" /></div>
                        <div class="rounded-xl border border-border bg-card p-4"><Skeleton class="h-3 w-20" /><Skeleton class="mt-3 h-7 w-24" /><Skeleton class="mt-3 h-3 w-16" /></div>
                    </div>
                    <div class="mt-4 grid gap-4 @3xl:grid-cols-[1.6fr_1fr]">
                        <div class="rounded-xl border border-border bg-card p-5">
                            <Skeleton class="h-4 w-32" />
                            <div class="mt-5 flex h-44 items-end gap-2"><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[40%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[55%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[48%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[70%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[62%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[85%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[78%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[92%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[66%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[74%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[58%]" /><Skeleton class="flex-1 rounded-t-md rounded-b-none h-[80%]" /></div>
                        </div>
                        <div class="rounded-xl border border-border bg-card p-5">
                            <Skeleton class="h-4 w-28" />
                            <div class="mt-5 grid gap-4"><div class="flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><div class="grid flex-1 gap-2"><Skeleton class="h-3 w-3/4" /><Skeleton class="h-3 w-1/2" /></div></div><div class="flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><div class="grid flex-1 gap-2"><Skeleton class="h-3 w-3/4" /><Skeleton class="h-3 w-1/2" /></div></div><div class="flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><div class="grid flex-1 gap-2"><Skeleton class="h-3 w-3/4" /><Skeleton class="h-3 w-1/2" /></div></div><div class="flex items-center gap-3"><Skeleton class="size-8 rounded-full" /><div class="grid flex-1 gap-2"><Skeleton class="h-3 w-3/4" /><Skeleton class="h-3 w-1/2" /></div></div></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </skeleton-analytics-dashboard>
