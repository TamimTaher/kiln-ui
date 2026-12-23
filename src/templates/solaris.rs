//! Solaris — AI Agent Startup: a template, one long page. The page is `solaris()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, BELL, BLOCKS, BOT, BRANCH, BUILDING, CHECK, CIRCLE_CHECK, CLOCK, CLOUD, DATABASE, DOLLAR_SIGN, DOWNLOAD, FILE_TEXT, GLOBE, LAYOUT_DASHBOARD, MAIL, MENU, PLUS, SEARCH, SERVER, SHIELD_CHECK, SPARKLE, SUN, TRENDING_UP, USERS, X, ZAP};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::slider::Slider;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "solaris",
    title: "Solaris",
    summary: "A landing page for a company that sells AI agents: a hero over a look inside the product, what it can build, why larger teams pick it, where it pays off, customers' words and plans priced by seat.",
    examples: &[("solaris", "Solaris — AI Agent Startup", "AI Agent Startup", "An AI agent platform's landing page: a hero above a dashboard preview, customer logos, four capability cards, six reasons for larger teams, four use cases with results, a customer quote you can page through, pricing with a seat slider, a closing call and a footer.")],
    source: include_str!("solaris.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "solaris" => solaris().into_any(),
        _ => ().into_any(),
    }
}

