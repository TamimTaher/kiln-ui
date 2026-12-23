//! About blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::avatar::{Avatar, AvatarFallback};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "about",
    title: "About",
    summary: "Who the company is: its story in chapters, one statement set large, and the company in numbers.",
    examples: &[
        ("about-alternating", "Alternating Chapters About", "Company story", "The company's story in dated chapters, each with a picture that switches sides."),
        ("about-bold-statement", "Bold Statement About", "Statements", "One sentence about what the company believes, set very large, with who signs it."),
        ("about-by-the-numbers", "By The Numbers Bento About", "Numbers", "The company as a bento of figures: tiles of different sizes, one figure and a line of context on each."),
    ],
    source: include_str!("about.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "about-alternating" => about_alternating().into_any(),
        "about-bold-statement" => about_bold_statement().into_any(),
        "about-by-the-numbers" => about_by_the_numbers().into_any(),
        _ => ().into_any(),
    }
}

// <about-alternating>
fn about_alternating() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Our story"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Six years, three chapters"</h2>
                </div>
                <div class="mt-14 grid gap-14">
                    <div class="grid items-center gap-8 @3xl:grid-cols-2">
                        <div class="">
                            <p class="font-mono text-sm text-muted-foreground">"2020"</p>
                            <h3 class="mt-2 text-2xl font-semibold tracking-tight">"A script on a laptop"</h3>
                            <p class="mt-3 text-pretty text-muted-foreground">"Two engineers got tired of Friday outages and wrote a rollback script. Friends asked for a copy."</p>
                        </div>
                        <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))" role="img" aria-label="A script on a laptop"></div>
                    </div>
                    <div class="grid items-center gap-8 @3xl:grid-cols-2">
                        <div class="@3xl:order-2">
                            <p class="font-mono text-sm text-muted-foreground">"2022"</p>
                            <h3 class="mt-2 text-2xl font-semibold tracking-tight">"The script becomes a company"</h3>
                            <p class="mt-3 text-pretty text-muted-foreground">"Forty teams were paying for something with no name. We gave it one, and an office with a door."</p>
                        </div>
                        <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))" role="img" aria-label="The script becomes a company"></div>
                    </div>
                    <div class="grid items-center gap-8 @3xl:grid-cols-2">
                        <div class="">
                            <p class="font-mono text-sm text-muted-foreground">"2026"</p>
                            <h3 class="mt-2 text-2xl font-semibold tracking-tight">"Two thousand teams"</h3>
                            <p class="mt-3 text-pretty text-muted-foreground">"The script is long gone. The idea is the same: a release should be something you can take back."</p>
                        </div>
                        <div class="rounded-xl border border-border aspect-[4/3]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))" role="img" aria-label="Two thousand teams"></div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </about-alternating>

// <about-bold-statement>
fn about_bold_statement() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-24">
            <div class="mx-auto w-full max-w-4xl">
                <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"What we believe"</p>
                <p class="mt-6 text-balance text-4xl font-semibold leading-tight tracking-tight @3xl:text-6xl">"A release should be something you can take back. "<span class="text-muted-foreground">"Everything we build follows from that."</span></p>
                <div class="mt-10 flex items-center gap-3">
                    <Avatar class="size-10"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                    <p class="text-sm"><span class="block font-medium">"Amara Okafor"</span><span class="block text-muted-foreground">"Co-founder and CEO"</span></p>
                </div>
            </div>
        </section>
    }
}
// </about-bold-statement>

// <about-by-the-numbers>
fn about_by_the_numbers() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"About"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Acme, by the numbers"</h2>
                </div>
                <dl class="mt-10 grid gap-4 @3xl:grid-cols-4">
                    <div class="flex flex-col justify-between rounded-2xl p-6 text-primary-foreground @3xl:col-span-2 @3xl:row-span-2" style="background:var(--primary)">
                        <dt class="text-sm opacity-80">"Releases shipped through Acme"</dt>
                        <dd class="mt-10 text-6xl font-semibold tabular-nums tracking-tight">"4.1M"</dd>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 ">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"2,300"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Teams"</dt>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 ">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"42"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"People"</dt>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 ">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"11"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Countries we work from"</dt>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 ">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"0"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Outages caused by a release this year"</dt>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 @3xl:col-span-2">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"99.98%"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Uptime over twelve months"</dt>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6 @3xl:col-span-2">
                        <dd class="text-3xl font-semibold tabular-nums tracking-tight">"6 years"</dd>
                        <dt class="mt-1 text-sm text-muted-foreground">"Since the first rollback script"</dt>
                    </div>
                </dl>
            </div>
        </section>
    }
}
// </about-by-the-numbers>
