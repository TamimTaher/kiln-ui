//! Reframe Labs — Creative Agency: a template, one long page. The page is `reframe()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, BRIEFCASE, CHECK, CIRCLE_CHECK, CIRCLE_HELP, CLOCK, CODE, DOLLAR_SIGN, GLOBE, KEY, LAYOUT_GRID, MAIL, MENU, MESSAGE_CIRCLE, PALETTE, PAUSE, PENCIL, QUOTE, REFRESH, ROCKET, RSS, SEARCH, SETTINGS, SPARKLES, TRENDING_UP, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "reframe",
    title: "Reframe Labs",
    summary: "A studio site for a design and engineering agency: recent projects sliding past, a wall of clients, their words, nine services, selected work, two ways to pay, questions and a free estimate.",
    examples: &[("reframe", "Reframe Labs — Creative Agency", "Creative Agency", "An agency site: a hero over a moving row of projects, a grid of client logos, one client quote at a time, nine services, four selected projects, a banner to see more, a monthly plan and a fixed-price one, questions and an estimate form.")],
    source: include_str!("reframe.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "reframe" => reframe().into_any(),
        _ => ().into_any(),
    }
}

// <reframe>
/// Reframe Labs — Creative Agency.
pub fn reframe() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.55 0.22 262);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.55 0.22 262)">
            {header()}
            {hero()}
            {clients()}
            {quotes()}
            {services()}
            {work()}
            {more_work()}
            {pricing()}
            {faq()}
            {estimate()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="bg-background px-4 pt-4">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-8 rounded-2xl border border-border bg-card/70 px-4 shadow-sm">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=LAYOUT_GRID /></span>"Reframe"</span>
                <div class="hidden flex-1 items-center justify-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Work"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button size=Size::Sm>"Book a call"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto mt-2 grid max-w-5xl gap-1 rounded-2xl border border-border bg-card p-2 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Services"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Work"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button>
                <div class="mt-2 flex gap-2"><Button size=Size::Sm>"Book a call"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden pb-10 pt-16">
            <div class="mx-auto flex max-w-3xl flex-col items-center px-6 text-center">
                <span class="flex items-center gap-2 rounded-full border border-border bg-card px-3 py-1.5 text-sm"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"A new checkout lifted Halcyon's sales by 23%"</span>
                <h1 class="mt-6 text-balance text-5xl font-semibold tracking-tight @3xl:text-7xl">"Products people remember, from the first sketch"</h1>
                <p class="mt-5 max-w-xl text-pretty text-lg text-muted-foreground">"Reframe is a design and engineering studio for startups: we shape the idea, build it and help it grow."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3"><Button size=Size::Lg>"Book a call"</Button><Button variant=Variant::Outline size=Size::Lg>"See our work"</Button></div>
            </div>
            <Marquee label="Recent projects" class="mt-14">
                <MarqueeContent>
                    <MarqueeItem>
                        <figure class="w-72">
                            <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))">
                                <div class="overflow-hidden rounded-lg border border-border bg-background">
                                    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                    <div class="grid gap-2 p-3">
                                        <p class="text-sm font-semibold tracking-tight">"Checkout in one screen"</p>
                                        <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                        <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                        <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                    </div>
                                </div>
                            </div>
                            <figcaption class="mt-3 flex items-center gap-2 text-left text-sm"><Avatar class="size-7"><AvatarFallback>"HA"</AvatarFallback></Avatar><span><span class="block font-medium">"Halcyon"</span><span class="block text-xs text-muted-foreground">"halcyon.shop"</span></span></figcaption>
                        </figure>
                    </MarqueeItem>
                    <MarqueeItem>
                        <figure class="w-72">
                            <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))">
                                <div class="overflow-hidden rounded-lg border border-border bg-background">
                                    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                    <div class="grid gap-2 p-3">
                                        <p class="text-sm font-semibold tracking-tight">"Notes that write themselves"</p>
                                        <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                        <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                        <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                    </div>
                                </div>
                            </div>
                            <figcaption class="mt-3 flex items-center gap-2 text-left text-sm"><Avatar class="size-7"><AvatarFallback>"QH"</AvatarFallback></Avatar><span><span class="block font-medium">"Quanta Health"</span><span class="block text-xs text-muted-foreground">"quanta.health"</span></span></figcaption>
                        </figure>
                    </MarqueeItem>
                    <MarqueeItem>
                        <figure class="w-72">
                            <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 70%, transparent), color-mix(in oklab, var(--chart-4) 60%, transparent))">
                                <div class="overflow-hidden rounded-lg border border-border bg-background">
                                    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                    <div class="grid gap-2 p-3">
                                        <p class="text-sm font-semibold tracking-tight">"An underwriting copilot"</p>
                                        <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                        <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                        <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                    </div>
                                </div>
                            </div>
                            <figcaption class="mt-3 flex items-center gap-2 text-left text-sm"><Avatar class="size-7"><AvatarFallback>"ME"</AvatarFallback></Avatar><span><span class="block font-medium">"Meridian"</span><span class="block text-xs text-muted-foreground">"meridian.co"</span></span></figcaption>
                        </figure>
                    </MarqueeItem>
                    <MarqueeItem>
                        <figure class="w-72">
                            <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-1) 60%, transparent))">
                                <div class="overflow-hidden rounded-lg border border-border bg-background">
                                    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                    <div class="grid gap-2 p-3">
                                        <p class="text-sm font-semibold tracking-tight">"One system, six products"</p>
                                        <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                        <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                        <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                    </div>
                                </div>
                            </div>
                            <figcaption class="mt-3 flex items-center gap-2 text-left text-sm"><Avatar class="size-7"><AvatarFallback>"NL"</AvatarFallback></Avatar><span><span class="block font-medium">"Northline"</span><span class="block text-xs text-muted-foreground">"northline.io"</span></span></figcaption>
                        </figure>
                    </MarqueeItem>
                    <MarqueeItem>
                        <figure class="w-72">
                            <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 70%, transparent), color-mix(in oklab, var(--chart-2) 60%, transparent))">
                                <div class="overflow-hidden rounded-lg border border-border bg-background">
                                    <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                    <div class="grid gap-2 p-3">
                                        <p class="text-sm font-semibold tracking-tight">"Month-end, automated"</p>
                                        <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                        <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                        <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                    </div>
                                </div>
                            </div>
                            <figcaption class="mt-3 flex items-center gap-2 text-left text-sm"><Avatar class="size-7"><AvatarFallback>"KE"</AvatarFallback></Avatar><span><span class="block font-medium">"Kestrel"</span><span class="block text-xs text-muted-foreground">"kestrel.finance"</span></span></figcaption>
                        </figure>
                    </MarqueeItem>
                </MarqueeContent>
            </Marquee>
        </section>
    }
    .into_any()
}