// <solaris>
/// Solaris — AI Agent Startup.
pub fn solaris() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.6 0.2 258);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.6 0.2 258)">
            {header()}
            {hero()}
            {logos()}
            {features()}
            {enterprise()}
            {use_cases()}
            {testimonial()}
            {pricing()}
            {closing()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="bg-background px-4 pt-4">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-8 rounded-2xl border border-border bg-card/70 px-4 shadow-sm">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SUN /></span>"Solaris"</span>
                <div class="hidden flex-1 items-center justify-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Capabilities"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Use cases"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button variant=Variant::Ghost size=Size::Sm>"Log in"</Button><Button size=Size::Sm>"Get started"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto mt-2 grid max-w-5xl gap-1 rounded-2xl border border-border bg-card p-2 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Features"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Capabilities"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Use cases"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button>
                <div class="mt-2 flex gap-2"><Button variant=Variant::Ghost size=Size::Sm>"Log in"</Button><Button size=Size::Sm>"Get started"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-6 pb-8 pt-20">
            <div class="pointer-events-none absolute inset-0" style="background:radial-gradient(55% 40% at 50% 0%, color-mix(in oklab, var(--primary) 22%, transparent), transparent 70%)" aria-hidden="true"></div>
            <div class="relative mx-auto flex max-w-4xl flex-col items-center text-center">
                <span class="flex items-center gap-2 rounded-full border border-border bg-card/70 py-1 pl-1 pr-3 text-sm"><Badge>"New"</Badge>"Agent teams are out of beta"<span class="flex shrink-0 text-muted-foreground [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /></span></span>
                <h1 class="mt-6 text-balance text-5xl font-semibold tracking-tight @3xl:text-7xl">"Agents that "<span class="text-primary">"finish the work"</span>" you hand them"</h1>
                <p class="mt-5 max-w-2xl text-pretty text-lg text-muted-foreground">"Write a brief. Solaris plans it, shares it out between agents that use your real tools, and asks a person before anything important goes out."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3"><Button size=Size::Lg>"Start for free"</Button><Button variant=Variant::Ghost size=Size::Lg>"Book a demo"</Button></div>
            </div>
            <div class="relative mx-auto mt-16 max-w-6xl">
                <div class="overflow-hidden rounded-xl border border-border bg-card shadow-lg ">
                    <div class="flex items-center gap-2 border-b border-border px-4 py-2.5">
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                        <span class="ml-3 flex-1 truncate rounded-md bg-muted px-3 py-1 text-center font-mono text-xs text-muted-foreground">"app.solaris.ai"</span>
                    </div>
                    <div class="grid text-left text-sm @3xl:grid-cols-[13rem_1fr]">
                        <aside class="hidden border-r border-border p-3 @3xl:block">
                            <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SUN /></span>"Solaris"</span>
                            <ul class="mt-6 grid gap-0.5"><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 bg-muted font-medium"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=LAYOUT_DASHBOARD /></span>"Overview"</li><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=BOT /></span>"Agents"</li><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=ZAP /></span>"Runs"</li><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Approvals"</li><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=DATABASE /></span>"Memory"</li><li class="flex items-center gap-2 rounded-md px-2.5 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=BLOCKS /></span>"Integrations"</li></ul>
                        </aside>
                        <div class="min-w-0 p-4 @3xl:p-6">
                            <div class="flex items-center gap-3">
                                <div class="flex h-9 flex-1 items-center gap-2 rounded-lg border border-border px-3 text-muted-foreground @3xl:max-w-xs"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=SEARCH /></span>"Search runs and agents"</div>
                                <span class="ml-auto flex text-muted-foreground [&_svg]:size-4"><Icon d=BELL /></span>
                                <Avatar class="size-8"><AvatarFallback>"PN"</AvatarFallback></Avatar>
                            </div>
                            <div class="mt-6 flex flex-wrap items-center justify-between gap-3">
                                <p class="text-xl font-semibold tracking-tight">"Good morning, Priya"</p>
                                <div class="flex gap-2"><Button variant=Variant::Outline size=Size::Sm><Icon d=DOWNLOAD />"Export"</Button><Button size=Size::Sm><Icon d=PLUS />"New agent"</Button></div>
                            </div>
                            <div class="mt-4 grid grid-cols-2 gap-3 @4xl:grid-cols-4"><div class="rounded-xl border border-border p-3"><div class="flex items-center gap-2 text-xs text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=BOT /></span>"Active agents"</div><p class="mt-2 text-2xl font-semibold tabular-nums tracking-tight">"24"</p><p class="mt-0.5 text-xs text-muted-foreground">"3 added this week"</p></div><div class="rounded-xl border border-border p-3"><div class="flex items-center gap-2 text-xs text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ZAP /></span>"Runs today"</div><p class="mt-2 text-2xl font-semibold tabular-nums tracking-tight">"1,284"</p><p class="mt-0.5 text-xs text-muted-foreground">"12% more than Monday"</p></div><div class="rounded-xl border border-border p-3"><div class="flex items-center gap-2 text-xs text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=CLOCK /></span>"Waiting on you"</div><p class="mt-2 text-2xl font-semibold tabular-nums tracking-tight">"7"</p><p class="mt-0.5 text-xs text-muted-foreground">"2 marked urgent"</p></div><div class="rounded-xl border border-border p-3"><div class="flex items-center gap-2 text-xs text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=DOLLAR_SIGN /></span>"Spend this month"</div><p class="mt-2 text-2xl font-semibold tabular-nums tracking-tight">"$412"</p><p class="mt-0.5 text-xs text-muted-foreground">"of a $1,000 limit"</p></div></div>
                            <div class="mt-3 grid gap-3 @4xl:grid-cols-[1.1fr_1fr]">
                                <div class="rounded-xl border border-border p-4">
                                    <div class="flex flex-wrap items-center justify-between gap-2"><p class="font-medium">"Runs per day"</p><Badge variant=BadgeVariant::Success>"18% up on last week"</Badge></div>
                                    <p class="mt-1 text-2xl font-semibold tabular-nums tracking-tight">"1,284"</p>
                                    <svg viewBox="0 0 300 100" preserveAspectRatio="none" class="mt-4 h-36 w-full" role="img" aria-label="Runs per day, rising over the last twelve days"><line x1="0" x2="300" y1="25" y2="25" class="stroke-border" stroke-width="1" vector-effect="non-scaling-stroke" /><line x1="0" x2="300" y1="50" y2="50" class="stroke-border" stroke-width="1" vector-effect="non-scaling-stroke" /><line x1="0" x2="300" y1="75" y2="75" class="stroke-border" stroke-width="1" vector-effect="non-scaling-stroke" /><path d="M0.0 77.5 L27.3 67.5 L54.5 72.5 L81.8 57.5 L109.1 62.5 L136.4 45.0 L163.6 51.2 L190.9 35.0 L218.2 41.2 L245.5 23.8 L272.7 27.5 L300.0 10.0 L300 100 L0 100 Z" style="fill:color-mix(in oklab, var(--primary) 22%, transparent)" /><path d="M0.0 77.5 L27.3 67.5 L54.5 72.5 L81.8 57.5 L109.1 62.5 L136.4 45.0 L163.6 51.2 L190.9 35.0 L218.2 41.2 L245.5 23.8 L272.7 27.5 L300.0 10.0" class="fill-none stroke-primary" stroke-width="2" vector-effect="non-scaling-stroke" /></svg>
                                </div>
                                <div class="overflow-hidden rounded-xl border border-border">
                                    <p class="border-b border-border px-4 py-3 font-medium">"Recent runs"</p>
                                    <ul class="divide-y divide-border"><li class="flex items-center gap-3 px-4 py-2.5"><span class="min-w-0 flex-1"><span class="block truncate font-medium">"Escalation from Meridian"</span><span class="block text-xs text-muted-foreground">"Intake agent · 2 min ago"</span></span><Badge variant=BadgeVariant::Info>"Running"</Badge></li><li class="flex items-center gap-3 px-4 py-2.5"><span class="min-w-0 flex-1"><span class="block truncate font-medium">"Weekly churn report"</span><span class="block text-xs text-muted-foreground">"Research agent · 14 min ago"</span></span><Badge variant=BadgeVariant::Warning>"Waiting"</Badge></li><li class="flex items-center gap-3 px-4 py-2.5"><span class="min-w-0 flex-1"><span class="block truncate font-medium">"Refund for order 1042"</span><span class="block text-xs text-muted-foreground">"Draft agent · 32 min ago"</span></span><Badge variant=BadgeVariant::Success>"Done"</Badge></li><li class="flex items-center gap-3 px-4 py-2.5"><span class="min-w-0 flex-1"><span class="block truncate font-medium">"CRM notes from calls"</span><span class="block text-xs text-muted-foreground">"Sync agent · 1 h ago"</span></span><Badge variant=BadgeVariant::Destructive>"Failed"</Badge></li><li class="flex items-center gap-3 px-4 py-2.5"><span class="min-w-0 flex-1"><span class="block truncate font-medium">"Renewal quote for Kestrel"</span><span class="block text-xs text-muted-foreground">"Review agent · 2 h ago"</span></span><Badge variant=BadgeVariant::Success>"Done"</Badge></li></ul>
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
                <div class="pointer-events-none absolute inset-x-0 bottom-0 h-40" style="background:linear-gradient(to top, var(--background), transparent)" aria-hidden="true"></div>
            </div>
        </section>
    }
    .into_any()
}

