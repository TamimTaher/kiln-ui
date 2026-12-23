//! Blog blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, ARROW_UP_RIGHT, RSS};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "blog",
    title: "Blog",
    summary: "Posts and the people who write them: a grid of cards, a compact list, and an author's page.",
    examples: &[
        ("blog-cards-grid", "Cards Grid Blog", "Card grids", "Three posts as cards: a picture, a topic, a title, and who wrote it and when."),
        ("blog-list-compact", "Compact List Blog", "Post lists", "Posts as one-line rows: the date, the title, the topic and the reading time."),
        ("blog-author", "Author Profile Blog", "Authors and staff", "An author at the top, with a short bio and a follow button, over the posts they wrote."),
    ],
    source: include_str!("blog.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "blog-cards-grid" => blog_cards_grid().into_any(),
        "blog-list-compact" => blog_list_compact().into_any(),
        "blog-author" => blog_author().into_any(),
        _ => ().into_any(),
    }
}

// <blog-cards-grid>
fn blog_cards_grid() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="flex items-end justify-between gap-4">
                    <div class=" max-w-2xl">
                        <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"From the blog"</h2>
                        <p class="mt-3 text-pretty text-muted-foreground">"Notes on shipping software without the drama."</p>
                    </div>
                    <Button variant=Variant::Outline size=Size::Sm>"All posts"<Icon d=ARROW_RIGHT /></Button>
                </div>
                <div class="mt-10 grid gap-6 @2xl:grid-cols-2 @4xl:grid-cols-3">
                    <article class="flex flex-col">
                        <div class="rounded-xl border border-border aspect-[16/10]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="How we cut deploy time from nine minutes to forty seconds"></div>
                        <div class="mt-4 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Secondary>"Engineering"</Badge><span>"8 min read"</span></div>
                        <h3 class="mt-2 text-pretty text-lg font-semibold leading-snug">"How we cut deploy time from nine minutes to forty seconds"</h3>
                        <p class="mt-3 flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>"Amara Okafor · Jun 12"</p>
                    </article>
                    <article class="flex flex-col">
                        <div class="rounded-xl border border-border aspect-[16/10]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="Rollbacks are a feature, not an apology"></div>
                        <div class="mt-4 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Secondary>"Product"</Badge><span>"5 min read"</span></div>
                        <h3 class="mt-2 text-pretty text-lg font-semibold leading-snug">"Rollbacks are a feature, not an apology"</h3>
                        <p class="mt-3 flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"JK"</AvatarFallback></Avatar>"Jonas Keller · Jun 5"</p>
                    </article>
                    <article class="flex flex-col">
                        <div class="rounded-xl border border-border aspect-[16/10]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="What we learned from a year without a roadmap"></div>
                        <div class="mt-4 flex items-center gap-2 text-xs text-muted-foreground"><Badge variant=BadgeVariant::Secondary>"Company"</Badge><span>"6 min read"</span></div>
                        <h3 class="mt-2 text-pretty text-lg font-semibold leading-snug">"What we learned from a year without a roadmap"</h3>
                        <p class="mt-3 flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"RS"</AvatarFallback></Avatar>"Rina Sato · May 28"</p>
                    </article>
                </div>
            </div>
        </section>
    }
}
// </blog-cards-grid>

// <blog-list-compact>
fn blog_list_compact() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <div class=" max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Blog"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Latest posts"</h2>
                </div>
                <ul class="mt-8 divide-y divide-border border-y border-border">
                    <li class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
                        <time class="w-14 shrink-0 text-sm tabular-nums text-muted-foreground">"Jun 12"</time>
                        <span class="min-w-0 flex-1 font-medium">"How we cut deploy time from nine minutes to forty seconds"</span>
                        <span class="text-sm text-muted-foreground">"Engineering"</span>
                        <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">"8 min"</span>
                    </li>
                    <li class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
                        <time class="w-14 shrink-0 text-sm tabular-nums text-muted-foreground">"Jun 5"</time>
                        <span class="min-w-0 flex-1 font-medium">"Rollbacks are a feature, not an apology"</span>
                        <span class="text-sm text-muted-foreground">"Product"</span>
                        <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">"5 min"</span>
                    </li>
                    <li class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
                        <time class="w-14 shrink-0 text-sm tabular-nums text-muted-foreground">"May 28"</time>
                        <span class="min-w-0 flex-1 font-medium">"What we learned from a year without a roadmap"</span>
                        <span class="text-sm text-muted-foreground">"Company"</span>
                        <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">"6 min"</span>
                    </li>
                    <li class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
                        <time class="w-14 shrink-0 text-sm tabular-nums text-muted-foreground">"May 19"</time>
                        <span class="min-w-0 flex-1 font-medium">"The checklist that replaced our release meeting"</span>
                        <span class="text-sm text-muted-foreground">"Engineering"</span>
                        <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">"4 min"</span>
                    </li>
                    <li class="flex flex-wrap items-baseline gap-x-4 gap-y-1 py-4">
                        <time class="w-14 shrink-0 text-sm tabular-nums text-muted-foreground">"May 7"</time>
                        <span class="min-w-0 flex-1 font-medium">"Eleven settings we removed, and what happened"</span>
                        <span class="text-sm text-muted-foreground">"Design"</span>
                        <span class="w-12 text-right text-sm tabular-nums text-muted-foreground">"7 min"</span>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </blog-list-compact>

// <blog-author>
fn blog_author() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-3xl">
                <header class="flex flex-wrap items-center gap-5">
                    <Avatar class="size-20"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                    <div class="min-w-0 flex-1">
                        <h2 class="text-2xl font-semibold tracking-tight">"Rina Sato"</h2>
                        <p class="text-sm text-muted-foreground">"Head of Design · 14 posts"</p>
                        <p class="mt-2 max-w-lg text-pretty text-sm text-muted-foreground">"Writes about removing things: settings, steps and meetings. Previously designed checkout flows nobody noticed."</p>
                    </div>
                    <Button variant=Variant::Outline><Icon d=RSS />"Follow"</Button>
                </header>
                <ul class="mt-8 grid gap-3">
                    <li class="flex items-center gap-4 rounded-xl border border-border bg-card p-4">
                        <div class="hidden size-16 shrink-0 rounded-lg @md:block" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))"></div>
                        <div class="min-w-0 flex-1">
                            <h3 class="truncate font-medium">"What we learned from a year without a roadmap"</h3>
                            <p class="text-sm text-muted-foreground">"May 28 · 6 min read"</p>
                        </div>
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                    <li class="flex items-center gap-4 rounded-xl border border-border bg-card p-4">
                        <div class="hidden size-16 shrink-0 rounded-lg @md:block" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 45%, transparent), color-mix(in oklab, var(--chart-2) 35%, transparent))"></div>
                        <div class="min-w-0 flex-1">
                            <h3 class="truncate font-medium">"Eleven settings we removed, and what happened"</h3>
                            <p class="text-sm text-muted-foreground">"May 7 · 7 min read"</p>
                        </div>
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                    <li class="flex items-center gap-4 rounded-xl border border-border bg-card p-4">
                        <div class="hidden size-16 shrink-0 rounded-lg @md:block" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"></div>
                        <div class="min-w-0 flex-1">
                            <h3 class="truncate font-medium">"A form with one field"</h3>
                            <p class="text-sm text-muted-foreground">"Apr 22 · 3 min read"</p>
                        </div>
                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </blog-author>
