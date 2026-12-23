//! Awards blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BADGE_CHECK, FLAME, ROCKET, SHIELD_CHECK, SPARKLES, STAR};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "awards",
    title: "Awards",
    summary: "Recognition, shown without bragging: by year in an accordion, as a bento of cards, and as one slim bar.",
    examples: &[
        ("awards-accordion", "Accordion Awards", "Lists and tables", "Awards grouped by year. Each year opens to list what was won and who gave it."),
        ("awards-bento", "Bento Awards", "Cards and grids", "Awards as a bento: the biggest one on a large tile, the others around it."),
        ("awards-banner", "Announcement Bar Awards", "Strips and banners", "A slim bar that announces one award, with a link to the story."),
    ],
    source: include_str!("awards.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "awards-accordion" => awards_accordion().into_any(),
        "awards-bento" => awards_bento().into_any(),
        "awards-banner" => awards_banner().into_any(),
        _ => ().into_any(),
    }
}

// <awards-accordion>
fn awards_accordion() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class=" max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Awards"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Recognition"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Six awards in three years."</p>
                </div>
                <Accordion class="mt-6" default_value=vec!["2026".to_string()]>
                    <AccordionItem value="2026">
                        <AccordionTrigger><span class="flex flex-1 items-center justify-between pr-3"><span class="font-semibold">"2026"</span><span class="text-sm font-normal text-muted-foreground">"2 awards"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="grid gap-3">
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Best Developer Tool"</span><span class="block text-sm text-muted-foreground">"Dev Choice Awards"</span></span></li>
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Top 50 to Watch"</span><span class="block text-sm text-muted-foreground">"Cloud Review"</span></span></li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="2025">
                        <AccordionTrigger><span class="flex flex-1 items-center justify-between pr-3"><span class="font-semibold">"2025"</span><span class="text-sm font-normal text-muted-foreground">"3 awards"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="grid gap-3">
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Product of the Year"</span><span class="block text-sm text-muted-foreground">"Release Engineering Summit"</span></span></li>
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Best Onboarding"</span><span class="block text-sm text-muted-foreground">"SaaS Design Annual"</span></span></li>
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Security Leader"</span><span class="block text-sm text-muted-foreground">"Trust Index"</span></span></li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                    <AccordionItem value="2024">
                        <AccordionTrigger><span class="flex flex-1 items-center justify-between pr-3"><span class="font-semibold">"2024"</span><span class="text-sm font-normal text-muted-foreground">"1 award"</span></span></AccordionTrigger>
                        <AccordionContent>
                            <ul class="grid gap-3">
                                <li class="flex items-center gap-3"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=BADGE_CHECK /></span><span><span class="block font-medium">"Rising Star"</span><span class="block text-sm text-muted-foreground">"Founders Weekly"</span></span></li>
                            </ul>
                        </AccordionContent>
                    </AccordionItem>
                </Accordion>
            </div>
        </section>
    }
}
// </awards-accordion>

// <awards-bento>
fn awards_bento() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Awards"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Trusted, and occasionally applauded"</h2>
                </div>
                <div class="mt-10 grid gap-4 @3xl:grid-cols-3">
                    <div class="flex flex-col justify-between rounded-2xl border border-border p-6 @3xl:col-span-2 @3xl:row-span-2" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 30%, transparent), color-mix(in oklab, var(--chart-4) 20%, transparent))">
                        <span class="flex shrink-0  [&_svg]:size-8"><Icon d=SPARKLES /></span>
                        <div class="mt-16">
                            <p class="text-sm text-muted-foreground">"Dev Choice Awards 2026"</p>
                            <h3 class="mt-1 text-3xl font-semibold tracking-tight">"Best Developer Tool"</h3>
                            <p class="mt-2 max-w-md text-pretty text-sm text-muted-foreground">"Voted for by 18,000 engineers, ahead of forty other release tools."</p>
                        </div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=SHIELD_CHECK /></span>
                        <h3 class="mt-4 font-semibold">"Security Leader"</h3>
                        <p class="text-sm text-muted-foreground">"Trust Index, 2025"</p>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=ROCKET /></span>
                        <h3 class="mt-4 font-semibold">"Product of the Year"</h3>
                        <p class="text-sm text-muted-foreground">"Release Engineering Summit, 2025"</p>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=STAR /></span>
                        <h3 class="mt-4 font-semibold">"Best Onboarding"</h3>
                        <p class="text-sm text-muted-foreground">"SaaS Design Annual, 2025"</p>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=FLAME /></span>
                        <h3 class="mt-4 font-semibold">"Rising Star"</h3>
                        <p class="text-sm text-muted-foreground">"Founders Weekly, 2024"</p>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=BADGE_CHECK /></span>
                        <h3 class="mt-4 font-semibold">"Top 50 to Watch"</h3>
                        <p class="text-sm text-muted-foreground">"Cloud Review, 2026"</p>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </awards-bento>

// <awards-banner>
fn awards_banner() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-y border-border bg-muted/50 px-6 py-3">
            <div class="mx-auto flex max-w-5xl flex-wrap items-center justify-center gap-x-4 gap-y-2 text-sm">
                <span class="flex items-center gap-2 font-medium"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=BADGE_CHECK /></span>"Best Developer Tool 2026"</span>
                <span class="text-muted-foreground">"Voted for by 18,000 engineers at the Dev Choice Awards."</span>
                <button type="button" class="cursor-pointer font-medium underline underline-offset-4">"Read the story"</button>
            </div>
        </section>
    }
}
// </awards-banner>
