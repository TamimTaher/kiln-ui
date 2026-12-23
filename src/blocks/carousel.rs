//! Carousel blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BADGE_CHECK, ROCKET, SHIELD_CHECK, SPARKLES, STAR};
use crate::ui::carousel::{Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "carousel",
    title: "Carousel",
    summary: "Cards you page through sideways: figures, posts and awards.",
    examples: &[
        ("carousel-analytics-cards", "Analytics Cards Carousel", "Numbers and reports", "A row of figures to page through, each with its change and a small bar chart."),
        ("carousel-blog-posts", "Blog Posts Carousel", "Reading and listening", "Posts to page through: a picture, a topic, a title and a reading time on each card."),
        ("carousel-awards", "Awards Carousel", "Proof and press", "Awards to page through, one card each: what was won, who gave it, and the year."),
    ],
    source: include_str!("carousel.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "carousel-analytics-cards" => carousel_analytics_cards().into_any(),
        "carousel-blog-posts" => carousel_blog_posts().into_any(),
        "carousel-awards" => carousel_awards().into_any(),
        _ => ().into_any(),
    }
}

// <carousel-analytics-cards>
fn carousel_analytics_cards() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Analytics"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"This week in numbers"</h2>
                </div>
                <div class="mt-10">
                    <div class="px-12">
                        <Carousel label="This week's figures" class="w-full">
                            <CarouselContent>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="rounded-xl border border-border bg-card p-5">
                                        <p class="text-sm text-muted-foreground">"Releases"</p>
                                        <p class="mt-1 text-3xl font-semibold tabular-nums tracking-tight">"128"</p>
                                        <p class="mt-1 text-xs text-emerald-600">"+14% on last week"</p>
                                        <div class="mt-4 flex h-12 items-end gap-1" aria-hidden="true"><span class="flex-1 rounded-t bg-primary/60" style="height:40%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:55%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:48%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:70%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:62%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:85%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:100%"></span></div>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="rounded-xl border border-border bg-card p-5">
                                        <p class="text-sm text-muted-foreground">"Median deploy time"</p>
                                        <p class="mt-1 text-3xl font-semibold tabular-nums tracking-tight">"41 s"</p>
                                        <p class="mt-1 text-xs text-emerald-600">"-6 s on last week"</p>
                                        <div class="mt-4 flex h-12 items-end gap-1" aria-hidden="true"><span class="flex-1 rounded-t bg-primary/60" style="height:100%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:90%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:84%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:80%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:71%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:66%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:60%"></span></div>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="rounded-xl border border-border bg-card p-5">
                                        <p class="text-sm text-muted-foreground">"Rollbacks"</p>
                                        <p class="mt-1 text-3xl font-semibold tabular-nums tracking-tight">"3"</p>
                                        <p class="mt-1 text-xs text-destructive">"+2 on last week"</p>
                                        <div class="mt-4 flex h-12 items-end gap-1" aria-hidden="true"><span class="flex-1 rounded-t bg-primary/60" style="height:10%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:10%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:40%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:10%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:70%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:10%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:100%"></span></div>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="rounded-xl border border-border bg-card p-5">
                                        <p class="text-sm text-muted-foreground">"Failed checks"</p>
                                        <p class="mt-1 text-3xl font-semibold tabular-nums tracking-tight">"17"</p>
                                        <p class="mt-1 text-xs text-emerald-600">"-9 on last week"</p>
                                        <div class="mt-4 flex h-12 items-end gap-1" aria-hidden="true"><span class="flex-1 rounded-t bg-primary/60" style="height:90%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:100%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:70%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:62%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:55%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:40%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:38%"></span></div>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="rounded-xl border border-border bg-card p-5">
                                        <p class="text-sm text-muted-foreground">"Active teams"</p>
                                        <p class="mt-1 text-3xl font-semibold tabular-nums tracking-tight">"2,304"</p>
                                        <p class="mt-1 text-xs text-emerald-600">"+41 on last week"</p>
                                        <div class="mt-4 flex h-12 items-end gap-1" aria-hidden="true"><span class="flex-1 rounded-t bg-primary/60" style="height:60%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:64%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:70%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:76%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:83%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:90%"></span><span class="flex-1 rounded-t bg-primary/60" style="height:100%"></span></div>
                                    </div>
                                </CarouselItem>
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </carousel-analytics-cards>

