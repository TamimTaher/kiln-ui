//! Hero blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, CHECK, STAR};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::counting_number::CountingNumber;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "hero",
    title: "Hero",
    summary: "The section that opens a page: a headline, a pitch and what to do next, with figures, faces or the product beside it.",
    examples: &[
        ("hero-animated-counter", "Animated Counter Hero", "Stats and live data", "A centered hero with an announcement pill and two actions, over a band of four figures that count up."),
        ("hero-avatar-group", "Avatar Stack Side Rail Hero", "Logos and social proof", "A headline and two actions beside a rail of proof: a stack of member avatars, a rating and three short facts."),
        ("hero-product-screenshot", "Centered Browser Frame Hero", "Product windows", "A centered headline and actions over the product, shown in a browser frame."),
    ],
    source: include_str!("hero.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "hero-animated-counter" => hero_animated_counter().into_any(),
        "hero-avatar-group" => hero_avatar_group().into_any(),
        "hero-product-screenshot" => hero_product_screenshot().into_any(),
        _ => ().into_any(),
    }
}

// <hero-animated-counter>
fn hero_animated_counter() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-3xl flex-col items-center text-center">
                <p class="flex items-center gap-2 rounded-full border border-border px-3 py-1 text-sm text-muted-foreground">
                    <span class="size-1.5 rounded-full bg-emerald-500"></span>
                    <span><span class="font-medium text-foreground">"Milestone"</span>" · 48,000 freelancers"</span>
                </p>
                <h1 class="mt-6 text-balance text-4xl font-semibold tracking-tight @2xl:text-6xl">"Invoices that get paid in days, not weeks"</h1>
                <p class="mt-4 max-w-xl text-pretty text-lg text-muted-foreground">"Ledgerline sends the invoice, nudges the late ones and matches each payment, so you stay out of your spreadsheet."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3">
                    <Button size=Size::Lg>"Start free"<Icon d=ARROW_RIGHT /></Button>
                    <Button variant=Variant::Outline size=Size::Lg>"See how it works"</Button>
                </div>
            </div>
            <dl class="mx-auto mt-14 grid max-w-4xl grid-cols-2 border-y border-border @3xl:grid-cols-4 @3xl:divide-x @3xl:divide-border">
                <div class="px-6 py-6 text-center">
                    <dd class="text-3xl font-semibold tabular-nums tracking-tight">"$"<CountingNumber grouping=true value=4.2 decimals=1 />"B"</dd>
                    <dt class="mt-1 text-sm text-muted-foreground">"Paid out last year"</dt>
                </div>
                <div class="px-6 py-6 text-center">
                    <dd class="text-3xl font-semibold tabular-nums tracking-tight"><CountingNumber grouping=true value=48000.0 /></dd>
                    <dt class="mt-1 text-sm text-muted-foreground">"Freelancers"</dt>
                </div>
                <div class="px-6 py-6 text-center">
                    <dd class="text-3xl font-semibold tabular-nums tracking-tight"><CountingNumber grouping=true value=6.0 /></dd>
                    <dt class="mt-1 text-sm text-muted-foreground">"Days to payment, median"</dt>
                </div>
                <div class="px-6 py-6 text-center">
                    <dd class="text-3xl font-semibold tabular-nums tracking-tight"><CountingNumber grouping=true value=99.98 decimals=2 />"%"</dd>
                    <dt class="mt-1 text-sm text-muted-foreground">"Uptime"</dt>
                </div>
            </dl>
        </section>
    }
}
// </hero-animated-counter>

