//! Studio IX — MVP Agency: a template, one long page. The page is `studio_ix()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_LEFT, ARROW_RIGHT, CHECK, CIRCLE_CHECK, CIRCLE_HELP, COMPONENT, MENU, MONITOR, MOUSE_POINTER_2, PHONE, REFRESH, ROCKET, SPARKLES, TRENDING_UP, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "studio-ix",
    title: "Studio IX",
    summary: "A site for a studio that builds first versions of products in six weeks: a big promise, a showcase, why speed matters, numbers, projects, services, the process, two plans, a client's words, questions and a short funnel to start.",
    examples: &[("studio-ix", "Studio IX — MVP Agency", "MVP Agency", "An MVP agency's site in large capitals: a hero with a moving band and client logos, a showcase picture, three reasons, three figures, two projects, four services, a four-step timeline, two plans, a review carousel, questions, an estimate panel with a three-step funnel and a footer.")],
    source: include_str!("studio_ix.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "studio-ix" => studio_ix().into_any(),
        _ => ().into_any(),
    }
}

// <studio-ix>
/// Studio IX — MVP Agency.
pub fn studio_ix() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.55 0.21 268);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.55 0.21 268)">
            {header()}
            {hero()}
            {showcase()}
            {speed()}
            {numbers()}
            {projects()}
            {services()}
            {process()}
            {pricing()}
            {reviews()}
            {faq()}
            {estimate()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md border border-border [&_svg]:size-4"><Icon d=COMPONENT /></span>"Studio IX"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Portfolio"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"How it works"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQs"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Portfolio"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"How it works"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Services"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"FAQs"</button>
                <div class="mt-2 flex gap-2"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden pb-16 pt-16">
            <div class="pointer-events-none absolute inset-0" style="background:radial-gradient(70% 50% at 50% 100%, color-mix(in oklab, var(--primary) 35%, transparent), transparent 70%)" aria-hidden="true"></div>
            <div class="relative mx-auto max-w-6xl px-6">
                <p class="flex justify-center"><span class="flex items-center gap-2 rounded-full border border-border bg-card px-3 py-1 text-xs"><span class="size-2 rounded-full bg-emerald-500"></span>"Taking two new projects this quarter"</span></p>
                <div class="mt-8 grid gap-6 @3xl:grid-cols-[2fr_1fr] @3xl:items-end">
                    <h1 class="text-[length:9cqw] font-semibold uppercase leading-[0.95] tracking-tight">"Your first version, live in six weeks"</h1>
                    <p class="max-w-xs text-pretty text-sm uppercase text-muted-foreground">"We build investor-ready first versions of products, with the speed and care of a senior team."</p>
                </div>
            </div>
            <div class="relative mx-6 mt-10 overflow-hidden rounded-full bg-foreground py-3 text-background">
                <Marquee label="Our promise" speed=60.0 show_edges=false>
                    <MarqueeContent>
                        <MarqueeItem><span class="flex items-center gap-6 whitespace-nowrap px-3 text-4xl font-semibold uppercase tracking-tight">"Fixed price"<span class="text-primary">"✦"</span>"Senior team"<span class="text-primary">"✦"</span></span></MarqueeItem><MarqueeItem><span class="flex items-center gap-6 whitespace-nowrap px-3 text-4xl font-semibold uppercase tracking-tight">"Fixed price"<span class="text-primary">"✦"</span>"Senior team"<span class="text-primary">"✦"</span></span></MarqueeItem>
                    </MarqueeContent>
                </Marquee>
            </div>
            <p class="relative mt-8 flex items-center justify-center gap-2 text-xs uppercase tracking-wider text-muted-foreground [&_svg]:size-4"><Icon d=MOUSE_POINTER_2 />"Learn more"</p>
            <p class="relative mx-auto mt-12 max-w-6xl px-6 text-xs uppercase tracking-wider text-muted-foreground">"Teams we have launched"</p>
            <Marquee label="Clients" class="relative mt-4">
                <MarqueeContent>
                    <MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span></span></MarqueeItem><MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span></span></MarqueeItem><MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span></span></MarqueeItem><MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></span></MarqueeItem><MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Solstice"</span></span></MarqueeItem><MarqueeItem><span class="px-6"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Fathom"</span></span></MarqueeItem>
                </MarqueeContent>
            </Marquee>
        </section>
    }
    .into_any()
}