// <carousel-blog-posts>
fn carousel_blog_posts() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Blog"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Keep reading"</h2>
                </div>
                <div class="mt-10">
                    <div class="px-12">
                        <Carousel label="Blog posts" class="w-full">
                            <CarouselContent>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <article>
                                        <div class="aspect-[16/10] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="How we cut deploy time to forty seconds"></div>
                                        <p class="mt-3 text-xs text-muted-foreground">"Engineering · 8 min"</p>
                                        <h3 class="mt-1 text-pretty font-semibold leading-snug">"How we cut deploy time to forty seconds"</h3>
                                    </article>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <article>
                                        <div class="aspect-[16/10] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Rollbacks are a feature, not an apology"></div>
                                        <p class="mt-3 text-xs text-muted-foreground">"Product · 5 min"</p>
                                        <h3 class="mt-1 text-pretty font-semibold leading-snug">"Rollbacks are a feature, not an apology"</h3>
                                    </article>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <article>
                                        <div class="aspect-[16/10] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="A year without a roadmap"></div>
                                        <p class="mt-3 text-xs text-muted-foreground">"Company · 6 min"</p>
                                        <h3 class="mt-1 text-pretty font-semibold leading-snug">"A year without a roadmap"</h3>
                                    </article>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <article>
                                        <div class="aspect-[16/10] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))" role="img" aria-label="Eleven settings we removed"></div>
                                        <p class="mt-3 text-xs text-muted-foreground">"Design · 7 min"</p>
                                        <h3 class="mt-1 text-pretty font-semibold leading-snug">"Eleven settings we removed"</h3>
                                    </article>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <article>
                                        <div class="aspect-[16/10] rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))" role="img" aria-label="The checklist that replaced a meeting"></div>
                                        <p class="mt-3 text-xs text-muted-foreground">"Engineering · 4 min"</p>
                                        <h3 class="mt-1 text-pretty font-semibold leading-snug">"The checklist that replaced a meeting"</h3>
                                    </article>
                                </CarouselItem>
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </carousel-blog-posts>

// <carousel-awards>
fn carousel_awards() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Awards"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Recognition"</h2>
                </div>
                <div class="mt-10">
                    <div class="px-12">
                        <Carousel label="Awards" class="w-full">
                            <CarouselContent>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="flex h-full flex-col items-center rounded-xl border border-border bg-card p-6 text-center">
                                        <span class="flex shrink-0 text-primary [&_svg]:size-8"><Icon d=SPARKLES /></span>
                                        <h3 class="mt-4 font-semibold">"Best Developer Tool"</h3>
                                        <p class="text-sm text-muted-foreground">"Dev Choice Awards"</p>
                                        <p class="mt-3 font-mono text-xs text-muted-foreground">"2026"</p>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="flex h-full flex-col items-center rounded-xl border border-border bg-card p-6 text-center">
                                        <span class="flex shrink-0 text-primary [&_svg]:size-8"><Icon d=BADGE_CHECK /></span>
                                        <h3 class="mt-4 font-semibold">"Top 50 to Watch"</h3>
                                        <p class="text-sm text-muted-foreground">"Cloud Review"</p>
                                        <p class="mt-3 font-mono text-xs text-muted-foreground">"2026"</p>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="flex h-full flex-col items-center rounded-xl border border-border bg-card p-6 text-center">
                                        <span class="flex shrink-0 text-primary [&_svg]:size-8"><Icon d=ROCKET /></span>
                                        <h3 class="mt-4 font-semibold">"Product of the Year"</h3>
                                        <p class="text-sm text-muted-foreground">"Release Engineering Summit"</p>
                                        <p class="mt-3 font-mono text-xs text-muted-foreground">"2025"</p>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="flex h-full flex-col items-center rounded-xl border border-border bg-card p-6 text-center">
                                        <span class="flex shrink-0 text-primary [&_svg]:size-8"><Icon d=SHIELD_CHECK /></span>
                                        <h3 class="mt-4 font-semibold">"Security Leader"</h3>
                                        <p class="text-sm text-muted-foreground">"Trust Index"</p>
                                        <p class="mt-3 font-mono text-xs text-muted-foreground">"2025"</p>
                                    </div>
                                </CarouselItem>
                                <CarouselItem class="basis-full @lg:basis-1/2 @3xl:basis-1/3">
                                    <div class="flex h-full flex-col items-center rounded-xl border border-border bg-card p-6 text-center">
                                        <span class="flex shrink-0 text-primary [&_svg]:size-8"><Icon d=STAR /></span>
                                        <h3 class="mt-4 font-semibold">"Best Onboarding"</h3>
                                        <p class="text-sm text-muted-foreground">"SaaS Design Annual"</p>
                                        <p class="mt-3 font-mono text-xs text-muted-foreground">"2025"</p>
                                    </div>
                                </CarouselItem>
                            </CarouselContent>
                            <CarouselPrevious />
                            <CarouselNext />
                        </Carousel>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </carousel-awards>