fn clients() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <p class="text-center text-sm text-muted-foreground">"Trusted by more than thirty young companies for design and engineering"</p>
                <div class="mt-8 grid grid-cols-2 border-l border-t border-border @2xl:grid-cols-3 @4xl:grid-cols-6">
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Solstice"</span></div>
                    <div class="flex h-20 items-center justify-center border-b border-r border-border px-4"><Button variant=Variant::Outline size=Size::Sm>"Your logo"<Icon d=ARROW_RIGHT /></Button></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn quotes() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("Halcyon", "They rebuilt our checkout in five weeks and kept every promise on the way. Sales went up the week it shipped.", "Ana Ruiz", "Founder, Halcyon", "AR"),
        ("Quanta Health", "Their designers ask the questions our own team had stopped asking. The app is calmer, and the nurses noticed.", "Tom Becker", "Head of Product, Quanta Health", "TB"),
        ("Meridian", "We asked for a demo for investors and got a product our underwriters open every morning.", "Jonas Keller", "COO, Meridian", "JK"),
        ("Northline", "One design system for six products, documented so well that new hires use it on their first day.", "Priya Nair", "Design Lead, Northline", "PN"),
        ("Kestrel", "Fast, honest about trade-offs and good company on a Friday call.", "Sam Okafor", "CTO, Kestrel", "SO"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-col gap-4 @3xl:flex-row @3xl:items-end @3xl:justify-between">
                    <h2 class="max-w-xl text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Trusted by teams who ship"</h2>
                    <p class="max-w-sm text-pretty text-muted-foreground">"Founders and product leads on working with us, in their own words."</p>
                </div>
                <div class="mt-12">
                    {move || {
                        let n = at.get();
                        let (_, quote, who, role, initials) = quotes[n];
                        view! {
                            <div class="grid overflow-hidden rounded-3xl border border-border bg-card @3xl:grid-cols-2">
                                <figure class="flex flex-col justify-between gap-10 p-8 @3xl:p-10">
                                    <span class="flex size-10 items-center justify-center rounded-xl bg-primary text-primary-foreground [&_svg]:size-5"><Icon d=QUOTE /></span>
                                    <blockquote class="text-pretty text-2xl font-medium leading-snug tracking-tight">{format!("“{quote}”")}</blockquote>
                                    <figcaption class="flex items-center gap-3">
                                        <Avatar class="size-10"><AvatarFallback>{initials}</AvatarFallback></Avatar>
                                        <span class="text-sm"><span class="block font-medium">{who}</span><span class="block text-muted-foreground">{role}</span></span>
                                    </figcaption>
                                </figure>
                                <div class="min-h-64" style={format!("background:linear-gradient(135deg, color-mix(in oklab, var(--chart-{}) 60%, transparent), color-mix(in oklab, var(--chart-{}) 45%, transparent))", n % 5 + 1, (n + 2) % 5 + 1)} role="img" aria-label="A picture from the project"></div>
                            </div>
                        }
                    }}
                    <div class="mt-6 flex flex-wrap justify-center gap-x-6 gap-y-2" role="group" aria-label="Clients">
                        {quotes.iter().enumerate().map(|(i, quote)| view! {
                            <button type="button" class="cursor-pointer text-sm font-medium text-muted-foreground hover:text-foreground aria-pressed:text-primary" aria-pressed={move || (at.get() == i).to_string()} on:click=move |_| at.set(i)>{quote.0}</button>
                        }).collect_view()}
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn services() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Everything a young product needs"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"From the first screen to the thousandth customer, under one roof."</p>
                </div>
                <div class="mt-12 grid gap-4 @2xl:grid-cols-2 @4xl:grid-cols-3">
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=PALETTE /></span>
                        <h3 class="mt-4 font-semibold">"Product design"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Interfaces people understand on the first try, tested before they are built."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"App design"</Badge><Badge variant=BadgeVariant::Outline>"Web design"</Badge><Badge variant=BadgeVariant::Outline>"Research"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=SEARCH /></span>
                        <h3 class="mt-4 font-semibold">"Search visibility"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Pages that rank for what your buyers type, written and built for it."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Technical audit"</Badge><Badge variant=BadgeVariant::Outline>"Content plan"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=TRENDING_UP /></span>
                        <h3 class="mt-4 font-semibold">"Conversion work"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Find where visitors drop off and fix it, one tested change at a time."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Heatmaps"</Badge><Badge variant=BadgeVariant::Outline>"A/B tests"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=CODE /></span>
                        <h3 class="mt-4 font-semibold">"Web development"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Fast sites and web apps on a stack your team can keep running."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Frontend"</Badge><Badge variant=BadgeVariant::Outline>"Backend"</Badge><Badge variant=BadgeVariant::Outline>"APIs"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=SETTINGS /></span>
                        <h3 class="mt-4 font-semibold">"Care and upkeep"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Updates, fixes and small features every month, without a new contract."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Bug fixes"</Badge><Badge variant=BadgeVariant::Outline>"Monitoring"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=REFRESH /></span>
                        <h3 class="mt-4 font-semibold">"Platform moves"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Move to a new CMS or stack without losing pages, rankings or sleep."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Migration"</Badge><Badge variant=BadgeVariant::Outline>"Redirects"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=ROCKET /></span>
                        <h3 class="mt-4 font-semibold">"MVP sprints"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"A first version in front of users in weeks, scoped to what you need to learn."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Scoping"</Badge><Badge variant=BadgeVariant::Outline>"Prototype"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=SPARKLES /></span>
                        <h3 class="mt-4 font-semibold">"AI features"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Assistants, search and automations that earn their place in the product."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Chat"</Badge><Badge variant=BadgeVariant::Outline>"Workflows"</Badge></div>
                    </div>
                    <div class="rounded-2xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=PENCIL /></span>
                        <h3 class="mt-4 font-semibold">"Brand identity"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"A name, a mark and a voice that hold up from app icon to billboard."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Outline>"Logo"</Badge><Badge variant=BadgeVariant::Outline>"Guidelines"</Badge></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn work() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto flex max-w-2xl flex-col items-center text-center">
                    <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-card px-3 py-1 text-xs font-medium"><span class="flex shrink-0 text-primary [&_svg]:size-3.5"><Icon d=BRIEFCASE /></span>"Work"</span>
                    <h2 class="mt-4 text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Selected work"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Four projects from the last year, from a checkout to a design system."</p>
                </div>
                <div class="mt-12 grid gap-6 @3xl:grid-cols-2">
                    <div class="grid content-start gap-6">
                        <article class="rounded-3xl border border-border bg-card p-6">
                            <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span>
                            <p class="mt-3 text-pretty text-muted-foreground">"Rebuilt the checkout and product pages, and lifted conversion by a quarter."</p>
                            <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"E-commerce"</Badge><Badge variant=BadgeVariant::Secondary>"Conversion"</Badge></div>
                            <div class="mt-6">
                                <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))">
                                    <div class="overflow-hidden rounded-lg border border-border bg-background">
                                        <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                        <div class="grid gap-2 p-3">
                                            <p class="text-sm font-semibold tracking-tight">"Checkout in one screen"</p>
                                            <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                            <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                            <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </article>
                        <article class="rounded-3xl border border-border bg-card p-6">
                            <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span>
                            <p class="mt-3 text-pretty text-muted-foreground">"Turned an investor demo into a copilot underwriters use every day."</p>
                            <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"AI"</Badge><Badge variant=BadgeVariant::Secondary>"Web app"</Badge></div>
                            <div class="mt-6">
                                <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 70%, transparent), color-mix(in oklab, var(--chart-4) 60%, transparent))">
                                    <div class="overflow-hidden rounded-lg border border-border bg-background">
                                        <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                        <div class="grid gap-2 p-3">
                                            <p class="text-sm font-semibold tracking-tight">"An underwriting copilot"</p>
                                            <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                            <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                            <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </article>
                    </div>
                    <div class="grid content-start gap-6 @3xl:pt-20">
                        <article class="rounded-3xl border border-border bg-card p-6">
                            <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span>
                            <p class="mt-3 text-pretty text-muted-foreground">"Designed and built a note-taking app that nurses actually like using."</p>
                            <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"Mobile"</Badge><Badge variant=BadgeVariant::Secondary>"AI"</Badge></div>
                            <div class="mt-6">
                                <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))">
                                    <div class="overflow-hidden rounded-lg border border-border bg-background">
                                        <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                        <div class="grid gap-2 p-3">
                                            <p class="text-sm font-semibold tracking-tight">"Notes that write themselves"</p>
                                            <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                            <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                            <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </article>
                        <article class="rounded-3xl border border-border bg-card p-6">
                            <span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span>
                            <p class="mt-3 text-pretty text-muted-foreground">"One design system and component library shared by six products."</p>
                            <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"Design system"</Badge></div>
                            <div class="mt-6">
                                <div class="rounded-2xl p-3" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-1) 60%, transparent))">
                                    <div class="overflow-hidden rounded-lg border border-border bg-background">
                                        <div class="flex items-center gap-1 border-b border-border px-2 py-1.5"><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span><span class="size-1.5 rounded-full bg-muted-foreground/40"></span></div>
                                        <div class="grid gap-2 p-3">
                                            <p class="text-sm font-semibold tracking-tight">"One system, six products"</p>
                                            <div class="h-1.5 w-3/4 rounded-full bg-muted"></div>
                                            <div class="h-1.5 w-1/2 rounded-full bg-muted"></div>
                                            <div class="mt-1 grid grid-cols-3 gap-1.5"><div class="aspect-square rounded-md bg-muted"></div><div class="aspect-square rounded-md bg-primary/30"></div><div class="aspect-square rounded-md bg-muted"></div></div>
                                        </div>
                                    </div>
                                </div>
                            </div>
                        </article>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn more_work() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid overflow-hidden rounded-3xl border border-border bg-card @3xl:grid-cols-2">
                    <div class="p-8 @3xl:p-12">
                        <h2 class="text-balance text-3xl font-semibold tracking-tight @2xl:text-4xl">"Forty more projects where these came from"</h2>
                        <p class="mt-3 text-pretty text-muted-foreground">"From one-page launches to platforms with a million users."</p>
                        <div class="mt-8 flex flex-wrap gap-3"><Button>"Book a call"</Button><Button variant=Variant::Ghost>"Browse all projects"</Button></div>
                    </div>
                    <div class="min-h-56" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))" role="img" aria-label="A collage of project pictures"></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn pricing() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto flex max-w-2xl flex-col items-center text-center">
                    <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-card px-3 py-1 text-xs font-medium"><span class="flex shrink-0 text-primary [&_svg]:size-3.5"><Icon d=DOLLAR_SIGN /></span>"Simple pricing"</span>
                    <h2 class="mt-4 text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Less than a hire costs, and quicker"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"A team on call each month, or a fixed price for one project. No lock-in either way."</p>
                </div>
                <div class="mx-auto mt-12 grid max-w-5xl gap-4 @3xl:grid-cols-2">
                    <div class="flex flex-col rounded-3xl border border-border bg-card p-6">
                        <h3 class="font-semibold">"Product team on call"</h3>
                        <p class="mt-1 text-sm text-muted-foreground">"For startups that need design and code every week without hiring."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"Startups"</Badge><Badge variant=BadgeVariant::Secondary>"Scale-ups"</Badge><Badge variant=BadgeVariant::Secondary>"Agencies"</Badge></div>
                        <p class="mt-6 flex items-baseline gap-1.5 text-sm text-muted-foreground">""<span class="text-3xl font-semibold tracking-tight text-foreground">"$4,800 a month"</span></p>
                        <div class="mt-4"><Button class="w-full">"Subscribe"</Button></div>
                        <div class="mt-6 flex-1 border-t border-border pt-6"><ul class="grid gap-2 text-sm">
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Two requests in progress at a time"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Design and development in one plan"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Pause or cancel any month"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A shared channel with the team"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"As many people on your side as you like"</span></li>
                    </ul></div>
                    </div>
                    <div class="flex flex-col rounded-3xl border border-border bg-card p-6">
                        <h3 class="font-semibold">"A fixed-price project"</h3>
                        <p class="mt-1 text-sm text-muted-foreground">"For a launch, a redesign or an MVP with a clear finish line."</p>
                        <div class="mt-4 flex flex-wrap gap-1.5"><Badge variant=BadgeVariant::Secondary>"Launches"</Badge><Badge variant=BadgeVariant::Secondary>"Redesigns"</Badge><Badge variant=BadgeVariant::Secondary>"MVPs"</Badge></div>
                        <p class="mt-6 flex items-baseline gap-1.5 text-sm text-muted-foreground">"From"<span class="text-3xl font-semibold tracking-tight text-foreground">"$9,500"</span></p>
                        <div class="mt-4"><Button variant=Variant::Outline class="w-full">"Get a quote"</Button></div>
                        <div class="mt-6 flex-1 border-t border-border pt-6"><ul class="grid gap-2 text-sm">
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Scope and timeline agreed before we start"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"The price fixed up front"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"For new products and rebuilds"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Only the services you need"</span></li>
                        <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A month of fixes after launch"</span></li>
                    </ul></div>
                    </div>
                </div>
                <div class="mx-auto mt-4 grid max-w-5xl gap-4 @2xl:grid-cols-2 @4xl:grid-cols-4">
                    <div class="rounded-2xl border border-border bg-card p-5"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=PAUSE /></span><h3 class="mt-3 text-sm font-semibold">"Pause between projects"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Keep your place in the queue while you test."</p></div>
                    <div class="rounded-2xl border border-border bg-card p-5"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=DOLLAR_SIGN /></span><h3 class="mt-3 text-sm font-semibold">"15% off a year"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Pay for twelve months up front and save."</p></div>
                    <div class="rounded-2xl border border-border bg-card p-5"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=CLOCK /></span><h3 class="mt-3 text-sm font-semibold">"A trial week"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Try the monthly plan for a week at half price."</p></div>
                    <div class="rounded-2xl border border-border bg-card p-5"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=KEY /></span><h3 class="mt-3 text-sm font-semibold">"Your code, your repo"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Everything we make is yours from day one."</p></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-10 @3xl:grid-cols-[1fr_1.4fr]">
                    <div>
                        <span class="inline-flex items-center gap-1.5 rounded-full border border-border bg-card px-3 py-1 text-xs font-medium"><span class="flex shrink-0 text-primary [&_svg]:size-3.5"><Icon d=CIRCLE_HELP /></span>"FAQ"</span>
                        <h2 class="mt-4 text-balance text-4xl font-semibold tracking-tight">"Questions people ask before the first call"</h2>
                        <p class="mt-3 text-pretty text-muted-foreground">"Anything else, ask us on the call. It is free and takes twenty minutes."</p>
                        <div class="mt-6"><Button variant=Variant::Outline>"See pricing"</Button></div>
                    </div>
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"How does the monthly plan work?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"You add requests to a shared board, we work through them two at a time, and you see progress every day."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"How much gets done in a month?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Usually a few landing pages, or one app feature from design to release. Big pieces are split so something ships every week."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"What about larger projects?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Those go on the fixed-price plan, with a scope and a timeline we agree on before we start."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"Can we work together for just one month?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. There is no minimum term, and you can pause instead of cancelling."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"What if we are not happy with the work?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Tell us. We revise until it is right, and if it still is not, you do not pay for that request."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"How fast do we see results?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Most requests come back in two to four working days."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn estimate() -> AnyView {
    let sent = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-10 rounded-3xl bg-primary p-8 text-primary-foreground @3xl:grid-cols-[1fr_1.2fr] @3xl:p-12">
                    <div class="flex flex-col justify-end">
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Tell us what you are building"</h2>
                        <p class="mt-3 opacity-80">"We reply within two working days, with a price and a plan."</p>
                    </div>
                    <div class="rounded-2xl bg-background p-6 text-foreground">
                        {move || if sent.get() {
                            view! {
                                <p class="flex items-center gap-2 py-10" role="status"><span class="flex text-primary [&_svg]:size-5"><Icon d=CIRCLE_CHECK /></span>"Thanks. Expect an estimate within two working days."</p>
                            }.into_any()
                        } else {
                            view! {
                                <form class="grid gap-5" on:submit=move |ev| { ev.prevent_default(); sent.set(true); }>
                                    <div class="grid gap-5 @2xl:grid-cols-2">
                                        <div class="grid gap-2"><Label html_for="rf-name">"01. Your name"</Label><Input attr:id="rf-name" attr:required=true attr:placeholder="Ana Ruiz" /></div>
                                        <div class="grid gap-2"><Label html_for="rf-email">"02. Email"</Label><Input attr:id="rf-email" attr:r#type="email" attr:required=true attr:placeholder="ana@company.com" /></div>
                                    </div>
                                    <div class="grid gap-2"><Label html_for="rf-need">"03. What do you need?"</Label><Input attr:id="rf-need" attr:placeholder="A website, an MVP, a redesign" /></div>
                                    <div class="grid gap-2"><Label html_for="rf-more">"04. Tell us more"</Label><Textarea attr:id="rf-more" attr:rows="4" attr:placeholder="What should it do, and by when?" /></div>
                                    <Button attr:r#type="submit" class="justify-self-start">"Send and book a call"</Button>
                                </form>
                            }.into_any()
                        }}
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full overflow-hidden border-t border-border bg-background px-6 pt-16 text-foreground">
            <div class="mx-auto max-w-6xl">
                <div class="grid gap-10 @3xl:grid-cols-[1.3fr_2fr]">
                    <div>
                        <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=LAYOUT_GRID /></span>"Reframe"</span>
                        <address class="mt-4 text-sm not-italic leading-relaxed text-muted-foreground">"Rua das Flores 28, 1200-195 Lisboa"<br />"+351 21 000 0000"<br />"hello@reframelabs.studio"</address>
                        <div class="mt-4"><div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"AR"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"TB"</AvatarFallback></Avatar></div></div>
                    </div>
                    <div class="grid grid-cols-2 gap-8 @2xl:grid-cols-3"><div><h3 class="text-sm font-medium">"Services"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Product design"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Web development"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"MVP sprints"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"AI features"</button></li></ul></div><div><h3 class="text-sm font-medium">"Studio"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Work"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li></ul></div><div><h3 class="text-sm font-medium">"Resources"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"MVP guide"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button></li></ul></div></div>
                </div>
                <div class="mt-12 flex flex-wrap items-center justify-between gap-4 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Reframe Labs, Lda."</p>
                    <div class="flex gap-4"><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Email"><Icon d=MAIL /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Newsletter"><Icon d=RSS /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Community"><Icon d=MESSAGE_CIRCLE /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Website"><Icon d=GLOBE /></button></div>
                </div>
                <p class="mt-10 flex items-center gap-[2cqw] text-[length:18cqw] font-bold leading-[0.8] tracking-tighter text-primary" aria-hidden="true"><span class="flex size-[15cqw] shrink-0 items-center justify-center rounded-[3cqw] bg-primary text-primary-foreground [&_svg]:size-[9cqw]"><Icon d=LAYOUT_GRID /></span>"reframe"</p>
            </div>
        </footer>
    }
    .into_any()
}
// </reframe>