fn showcase() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-6xl">
                <div class="relative flex aspect-[21/9] items-start justify-between rounded-3xl p-6 text-sm text-white" style="background:linear-gradient(160deg, oklch(0.35 0 0), oklch(0.15 0 0))" role="img" aria-label="A phone showing an app Studio IX built">
                    <span>"Studio IX showcase"</span><span>"© 2026"</span>
                    <div class="absolute bottom-0 left-1/2 h-3/4 w-1/4 -translate-x-1/2 rounded-t-3xl border-4 border-b-0 border-zinc-700 bg-zinc-900"><div class="m-3 h-full rounded-t-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))"></div></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn speed() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto max-w-3xl text-center">
                    <h2 class="text-5xl @3xl:text-6xl font-semibold uppercase leading-[0.95] tracking-tight">"Ship first."<br />"Polish with proof."</h2>
                    <p class="mt-4 text-pretty text-muted-foreground">"Speed decides most startups. We help you ship a version people can use, learn from them and improve, all in six weeks."</p>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-3">
                    <div class="rounded-2xl border border-border bg-card p-6"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=ROCKET /></span><h3 class="mt-6 text-xl font-semibold">"Six weeks, not six months"</h3><p class="mt-2 text-pretty text-sm text-muted-foreground">"A working product in six weeks, so you launch while the idea is still fresh."</p></div>
                    <div class="rounded-2xl border border-border bg-card p-6"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=CIRCLE_CHECK /></span><h3 class="mt-6 text-xl font-semibold">"Real users, early"</h3><p class="mt-2 text-pretty text-sm text-muted-foreground">"Put it in front of real customers and learn whether it solves their problem."</p></div>
                    <div class="rounded-2xl border border-border bg-card p-6"><span class="flex shrink-0 text-primary [&_svg]:size-5"><Icon d=REFRESH /></span><h3 class="mt-6 text-xl font-semibold">"Changes backed by data"</h3><p class="mt-2 text-pretty text-sm text-muted-foreground">"Use what people do, not what they say, to decide what to build next."</p></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn numbers() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-4xl">
                <div class="text-center"><h2 class="text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"Two years in numbers"</h2><p class="mt-2 text-muted-foreground">"What the last two years added up to"</p></div>
                <div class="mt-12 grid grid-cols-3 gap-6 text-center">
                    <div><p class="flex items-start justify-center gap-1 text-6xl font-semibold tabular-nums @3xl:text-8xl">"24"<span class="flex text-emerald-500 [&_svg]:size-5"><Icon d=TRENDING_UP /></span></p><p class="mt-2 text-sm text-muted-foreground">"MVPs shipped"</p></div>
                    <div><p class="flex items-start justify-center gap-1 text-6xl font-semibold tabular-nums @3xl:text-8xl">"19"<span class="flex text-emerald-500 [&_svg]:size-5"><Icon d=TRENDING_UP /></span></p><p class="mt-2 text-sm text-muted-foreground">"Happy founders"</p></div>
                    <div><p class="flex items-start justify-center gap-1 text-6xl font-semibold tabular-nums @3xl:text-8xl">"11"<span class="flex text-emerald-500 [&_svg]:size-5"><Icon d=TRENDING_UP /></span></p><p class="mt-2 text-sm text-muted-foreground">"Rounds raised"</p></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn projects() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="text-center text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"Featured projects"</h2>
                <div class="mt-12 grid gap-6 @3xl:grid-cols-2">
                    <article>
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))" role="img" aria-label="Brightside templates"><span class="text-3xl font-semibold tracking-tight">"Brightside templates"</span></div>
                        <div class="mt-4 flex flex-wrap items-center gap-2 text-xs"><span class="rounded-full border border-border px-3 py-1">"MVP development"</span><span class="rounded-full border border-border px-3 py-1">"Design"</span><span class="rounded-full bg-primary px-3 py-1 text-primary-foreground">"2026"</span></div>
                    </article>
                    <article>
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))" role="img" aria-label="Tidewater cards"><span class="text-3xl font-semibold tracking-tight">"Tidewater cards"</span></div>
                        <div class="mt-4 flex flex-wrap items-center gap-2 text-xs"><span class="rounded-full border border-border px-3 py-1">"MVP development"</span><span class="rounded-full border border-border px-3 py-1">"Mobile"</span><span class="rounded-full bg-primary px-3 py-1 text-primary-foreground">"2025"</span></div>
                    </article>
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
                <div class="grid gap-6 @3xl:grid-cols-2 @3xl:items-end">
                    <h2 class="text-5xl @3xl:text-6xl font-semibold uppercase leading-[0.95] tracking-tight">"Our services"</h2>
                    <p class="max-w-md text-pretty text-muted-foreground">"We turn ideas into products people pay for, from the first workshop to the launch and the month after."</p>
                </div>
                <div class="mt-12 grid gap-4">
                    <article class="grid items-center gap-8 rounded-3xl border border-border bg-card p-8 @3xl:grid-cols-[1.4fr_1fr]">
                        <div>
                            <h3 class="text-4xl @3xl:text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"01. Scoping"</h3>
                            <p class="mt-4 max-w-lg text-pretty text-muted-foreground">"We start with your market, your first users and the one problem worth solving, and leave with a roadmap that fits six weeks."</p>
                            <div class="mt-6"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
                        </div>
                        <div class="mx-auto size-40 rounded-full blur-[1px] @3xl:size-52" style="background:radial-gradient(circle at 35% 30%, white, transparent 30%), linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 80%, transparent), color-mix(in oklab, var(--chart-3) 70%, transparent))" role="img" aria-label="Scoping"></div>
                    </article>
                    <article class="grid items-center gap-8 rounded-3xl border border-border bg-card p-8 @3xl:grid-cols-[1.4fr_1fr]">
                        <div>
                            <h3 class="text-4xl @3xl:text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"02. Interface design"</h3>
                            <p class="mt-4 max-w-lg text-pretty text-muted-foreground">"Flows and screens tested with real people before a line of code, so the build starts with answers, not guesses."</p>
                            <div class="mt-6"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
                        </div>
                        <div class="mx-auto size-40 rounded-full blur-[1px] @3xl:size-52" style="background:radial-gradient(circle at 35% 30%, white, transparent 30%), linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 80%, transparent), color-mix(in oklab, var(--chart-2) 70%, transparent))" role="img" aria-label="Interface design"></div>
                    </article>
                    <article class="grid items-center gap-8 rounded-3xl border border-border bg-card p-8 @3xl:grid-cols-[1.4fr_1fr]">
                        <div>
                            <h3 class="text-4xl @3xl:text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"03. Engineering"</h3>
                            <p class="mt-4 max-w-lg text-pretty text-muted-foreground">"Web and mobile apps on a stack you can hire for, with tests, analytics and a deploy button from day one."</p>
                            <div class="mt-6"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
                        </div>
                        <div class="mx-auto size-40 rounded-full blur-[1px] @3xl:size-52" style="background:radial-gradient(circle at 35% 30%, white, transparent 30%), linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 80%, transparent), color-mix(in oklab, var(--chart-5) 70%, transparent))" role="img" aria-label="Engineering"></div>
                    </article>
                    <article class="grid items-center gap-8 rounded-3xl border border-border bg-card p-8 @3xl:grid-cols-[1.4fr_1fr]">
                        <div>
                            <h3 class="text-4xl @3xl:text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"04. After launch"</h3>
                            <p class="mt-4 max-w-lg text-pretty text-muted-foreground">"After launch we watch the numbers with you and ship the changes that move them."</p>
                            <div class="mt-6"><Button variant=Variant::Outline size=Size::Sm class="rounded-full">"Build your first MVP"<Icon d=ARROW_RIGHT /></Button></div>
                        </div>
                        <div class="mx-auto size-40 rounded-full blur-[1px] @3xl:size-52" style="background:radial-gradient(circle at 35% 30%, white, transparent 30%), linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 80%, transparent), color-mix(in oklab, var(--chart-1) 70%, transparent))" role="img" aria-label="After launch"></div>
                    </article>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn process() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto max-w-2xl text-center"><h2 class="text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"From idea to launch"</h2><p class="mt-3 text-muted-foreground">"Four steps, done in order, with a decision at the end of each."</p></div>
                <ol class="relative mt-14 grid gap-12 before:absolute before:inset-y-0 before:left-3 before:w-px before:bg-border @3xl:before:left-1/2">
                    <li class="relative grid pl-10 @3xl:grid-cols-2 @3xl:pl-0">
                        <span class="absolute left-1.5 top-1 size-3 rounded-full bg-foreground @3xl:left-1/2 @3xl:-ml-1.5"></span>
                        <div class="@3xl:pr-16 @3xl:text-right">
                            <Badge variant=BadgeVariant::Secondary>"Step 01"</Badge>
                            <h3 class="mt-3 text-3xl font-semibold tracking-tight">"Find the core"</h3>
                            <p class="mt-2 text-pretty text-muted-foreground">"We look hard at the idea, agree on the core features and plan the fastest honest path to users."</p>
                        </div>
                    </li>
                    <li class="relative grid pl-10 @3xl:grid-cols-2 @3xl:pl-0">
                        <span class="absolute left-1.5 top-1 size-3 rounded-full bg-foreground @3xl:left-1/2 @3xl:-ml-1.5"></span>
                        <div class="@3xl:col-start-2 @3xl:pl-16">
                            <Badge variant=BadgeVariant::Secondary>"Step 02"</Badge>
                            <h3 class="mt-3 text-3xl font-semibold tracking-tight">"Make it clickable"</h3>
                            <p class="mt-2 text-pretty text-muted-foreground">"A clickable prototype by the end of week two, tested with five people from your market."</p>
                        </div>
                    </li>
                    <li class="relative grid pl-10 @3xl:grid-cols-2 @3xl:pl-0">
                        <span class="absolute left-1.5 top-1 size-3 rounded-full bg-foreground @3xl:left-1/2 @3xl:-ml-1.5"></span>
                        <div class="@3xl:pr-16 @3xl:text-right">
                            <Badge variant=BadgeVariant::Secondary>"Step 03"</Badge>
                            <h3 class="mt-3 text-3xl font-semibold tracking-tight">"Ship every week"</h3>
                            <p class="mt-2 text-pretty text-muted-foreground">"Weekly releases you can use, with a call every Friday to decide what comes next."</p>
                        </div>
                    </li>
                    <li class="relative grid pl-10 @3xl:grid-cols-2 @3xl:pl-0">
                        <span class="absolute left-1.5 top-1 size-3 rounded-full bg-foreground @3xl:left-1/2 @3xl:-ml-1.5"></span>
                        <div class="@3xl:col-start-2 @3xl:pl-16">
                            <Badge variant=BadgeVariant::Secondary>"Step 04"</Badge>
                            <h3 class="mt-3 text-3xl font-semibold tracking-tight">"Go live"</h3>
                            <p class="mt-2 text-pretty text-muted-foreground">"We ship together, set up the numbers that matter and plan the first month after launch."</p>
                        </div>
                    </li>
                </ol>
            </div>
        </section>
    }
    .into_any()
}

