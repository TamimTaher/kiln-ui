//! Changelog blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::Button;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "changelog",
    title: "Changelog",
    summary: "What changed and when: versions that open, changes to an API, and a featured release over the smaller ones.",
    examples: &[
        ("changelog-accordion", "Accordion Changelog", "Lists and timelines", "Versions as rows with their date and kind. Opening a version lists what changed in it."),
        ("changelog-api-changes", "API Changes Changelog", "APIs and integrations", "Changes to an API, each marked as added, changed or deprecated, with the endpoint it touches."),
        ("changelog-announcement-banner", "Announcement Banner Changelog", "Spotlights and media", "The newest release as a large banner with a picture, over a short list of the ones before it."),
    ],
    source: include_str!("changelog.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "changelog-accordion" => changelog_accordion().into_any(),
        "changelog-api-changes" => changelog_api_changes().into_any(),
        "changelog-announcement-banner" => changelog_announcement_banner().into_any(),
        _ => ().into_any(),
    }
}

// <changelog-accordion>
fn changelog_accordion() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class=" max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Changelog"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"New versions most Thursdays."</p>
                </div>
                <Accordion class="mt-6" default_value=vec!["2.8".to_string()]>
                    <AccordionItem value="2.8">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="font-mono font-semibold">"v2.8"</span><span class="text-sm font-normal text-muted-foreground">"Jun 12, 2026"</span><span class="flex gap-1"><Badge variant=BadgeVariant::Secondary>"Feature"</Badge><Badge variant=BadgeVariant::Secondary>"Fix"</Badge></span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="list-disc pl-5 text-muted-foreground">
                                <li>"Shared dashboards are out of beta"</li>
                                <li>"Rollbacks now keep environment variables"</li>
                                <li>"Fixed a queue that stalled after 500 jobs"</li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="2.7">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="font-mono font-semibold">"v2.7"</span><span class="text-sm font-normal text-muted-foreground">"May 28, 2026"</span><span class="flex gap-1"><Badge variant=BadgeVariant::Secondary>"Feature"</Badge></span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="list-disc pl-5 text-muted-foreground">
                                <li>"Approve releases from the mobile app"</li>
                                <li>"A weekly digest by email"</li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="2.6">
                        <AccordionTrigger><span class="flex flex-1 flex-wrap items-center gap-x-3 gap-y-1 text-left"><span class="font-mono font-semibold">"v2.6"</span><span class="text-sm font-normal text-muted-foreground">"May 9, 2026"</span><span class="flex gap-1"><Badge variant=BadgeVariant::Secondary>"Fix"</Badge></span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="list-disc pl-5 text-muted-foreground">
                                <li>"Faster first load of long pipelines"</li>
                                <li>"Fixed a time zone slip in scheduled releases"</li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </changelog-accordion>

// <changelog-api-changes>
fn changelog_api_changes() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <div class=" max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"API changes"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Version 2026-06. Deprecated endpoints keep working for twelve months."</p>
                </div>
                <ul class="mt-8 divide-y divide-border rounded-xl border border-border bg-card">
                    <li class="grid gap-2 p-4 @2xl:grid-cols-[7rem_1fr]">
                        <div><Badge variant=BadgeVariant::Success>"Added"</Badge></div>
                        <div class="min-w-0">
                            <p class="truncate font-mono text-sm"><span class="text-muted-foreground">"POST "</span>"/v2/releases/{id}/rollback"</p>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"Roll a release back without redeploying the one before it."</p>
                        </div>
                    </li>
                    <li class="grid gap-2 p-4 @2xl:grid-cols-[7rem_1fr]">
                        <div><Badge variant=BadgeVariant::Success>"Added"</Badge></div>
                        <div class="min-w-0">
                            <p class="truncate font-mono text-sm"><span class="text-muted-foreground">"GET "</span>"/v2/audit"</p>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"The audit log, paged, with a filter by actor."</p>
                        </div>
                    </li>
                    <li class="grid gap-2 p-4 @2xl:grid-cols-[7rem_1fr]">
                        <div><Badge variant=BadgeVariant::Info>"Changed"</Badge></div>
                        <div class="min-w-0">
                            <p class="truncate font-mono text-sm"><span class="text-muted-foreground">"GET "</span>"/v2/releases"</p>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"`status` can now be `queued`. Treat unknown values as pending."</p>
                        </div>
                    </li>
                    <li class="grid gap-2 p-4 @2xl:grid-cols-[7rem_1fr]">
                        <div><Badge variant=BadgeVariant::Warning>"Deprecated"</Badge></div>
                        <div class="min-w-0">
                            <p class="truncate font-mono text-sm"><span class="text-muted-foreground">"POST "</span>"/v1/deploy"</p>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"Use `/v2/releases`. Removal on June 1, 2027."</p>
                        </div>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </changelog-api-changes>

// <changelog-announcement-banner>
fn changelog_announcement_banner() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-4xl">
                <article class="grid overflow-hidden rounded-2xl border border-border bg-card @3xl:grid-cols-2">
                    <div class="min-h-48" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Shared dashboards"></div>
                    <div class="p-8">
                        <p class="flex items-center gap-2 text-sm text-muted-foreground"><Badge>"New"</Badge>"v2.8 · June 12"</p>
                        <h2 class="mt-4 text-2xl font-semibold tracking-tight">"Shared dashboards"</h2>
                        <p class="mt-2 text-pretty text-muted-foreground">"Pin a release dashboard for the whole team, and everyone sees the same numbers at the same time."</p>
                        <Button class="mt-5">"Read the notes"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                </article>
                <ul class="mt-6 divide-y divide-border">
                    <li class="flex flex-wrap items-baseline gap-x-4 py-3">
                        <span class="w-12 font-mono text-sm font-medium">"v2.7"</span>
                        <span class="min-w-0 flex-1">"Approve releases from the mobile app"</span>
                        <time class="text-sm text-muted-foreground">"May 28, 2026"</time>
                    </li>
                    <li class="flex flex-wrap items-baseline gap-x-4 py-3">
                        <span class="w-12 font-mono text-sm font-medium">"v2.6"</span>
                        <span class="min-w-0 flex-1">"Faster first load of long pipelines"</span>
                        <time class="text-sm text-muted-foreground">"May 9, 2026"</time>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </changelog-announcement-banner>