// <hero-avatar-group>
fn hero_avatar_group() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto grid max-w-5xl items-center gap-10 @3xl:grid-cols-[1.4fr_1fr]">
                <div>
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Community"</p>
                    <h1 class="mt-4 text-balance text-4xl font-semibold tracking-tight @2xl:text-5xl">"Where product people compare notes"</h1>
                    <p class="mt-4 max-w-lg text-pretty text-lg text-muted-foreground">"Weekly teardowns, an honest salary board and a room full of people who shipped the thing you are stuck on."</p>
                    <div class="mt-8 flex flex-wrap gap-3">
                        <Button size=Size::Lg>"Join the community"</Button>
                        <Button variant=Variant::Ghost size=Size::Lg>"Read a teardown"<Icon d=ARROW_RIGHT /></Button>
                    </div>
                </div>
                <aside class="rounded-xl border border-border bg-card p-6">
                    <div class="flex -space-x-2"><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"AM"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"JK"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"RS"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"LT"</AvatarFallback></Avatar><Avatar class="size-10 ring-2 ring-background"><AvatarFallback>"DN"</AvatarFallback></Avatar></div>
                    <p class="mt-4 text-sm"><span class="font-semibold">"12,400 members"</span><span class="text-muted-foreground">" from 60 countries"</span></p>
                    <div class="mt-2 flex items-center gap-2 text-sm text-muted-foreground"><span class="flex gap-0.5 text-amber-500 [&_svg]:size-4 [&_svg]:fill-current" role="img" aria-label="5 out of 5 stars"><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /><Icon d=STAR /></span>"4.9 from 830 reviews"</div>
                    <div class="mt-5 border-t border-border pt-5">
                        <ul class="grid gap-2 text-sm">
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A teardown every Thursday"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Salary board with 3,100 entries"</span></li>
                            <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"No recruiters, no ads"</span></li>
                        </ul>
                    </div>
                </aside>
            </div>
        </section>
    }
}
// </hero-avatar-group>

// <hero-product-screenshot>
fn hero_product_screenshot() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto flex max-w-3xl flex-col items-center text-center">
                <Badge variant=BadgeVariant::Secondary>"New: shared dashboards"</Badge>
                <h1 class="mt-5 text-balance text-4xl font-semibold tracking-tight @2xl:text-6xl">"See what your product did this week"</h1>
                <p class="mt-4 max-w-xl text-pretty text-lg text-muted-foreground">"One page for sign-ups, revenue and churn, updated every hour and readable by the whole team."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3">
                    <Button size=Size::Lg>"Start for free"</Button>
                    <Button variant=Variant::Outline size=Size::Lg>"Book a demo"</Button>
                </div>
            </div>
            <div class="mx-auto mt-12 max-w-4xl">
                <div class="overflow-hidden rounded-xl border border-border bg-card shadow-lg ">
                    <div class="flex items-center gap-2 border-b border-border px-4 py-2.5">
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="ml-3 flex-1 truncate rounded-md bg-muted px-3 py-1 text-center font-mono text-xs text-muted-foreground">"app.acme.dev"</span>
                    </div>
                    <div class="grid gap-4 p-5 @2xl:grid-cols-3">
                        <div class="rounded-lg border border-border p-4"><p class="text-xs text-muted-foreground">"Sign-ups"</p><p class="mt-1 text-2xl font-semibold tabular-nums">"1,284"</p><p class="mt-1 text-xs text-emerald-600">"+12% this week"</p></div>
                        <div class="rounded-lg border border-border p-4"><p class="text-xs text-muted-foreground">"Revenue"</p><p class="mt-1 text-2xl font-semibold tabular-nums">"$48.2k"</p><p class="mt-1 text-xs text-emerald-600">"+4% this week"</p></div>
                        <div class="rounded-lg border border-border p-4"><p class="text-xs text-muted-foreground">"Churn"</p><p class="mt-1 text-2xl font-semibold tabular-nums">"1.8%"</p><p class="mt-1 text-xs text-muted-foreground">"No change"</p></div>
                        <div class="flex h-40 items-end gap-2 rounded-lg border border-border p-4 @2xl:col-span-3" role="img" aria-label="Sign-ups per day, rising through the week">
                            <span class="flex-1 rounded-t bg-primary/70" style="height:34%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:48%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:41%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:60%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:55%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:72%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:66%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:81%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:77%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:92%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:86%"></span><span class="flex-1 rounded-t bg-primary/70" style="height:100%"></span>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </hero-product-screenshot>