fn pricing() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto max-w-2xl text-center"><h2 class="text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"One price, agreed up front"</h2><p class="mt-3 text-muted-foreground">"Design, development or both: one price, agreed before we start."</p></div>
                <div class="mx-auto mt-12 grid max-w-4xl gap-4 @3xl:grid-cols-2">
                    <div class="flex flex-col rounded-3xl border bg-card p-8 border-border">
                        <h3 class="text-2xl font-semibold uppercase leading-[0.95] tracking-tight ">"Screens only"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"For founders with developers who need polished, tested screens fast."</p>
                        <p class="mt-6 text-4xl font-semibold tracking-tight">"$14,000"</p>
                        <div class="mt-6 flex-1"><ul class="grid gap-2 text-sm">
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A project lead"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"One senior designer"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Two rounds of revisions"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Support for 30 days"</span></li>
                </ul></div>
                        <div class="mt-8"><Button variant=Variant::Outline class="w-full rounded-full">"Book a call"</Button></div>
                    </div>
                    <div class="flex flex-col rounded-3xl border bg-card p-8 border-primary">
                        <h3 class="text-2xl font-semibold uppercase leading-[0.95] tracking-tight text-primary">"The full build"</h3>
                        <p class="mt-2 text-pretty text-sm text-muted-foreground">"Design and development, with a launch at the end of week six."</p>
                        <p class="mt-6 text-4xl font-semibold tracking-tight">"$48,000"</p>
                        <div class="mt-6 flex-1"><ul class="grid gap-2 text-sm">
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A guaranteed six-week launch"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"A project lead"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Two senior engineers"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"One senior designer"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Testing and QA"</span></li>
                    <li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CHECK /></span><span>"Support for 90 days"</span></li>
                </ul></div>
                        <div class="mt-8"><Button class="w-full rounded-full">"Book a call"</Button></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn reviews() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("Studio IX shipped our MVP in six weeks, on budget, and answered every message the same day. Investors saw a real product, not slides.", "Chris Obi", "CEO, Brightside", "CO"),
        ("They cut our feature list in half and the half they built is exactly what users wanted.", "Hana Ito", "Founder, Tidewater", "HI"),
        ("Clear plan, weekly releases and no surprises on the invoice. We are back for version two.", "Marco Silva", "CTO, Fathom", "MS"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="text-center"><h2 class="text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"Founders on us"</h2><p class="mt-2 text-muted-foreground">"Founders on working with us, in their own words."</p></div>
                {move || {
                    let (quote, who, role, initials) = quotes[at.get()];
                    view! {
                        <figure class="mt-12 grid gap-8 @3xl:grid-cols-[1fr_1.6fr]">
                            <div class="flex aspect-[4/5] items-end rounded-3xl p-4 text-4xl font-semibold text-white" style="background:linear-gradient(160deg, oklch(0.55 0 0), oklch(0.2 0 0))" role="img" aria-label="A portrait of the person quoted">{initials}</div>
                            <div>
                                <figcaption><span class="block text-xl font-semibold uppercase">{who}</span><span class="block text-sm text-muted-foreground">{role}</span></figcaption>
                                <span class="mt-6 block text-6xl leading-none text-primary" aria-hidden="true">"“"</span>
                                <blockquote class="text-pretty text-3xl font-semibold uppercase leading-[0.95] tracking-tight @3xl:text-4xl">{quote}</blockquote>
                                <div class="mt-8 flex gap-2">
                                    <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Previous review" on:click=move |_| at.update(|n| *n = (*n + 2) % 3)><Icon d=ARROW_LEFT /></button>
                                    <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Next review" on:click=move |_| at.update(|n| *n = (*n + 1) % 3)><Icon d=ARROW_RIGHT /></button>
                                </div>
                            </div>
                        </figure>
                    }
                }}
            </div>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-3xl">
                <div class="text-center"><h2 class="text-5xl font-semibold uppercase leading-[0.95] tracking-tight">"Before you ask"</h2><p class="mt-2 text-muted-foreground">"What founders ask us most."</p></div>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"How does a project run?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Six weeks in four steps: discovery, design, build and launch, with a demo every Friday."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"What do you build with?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Whatever your team can hire for: usually a TypeScript or Rust web app, a native or cross-platform mobile app, and a managed database."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"What do you need from us?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"An hour for the kick-off, a person who can make decisions, and access to any data or accounts the product needs."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"What happens after launch?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. Every plan includes support, and many founders keep us on for growth work."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"Could the price change?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"No. The price covers the work. Hosting and third-party services are billed to you at cost."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"When does the clock start?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"On the Monday after the kick-off, once the scope is signed."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q6">
                            <AccordionTrigger>"What is the first step?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Book a call. We will tell you honestly whether six weeks is enough for what you want."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn estimate() -> AnyView {
    let kinds = [("Web app", MONITOR), ("Mobile app", PHONE), ("AI product", SPARKLES), ("Not sure yet", CIRCLE_HELP)];
    let budgets = ["Under $25k", "$25k to $50k", "More than $50k"];
    let (step, kind, budget) = (RwSignal::new(0u8), RwSignal::new(""), RwSignal::new(""));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-10 rounded-3xl bg-primary p-8 text-primary-foreground @3xl:grid-cols-2 @3xl:p-12">
                    <div class="flex flex-col justify-between gap-10">
                        <h2 class="text-5xl @3xl:text-6xl font-semibold uppercase leading-[0.95] tracking-tight">"Tell us what you want to build"</h2>
                        <p class="text-2xl font-medium tracking-tight">"hello@studioix.agency"</p>
                    </div>
                    <div class="rounded-2xl bg-background p-6 text-foreground">
                        <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">{move || if step.get() < 3 { format!("Step {} of 3", step.get() + 1) } else { "Done".to_string() }}</p>
                        {move || match step.get() {
                            0 => view! {
                                <h3 class="mt-3 text-xl font-semibold tracking-tight">"What are you building?"</h3>
                                <div class="mt-5 grid grid-cols-2 gap-3">
                                    {kinds.into_iter().map(|(name, glyph)| view! {
                                        <button type="button" class="flex cursor-pointer flex-col items-start gap-3 rounded-xl border border-border p-4 text-left hover:border-primary [&_svg]:size-5" on:click=move |_| { kind.set(name); step.set(1); }><Icon d=glyph /><span class="font-medium">{name}</span></button>
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            1 => view! {
                                <h3 class="mt-3 text-xl font-semibold tracking-tight">"What is the budget?"</h3>
                                <div class="mt-5 grid gap-3">
                                    {budgets.into_iter().map(|name| view! {
                                        <button type="button" class="cursor-pointer rounded-xl border border-border p-4 text-left font-medium hover:border-primary" on:click=move |_| { budget.set(name); step.set(2); }>{name}</button>
                                    }).collect_view()}
                                </div>
                                <Button variant=Variant::Ghost size=Size::Sm class="mt-4" on:click=move |_| step.set(0)>"Back"</Button>
                            }.into_any(),
                            2 => view! {
                                <h3 class="mt-3 text-xl font-semibold tracking-tight">"Where do we reach you?"</h3>
                                <p class="mt-1 text-sm text-muted-foreground">{move || format!("{}, {}.", kind.get(), budget.get().to_lowercase())}</p>
                                <form class="mt-5 grid gap-3" on:submit=move |ev| { ev.prevent_default(); step.set(3); }>
                                    <Input attr:r#type="email" attr:required=true attr:aria-label="Work email" attr:placeholder="you@startup.com" />
                                    <div class="flex gap-2"><Button variant=Variant::Ghost on:click=move |_| step.set(1)>"Back"</Button><Button attr:r#type="submit" class="flex-1">"Send"</Button></div>
                                </form>
                            }.into_any(),
                            _ => view! {
                                <h3 class="mt-3 text-xl font-semibold tracking-tight">"Thanks. Talk soon."</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"A partner reads every brief and replies within one working day with times for a call."</p>
                                <Button variant=Variant::Outline class="mt-6" on:click=move |_| step.set(0)>"Start over"</Button>
                            }.into_any(),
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
                <div class="grid gap-10 @3xl:grid-cols-[1.2fr_2fr]">
                    <div>
                        <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md border border-border [&_svg]:size-4"><Icon d=COMPONENT /></span>"Studio IX"</span>
                        <h2 class="mt-6 text-4xl font-semibold uppercase leading-[0.95] tracking-tight">"Six weeks from now, it could be live"</h2>
                        <div class="mt-6"><Button variant=Variant::Outline class="rounded-full">"Book a call"<Icon d=ARROW_RIGHT /></Button></div>
                    </div>
                    <div class="grid grid-cols-2 gap-8 @2xl:grid-cols-3"><div><h3 class="text-sm font-medium uppercase">"Navigate"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Portfolio"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"How it works"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQs"</button></li></ul></div><div><h3 class="text-sm font-medium uppercase">"Legal"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Cookies"</button></li></ul></div><div><h3 class="text-sm font-medium uppercase">"Resources"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Company deck"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Free MVP guide"</button></li></ul></div></div>
                </div>
                <p class="mt-16 whitespace-nowrap text-[length:9cqw] font-semibold uppercase leading-none tracking-tight" aria-hidden="true">"studioix.agency"</p>
                <div class="mt-6 flex flex-wrap justify-between gap-3 border-t border-border py-6 text-sm text-muted-foreground"><p>"© 2026 Studio IX. All rights reserved."</p><p>"Lisbon, 14:20"</p></div>
            </div>
        </footer>
    }
    .into_any()
}
// </studio-ix>