fn logos() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-5xl">
                <p class="text-center text-sm text-muted-foreground">"Running in production at"</p>
                <div class="mt-6 flex flex-wrap items-center justify-center gap-x-10 gap-y-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn features() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-col gap-6 @3xl:flex-row @3xl:items-end @3xl:justify-between">
                    <div class="max-w-2xl">
                        <h2 class="text-balance text-3xl font-semibold tracking-tight @2xl:text-5xl">"From one prompt to "<span class="text-primary">"a team of agents"</span></h2>
                        <p class="mt-4 text-pretty text-muted-foreground">"Build, test, watch and fix agents in one place, whether they answer one inbox or work through a whole department's backlog."</p>
                    </div>
                    <span class="shrink-0"><Button variant=Variant::Outline>"Book a demo"<Icon d=ARROW_RIGHT /></Button></span>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-2">
                    <div class="relative min-h-72 overflow-hidden rounded-2xl border border-border bg-card p-8">
                        <div class="relative max-w-sm @3xl:max-w-[62%]">
                            <h3 class="text-xl font-semibold tracking-tight">"Build agents on a canvas"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"Lay out what an agent should do as steps, try it on real cases, and ship it when the answers look right."</p>
                            <ul class="mt-6 grid gap-2.5 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Every change versioned"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Saved test cases for each agent"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Roll back in one click"</span></li>
                            </ul>
                        </div>
                        <div class="pointer-events-none absolute bottom-6 right-6 hidden @3xl:block" aria-hidden="true"><svg viewBox="0 0 150 100" class="w-40" fill="none"><path d="M48 24 H75 V76 H102 M75 50 H102" class="stroke-muted-foreground/50" stroke-width="2" /><rect x="8" y="12" width="40" height="24" rx="6" class="fill-primary" /><rect x="102" y="38" width="40" height="24" rx="6" class="fill-muted stroke-border" stroke-width="1.5" /><rect x="102" y="64" width="40" height="24" rx="6" class="fill-muted stroke-border" stroke-width="1.5" /><circle cx="75" cy="50" r="5" class="fill-primary" /></svg></div>
                    </div>
                    <div class="relative min-h-72 overflow-hidden rounded-2xl border border-border bg-card p-8">
                        <div class="relative max-w-sm @3xl:max-w-[62%]">
                            <h3 class="text-xl font-semibold tracking-tight">"Reasoning you can read and edit"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"See each plan before it runs, change a step in plain words, and keep the strategies that work as presets for the next agent."</p>
                        </div>
                        <div class="pointer-events-none absolute bottom-6 right-6 hidden @3xl:block" aria-hidden="true"><svg viewBox="0 0 140 110" class="w-36"><polygon points="70,58 126,82 70,106 14,82" class="fill-muted stroke-border" stroke-width="1.5" /><polygon points="70,40 126,64 70,88 14,64" class="fill-muted stroke-border" stroke-width="1.5" /><polygon points="70,22 126,46 70,70 14,46" class="fill-primary" /></svg></div>
                    </div>
                    <div class="relative min-h-72 overflow-hidden rounded-2xl border border-border bg-card p-8">
                        <div class="relative max-w-sm @3xl:max-w-[62%]">
                            <h3 class="text-xl font-semibold tracking-tight">"Decisions inside guardrails"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"Agents pick their next step on their own, within limits you set, and learn from the corrections you make."</p>
                            <ul class="mt-6 grid gap-2.5 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Spending limits per agent"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A person approves risky steps"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Corrections become rules"</span></li>
                            </ul>
                        </div>
                        <div class="pointer-events-none absolute bottom-6 right-6 hidden @3xl:block" aria-hidden="true"><svg viewBox="0 0 140 110" class="w-36" fill="none"><path d="M70 16 V46 L36 70 M70 46 L104 70 M36 70 L22 96 M36 70 L50 96 M104 70 L90 96 M104 70 L118 96" class="stroke-muted-foreground/50" stroke-width="2" /><circle cx="70" cy="16" r="9" class="fill-primary" /><circle cx="70" cy="46" r="6" class="fill-primary" /><circle cx="36" cy="70" r="5" class="fill-muted-foreground" /><circle cx="104" cy="70" r="5" class="fill-muted-foreground" /><circle cx="22" cy="96" r="4" class="fill-muted-foreground" /><circle cx="50" cy="96" r="4" class="fill-muted-foreground" /><circle cx="90" cy="96" r="4" class="fill-muted-foreground" /><circle cx="118" cy="96" r="4" class="fill-muted-foreground" /></svg></div>
                    </div>
                    <div class="relative min-h-72 overflow-hidden rounded-2xl border border-border bg-card p-8">
                        <div class="relative max-w-sm @3xl:max-w-[62%]">
                            <h3 class="text-xl font-semibold tracking-tight">"Plugs into what you already run"</h3>
                            <p class="mt-2 text-pretty text-sm text-muted-foreground">"Databases, APIs, inboxes and webhooks connect in minutes, with keys that stay in your own account."</p>
                        </div>
                        <div class="pointer-events-none absolute bottom-6 right-6 hidden @3xl:block" aria-hidden="true"><div class="grid grid-cols-3 gap-2"><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground [&_svg]:size-5"><Icon d=DATABASE /></span><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground [&_svg]:size-5"><Icon d=MAIL /></span><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground [&_svg]:size-5"><Icon d=CLOUD /></span><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground [&_svg]:size-5"><Icon d=SERVER /></span><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-primary text-primary-foreground [&_svg]:size-5"><Icon d=BOT /></span><span class="flex size-11 items-center justify-center rounded-xl border border-border bg-muted text-muted-foreground [&_svg]:size-5"><Icon d=GLOBE /></span></div></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn enterprise() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"Ready for teams with rules to follow"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Memory, controls and records that hold up when hundreds of agents run at once."</p>
                </div>
                <div class="mt-12 grid gap-4 @2xl:grid-cols-2 @4xl:grid-cols-3">
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=BRANCH /></span>
                        <h3 class="mt-4 font-semibold">"Plan before acting"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Each brief becomes a plan you can read and change before a single tool is called."</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=ZAP /></span>
                        <h3 class="mt-4 font-semibold">"Use your real tools"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Agents call your APIs, query your database and open pull requests, with keys you control."</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=DATABASE /></span>
                        <h3 class="mt-4 font-semibold">"Remember across runs"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"What an agent learned last week is there next week, and you can edit or delete it."</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=USERS /></span>
                        <h3 class="mt-4 font-semibold">"Hand off to a person"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Anything risky waits for a yes in chat. Approving takes one tap."</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=SHIELD_CHECK /></span>
                        <h3 class="mt-4 font-semibold">"Stay inside the lines"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"Spending limits, allowed tools and data rules are set per agent, not per prompt."</p>
                    </div>
                    <div class="rounded-xl border border-border bg-card p-6">
                        <span class="flex size-10 items-center justify-center rounded-lg bg-primary/12 text-primary [&_svg]:size-5"><Icon d=FILE_TEXT /></span>
                        <h3 class="mt-4 font-semibold">"Show every step"</h3>
                        <p class="mt-1.5 text-pretty text-sm text-muted-foreground">"A run is a log you can replay: each thought, call and answer, with its cost."</p>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn use_cases() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Where teams put agents first"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Four jobs where agents tend to pay for themselves within a quarter."</p>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-2">
                    <div class="flex flex-col rounded-2xl border border-border bg-card p-6">
                        <span class="self-start"><Badge variant=BadgeVariant::Secondary>"Support"</Badge></span>
                        <h3 class="mt-4 text-xl font-semibold tracking-tight">"Answers while you sleep"</h3>
                        <p class="mt-2 flex-1 text-pretty text-sm text-muted-foreground">"Agents read the ticket, check the account and reply, and pass anything unusual to a person with notes attached."</p>
                        <p class="mt-6 flex items-center gap-2 text-sm font-medium text-primary"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"7 in 10 tickets closed alone, first reply in 40 s"</p>
                    </div>
                    <div class="flex flex-col rounded-2xl border border-border bg-card p-6">
                        <span class="self-start"><Badge variant=BadgeVariant::Secondary>"Sales"</Badge></span>
                        <h3 class="mt-4 text-xl font-semibold tracking-tight">"Every lead hears back"</h3>
                        <p class="mt-2 flex-1 text-pretty text-sm text-muted-foreground">"Agents look up each sign-up, write a first note in your voice and book the call when someone says yes."</p>
                        <p class="mt-6 flex items-center gap-2 text-sm font-medium text-primary"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"2.4× more meetings booked, 9 hours a week saved"</p>
                    </div>
                    <div class="flex flex-col rounded-2xl border border-border bg-card p-6">
                        <span class="self-start"><Badge variant=BadgeVariant::Secondary>"Finance"</Badge></span>
                        <h3 class="mt-4 text-xl font-semibold tracking-tight">"Month-end without the spreadsheets"</h3>
                        <p class="mt-2 flex-1 text-pretty text-sm text-muted-foreground">"Agents match invoices to payments, chase what is missing and draft the close for review."</p>
                        <p class="mt-6 flex items-center gap-2 text-sm font-medium text-primary"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"Books closed in 3 days instead of 9"</p>
                    </div>
                    <div class="flex flex-col rounded-2xl border border-border bg-card p-6">
                        <span class="self-start"><Badge variant=BadgeVariant::Secondary>"Research"</Badge></span>
                        <h3 class="mt-4 text-xl font-semibold tracking-tight">"Briefs from your own data"</h3>
                        <p class="mt-2 flex-1 text-pretty text-sm text-muted-foreground">"Agents pull from your warehouse, notes and calls, and have a sourced brief ready by morning."</p>
                        <p class="mt-6 flex items-center gap-2 text-sm font-medium text-primary"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"40 sources a brief, every claim linked"</p>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn testimonial() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("We gave first-line support to Solaris in a week. My team now spends its day on the hard tickets, and customers get answers at three in the morning.", "Dana Whitfield", "Head of Support", "Northline", "DW"),
        ("Every sign-up gets a thoughtful first note within minutes. Our reps start the day with meetings booked instead of a list to chase.", "Marcus Oyelaran", "VP of Sales", "Quanta", "MO"),
        ("Month-end used to take nine days and a lot of coffee. Agents match the payments overnight, and we only look at what they could not.", "Ilse Brandt", "Finance Director", "Kestrel", "IB"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-5xl">
                <div class="relative overflow-hidden rounded-3xl border border-border p-8 @3xl:p-14" style="background-image:linear-gradient(to right, color-mix(in oklab, var(--border) 70%, transparent) 1px, transparent 1px), linear-gradient(to bottom, color-mix(in oklab, var(--border) 70%, transparent) 1px, transparent 1px);background-size:56px 56px">
                    {move || {
                        let (quote, who, role, company, initials) = quotes[at.get()];
                        view! {
                            <figure class="grid gap-8 @3xl:grid-cols-[auto_1fr]">
                                <div class="flex size-20 items-center justify-center rounded-2xl bg-muted text-xl font-semibold" aria-hidden="true">{initials}</div>
                                <div>
                                    <blockquote class="text-balance text-2xl font-medium leading-snug tracking-tight @3xl:text-3xl">{format!("“{quote}”")}</blockquote>
                                    <figcaption class="mt-8 flex flex-wrap items-center gap-x-10 gap-y-3">
                                        <span class="text-lg font-semibold tracking-tight">{company}</span>
                                        <span class="text-sm"><span class="block font-medium">{who}</span><span class="block text-muted-foreground">{role}</span></span>
                                    </figcaption>
                                </div>
                            </figure>
                        }
                    }}
                    <div class="mt-10 flex items-center justify-end gap-4">
                        <div class="flex gap-3 font-mono text-sm">
                            {(0..3usize).map(|i| view! {
                                <button type="button" class="cursor-pointer text-muted-foreground hover:text-foreground aria-pressed:text-foreground" aria-label={format!("Show quote {}", i + 1)}aria-pressed={move || (at.get() == i).to_string()} on:click=move |_| at.set(i)>{format!("{:02}", i + 1)}</button>
                            }).collect_view()}
                        </div>
                        <div class="h-0.5 w-24 overflow-hidden rounded-full bg-muted"><div class="h-full bg-primary transition-[width] duration-300" style:width={move || format!("{}%", (at.get() + 1) * 100 / 3)}></div></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn pricing() -> AnyView {
    let yearly = RwSignal::new(false);
    let seats = RwSignal::new(vec![3.0]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Pricing that grows with the team"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Start free. Pay per seat once agents are doing real work."</p>
                </div>
                <div class="mt-8 flex justify-center">
                    <div class="flex items-center gap-1 rounded-full border border-border bg-card p-1 text-sm" role="group" aria-label="Billing period">
                        <button type="button" class="cursor-pointer rounded-full px-4 py-1.5 text-muted-foreground aria-pressed:bg-muted aria-pressed:text-foreground" aria-pressed={move || (!yearly.get()).to_string()} on:click=move |_| yearly.set(false)>"Monthly"</button>
                        <button type="button" class="flex cursor-pointer items-center gap-2 rounded-full py-1.5 pl-4 pr-1.5 text-muted-foreground aria-pressed:bg-muted aria-pressed:text-foreground" aria-pressed={move || yearly.get().to_string()} on:click=move |_| yearly.set(true)>"Yearly"<Badge>"−10%"</Badge></button>
                    </div>
                </div>
                <div class="mx-auto mt-10 grid max-w-5xl gap-4 @3xl:grid-cols-3">
                    <div class="flex flex-col rounded-2xl p-6 border border-border bg-card">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=SPARKLE /></span>
                        <h3 class="mt-4 font-semibold">"Hobby"</h3>
                        <p class="mt-1 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">"$0"</span><span class="text-sm text-muted-foreground">"forever"</span></p>
                        <p class="mt-6 text-sm font-medium">"What you get"</p>
                        <div class="mt-3 flex-1"><ul class="grid gap-2 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"1 seat"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"3 agents"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"1,000 runs a month"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"No card needed"</span></li>
                            </ul></div>
                        <div class="mt-8"><Button variant=Variant::Outline class="w-full">"Start free"</Button></div>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 bg-primary text-primary-foreground shadow-xl">
                        <span class="flex shrink-0  [&_svg]:size-6"><Icon d=USERS /></span>
                        <h3 class="mt-4 font-semibold">"Team"</h3>
                        <p class="mt-1 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || format!("${}", seats.with(|s| s[0] as u32) * if yearly.get() { 17 } else { 19 })}</span><span class="text-sm opacity-80">"per month"</span></p>
                        <div class="mt-5" style="--primary:var(--primary-foreground)"><Slider value=seats min=1.0 max=50.0 label="Seats" /></div>
                        <p class="mt-2 text-xs opacity-80">{move || format!("{} seats at ${} each", seats.with(|s| s[0] as u32), if yearly.get() { 17 } else { 19 })}</p>
                        <p class="mt-6 text-sm font-medium">"What you get"</p>
                        <div class="mt-3 flex-1"><ul class="grid gap-2 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary-foreground [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited agents"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary-foreground [&_svg]:size-4"><Icon d=CHECK /></span><span>"50,000 runs a month"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary-foreground [&_svg]:size-4"><Icon d=CHECK /></span><span>"Approvals in chat"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary-foreground [&_svg]:size-4"><Icon d=CHECK /></span><span>"Run history for 90 days"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary-foreground [&_svg]:size-4"><Icon d=CHECK /></span><span>"Email support, reply within a day"</span></li>
                            </ul></div>
                        <div class="mt-8"><Button variant=Variant::Secondary class="w-full">"Start a 14-day trial"</Button></div>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 border border-border bg-card">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=BUILDING /></span>
                        <h3 class="mt-4 font-semibold">"Enterprise"</h3>
                        <p class="mt-1 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">"Let's talk"</span><span class="text-sm text-muted-foreground">""</span></p>
                        <p class="mt-6 text-sm font-medium">"What you get"</p>
                        <div class="mt-3 flex-1"><ul class="grid gap-2 text-sm">
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited runs"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"SSO and an audit log"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Your own model keys"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Data kept in your region"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"On-premise option"</span></li>
                                <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A named engineer"</span></li>
                            </ul></div>
                        <div class="mt-8"><Button class="w-full">"Contact sales"</Button></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn closing() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-6 py-24">
            <div class="pointer-events-none absolute inset-0" style="background:radial-gradient(55% 40% at 50% 100%, color-mix(in oklab, var(--primary) 22%, transparent), transparent 70%)" aria-hidden="true"></div>
            <div class="relative mx-auto flex max-w-3xl flex-col items-center text-center">
                <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Hand an "<span class="text-primary">"agent"</span>" its first job"</h2>
                <p class="mt-4 max-w-xl text-pretty text-muted-foreground">"Free for 1,000 runs a month. Setup takes about an hour, and no one will call you to upsell."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3"><Button size=Size::Lg>"Start for free"</Button><Button variant=Variant::Ghost size=Size::Lg>"Book a demo"</Button></div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-t border-border px-6 py-12">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-10 @3xl:grid-cols-[1.3fr_2fr]">
                    <div>
                        <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SUN /></span>"Solaris"</span>
                        <p class="mt-3 max-w-xs text-pretty text-sm text-muted-foreground">"Agents that plan, act and ask before anything important goes out."</p>
                    </div>
                    <div class="grid grid-cols-2 gap-8 @2xl:grid-cols-4"><div><h3 class="text-sm font-medium">"Platform"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Agents"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Orchestration"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Memory"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Security"</button></li></ul></div><div><h3 class="text-sm font-medium">"Resources"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Docs"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"API reference"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Starter agents"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button></li></ul></div><div><h3 class="text-sm font-medium">"Use cases"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Support"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Sales"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Finance"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Research"</button></li></ul></div><div><h3 class="text-sm font-medium">"Company"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Status"</button></li></ul></div></div>
                </div>
                <div class="mt-10 flex flex-wrap gap-2"><Badge variant=BadgeVariant::Outline>"SOC 2 Type II"</Badge><Badge variant=BadgeVariant::Outline>"GDPR ready"</Badge><Badge variant=BadgeVariant::Outline>"ISO 27001"</Badge></div>
                <div class="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Solaris Labs, Inc."</p>
                    <div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}
// </solaris>
