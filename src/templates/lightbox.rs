//! Lightbox — Custom AI Solutions: a template, one long page. The page is `lightbox()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_DOWN, ARROW_RIGHT, ARROW_UP_RIGHT, GLOBE, MAIL, MENU, PACKAGE, RSS, SPARKLE, VIDEO, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "lightbox",
    title: "Lightbox",
    summary: "A site for an AI consultancy that builds custom systems: a bold hero, who they are, case studies, what they build, who trusts them, questions and a large footer.",
    examples: &[("lightbox", "Lightbox — Custom AI Solutions", "Custom AI Solutions", "A consultancy site: a hero over glowing rings, an about section with a photo strip and giant moving text, six case studies in a mosaic, four numbered services with their specialities, a logo grid, questions and a footer that invites a project.")],
    source: include_str!("lightbox.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "lightbox" => lightbox().into_any(),
        _ => ().into_any(),
    }
}

// <lightbox>
/// Lightbox — Custom AI Solutions.
pub fn lightbox() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.87 0.19 125);--primary-foreground:oklch(0.22 0.04 125);--ring:oklch(0.87 0.19 125)">
            {header()}
            {hero()}
            {about()}
            {work()}
            {services()}
            {clients()}
            {faq()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-6">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-lg border border-border [&_svg]:size-4"><Icon d=PACKAGE /></span>"Lightbox"</span>
                <div class="mx-auto hidden items-center gap-1 rounded-full border border-border bg-card px-2 py-1 @3xl:flex"><button type="button" class="cursor-pointer rounded-full px-3 py-1 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Services"</button><button type="button" class="cursor-pointer rounded-full px-3 py-1 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Projects"</button><button type="button" class="cursor-pointer rounded-full px-3 py-1 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"About"</button><button type="button" class="cursor-pointer rounded-full px-3 py-1 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Contact"</button><button type="button" class="cursor-pointer rounded-full px-3 py-1 text-sm text-muted-foreground hover:bg-muted hover:text-foreground">"Blog"</button></div>
                <button type="button" class="ml-auto flex size-10 cursor-pointer items-center justify-center rounded-full border border-border bg-card @3xl:ml-0 [&_svg]:size-4" aria-label="Menu" aria-expanded={move || menu.get().to_string()} on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Services"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Projects"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Contact"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-6 pb-12 pt-28">
            <div class="pointer-events-none absolute inset-x-[-15%] top-8 h-[75%] -rotate-12 rounded-[50%] border-[2.5rem] blur-[3px]" style="border-color:oklch(0.55 0.25 290 / 0.65)" aria-hidden="true"></div>
            <div class="pointer-events-none absolute inset-x-[-5%] top-20 h-[60%] rotate-6 rounded-[50%] border-[1.5rem] blur-[3px]" style="border-color:oklch(0.7 0.16 220 / 0.55)" aria-hidden="true"></div>
            <div class="relative mx-auto flex max-w-4xl flex-col items-center text-center">
                <h1 class="text-balance text-5xl font-medium tracking-tight @3xl:text-7xl">"AI built for the way your sector works"</h1>
                <p class="mt-5 text-pretty text-lg text-muted-foreground">"Custom systems for healthcare, law, finance and logistics, one careful build at a time."</p>
                <div class="mt-8"><Button size=Size::Lg class="rounded-full">"Start a project"</Button></div>
            </div>
            <p class="relative mt-24 flex items-center gap-3 text-sm text-muted-foreground"><span class="flex h-10 w-6 justify-center rounded-full border border-border pt-1.5 [&_svg]:size-3"><Icon d=ARROW_DOWN /></span>"Scroll to see more"</p>
        </section>
    }
    .into_any()
}

fn about() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden py-20">
            <div class="mx-auto flex max-w-6xl flex-wrap items-end justify-between gap-6 px-6">
                <h2 class="text-5xl font-medium leading-none tracking-tight @3xl:text-6xl">"Meet"<br /><span class="text-[oklch(0.55_0.16_128)] dark:text-primary">"Lightbox"</span></h2>
                <Button class="rounded-full">"Learn more"<Icon d=ARROW_UP_RIGHT /></Button>
            </div>
            <div class="mt-12 flex snap-x gap-4 overflow-x-auto px-6 pb-2"><div class="aspect-[16/10] w-[80%] shrink-0 snap-start rounded-3xl @3xl:w-[60%]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))" role="img" aria-label="The team at work"></div><div class="aspect-[16/10] w-[80%] shrink-0 snap-start rounded-3xl @3xl:w-[60%]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))" role="img" aria-label="A planning session"></div><div class="aspect-[16/10] w-[80%] shrink-0 snap-start rounded-3xl @3xl:w-[60%]" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))" role="img" aria-label="The studio in Lisbon"></div></div>
            <div class="mx-auto mt-16 grid max-w-6xl gap-6 border-t border-border px-6 pt-10 @3xl:grid-cols-[1fr_1.4fr]">
                <p class="flex items-center gap-2 text-xs font-medium uppercase tracking-wider"><span class="size-1.5 rounded-full bg-foreground"></span>"Who we are"</p>
                <div class="grid gap-4 text-pretty text-lg">
                    <p>"Lightbox is a software studio that builds AI systems around a company's own data and rules, not the other way round."</p>
                    <p class="text-muted-foreground">"We design, train and ship chat assistants, analytics and models that fit one business, and stay to keep them right."</p>
                    <p class="text-muted-foreground">"Our clients work in healthcare, law, banking and logistics, where a wrong answer costs more than a slow one."</p>
                </div>
            </div>
            <Marquee label="Lightbox" speed=50.0 class="mt-16">
                <MarqueeContent>
                    <MarqueeItem><span class="whitespace-nowrap pr-12 text-8xl font-medium tracking-tight @3xl:text-9xl">"Custom AI for every sector"</span></MarqueeItem><MarqueeItem><span class="whitespace-nowrap pr-12 text-8xl font-medium tracking-tight @3xl:text-9xl">"Custom AI for every sector"</span></MarqueeItem>
                </MarqueeContent>
            </Marquee>
        </section>
    }
    .into_any()
}

fn work() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-wrap items-end justify-between gap-6">
                    <div>
                        <h2 class="text-5xl font-medium leading-none tracking-tight @3xl:text-6xl">"Selected"<br />"projects"</h2>
                        <p class="mt-4 flex items-center gap-2 text-sm text-muted-foreground"><span class="size-1.5 rounded-full bg-foreground"></span>"A few projects we can talk about"</p>
                    </div>
                    <Button variant=Variant::Outline class="rounded-full">"How we work"<Icon d=ARROW_UP_RIGHT /></Button>
                </div>
                <div class="mt-12 grid gap-x-6 gap-y-10 @3xl:grid-cols-5">
                    <article class="@3xl:col-span-3">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))" role="img" aria-label="Analytica"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"Analytica"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"Sales forecasts a sales team actually trusts, with the reasons beside each number."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2026"</p>
                    </article>
                    <article class="@3xl:col-span-2">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))" role="img" aria-label="Minto"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"Minto"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"A résumé builder that drafts from a voice note and fits each job."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2025"</p>
                    </article>
                    <article class="@3xl:col-span-2">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))" role="img" aria-label="Concured"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"Concured"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"Content plans written from what a company's buyers search for."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2025"</p>
                    </article>
                    <article class="@3xl:col-span-3">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))" role="img" aria-label="SmartyPal"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"SmartyPal"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"A study app that turns any chapter into a quiz and a podcast."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2025"</p>
                    </article>
                    <article class="@3xl:col-span-3">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))" role="img" aria-label="Truckie"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"Truckie"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"Route planning that cut empty miles by a fifth for a regional fleet."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2024"</p>
                    </article>
                    <article class="@3xl:col-span-2">
                        <div class="aspect-[16/10] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))" role="img" aria-label="GeniusFusion"></div>
                        <h3 class="mt-4 text-2xl font-medium tracking-tight">"GeniusFusion"</h3>
                        <p class="mt-1 text-pretty text-muted-foreground">"One search box across a law firm's forty years of documents."</p>
                        <p class="mt-1 text-sm text-muted-foreground">"2024"</p>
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
                <h2 class="max-w-3xl text-balance text-4xl font-medium tracking-tight @3xl:text-6xl">"Engineers who know AI, for problems that do not fit a "<span class="text-[oklch(0.55_0.16_128)] dark:text-primary">"template"</span></h2>
                <div class="mt-10 grid gap-6 @3xl:grid-cols-[1fr_3fr]">
                    <p class="text-sm text-muted-foreground">"Since"<br />"2019"</p>
                    <p class="max-w-3xl text-pretty">"Every company's data, rules and risks are different, so every system we build starts from yours. The same engineers carry it from the first workshop to the day it runs on its own."</p>
                </div>
                <ul class="mt-16 divide-y divide-border border-y border-border">
                    <li class="grid gap-4 py-8 @3xl:grid-cols-[6rem_1fr_auto] @3xl:items-center">
                        <span class="font-mono text-sm text-muted-foreground">"(01)"</span>
                        <div>
                            <h3 class="text-4xl font-medium tracking-tight @3xl:text-5xl">"Applied machine learning"</h3>
                            <p class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 text-muted-foreground">"Forecasts"<span class="size-1 rounded-full bg-muted-foreground"></span>"Recommendations"<span class="size-1 rounded-full bg-muted-foreground"></span>"Image recognition"</p>
                        </div>
                        <span class="hidden text-muted-foreground @3xl:flex [&_svg]:size-6"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                    <li class="grid gap-4 py-8 @3xl:grid-cols-[6rem_1fr_auto] @3xl:items-center">
                        <span class="font-mono text-sm text-muted-foreground">"(02)"</span>
                        <div>
                            <h3 class="text-4xl font-medium tracking-tight @3xl:text-5xl">"Assistants and chatbots"</h3>
                            <p class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 text-muted-foreground">"Support"<span class="size-1 rounded-full bg-muted-foreground"></span>"Internal knowledge"<span class="size-1 rounded-full bg-muted-foreground"></span>"Voice"</p>
                        </div>
                        <span class="hidden text-muted-foreground @3xl:flex [&_svg]:size-6"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                    <li class="grid gap-4 py-8 @3xl:grid-cols-[6rem_1fr_auto] @3xl:items-center">
                        <span class="font-mono text-sm text-muted-foreground">"(03)"</span>
                        <div>
                            <h3 class="text-4xl font-medium tracking-tight @3xl:text-5xl">"Analytics with AI"</h3>
                            <p class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 text-muted-foreground">"Anomaly alerts"<span class="size-1 rounded-full bg-muted-foreground"></span>"Questions in plain words"<span class="size-1 rounded-full bg-muted-foreground"></span>"Dashboards"</p>
                        </div>
                        <span class="hidden text-muted-foreground @3xl:flex [&_svg]:size-6"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                    <li class="grid gap-4 py-8 @3xl:grid-cols-[6rem_1fr_auto] @3xl:items-center">
                        <span class="font-mono text-sm text-muted-foreground">"(04)"</span>
                        <div>
                            <h3 class="text-4xl font-medium tracking-tight @3xl:text-5xl">"Systems built to order"</h3>
                            <p class="mt-3 flex flex-wrap items-center gap-x-4 gap-y-1 text-muted-foreground">"Workshops"<span class="size-1 rounded-full bg-muted-foreground"></span>"Models trained on your data"<span class="size-1 rounded-full bg-muted-foreground"></span>"Hooked into your tools"</p>
                        </div>
                        <span class="hidden text-muted-foreground @3xl:flex [&_svg]:size-6"><Icon d=ARROW_UP_RIGHT /></span>
                    </li>
                </ul>
            </div>
        </section>
    }
    .into_any()
}

fn clients() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-6 @3xl:grid-cols-2 @3xl:items-end">
                    <h2 class="text-4xl font-medium leading-tight tracking-tight @3xl:text-5xl">"Who we"<br />"work with"</h2>
                    <p class="max-w-sm text-pretty text-muted-foreground">"We are proud to be the AI partner for companies that hold themselves to a high bar."</p>
                </div>
                <div class="mt-14 grid grid-cols-2 items-center gap-x-8 gap-y-12 @2xl:grid-cols-3 @4xl:grid-cols-5"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-4xl">
                <div class="flex items-center justify-between">
                    <h2 class="text-5xl font-medium tracking-tight">"FAQs"</h2>
                    <span class="flex text-muted-foreground [&_svg]:size-8"><Icon d=SPARKLE /></span>
                </div>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"What makes you different?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"We only build custom systems, with engineers who have shipped AI in regulated industries for years."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"What does working with you look like?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"A two-week discovery, a fixed plan and price, then fortnightly releases you can try."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"What does a first project look like?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Usually one workflow, such as answering a type of question or forecasting one number, done well before we widen it."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"How long does it take?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Most first versions are in use within ten weeks."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"Which models and tools do you use?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Whatever fits your data and your rules, including models that run on your own servers."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"Can we stop part way?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. Each phase ends with something you own and can use, whether or not we continue."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full border-t border-border bg-background px-6 pb-8 pt-16 text-foreground">
            <div class="mx-auto max-w-6xl">
                <p class="flex items-center gap-2 text-sm text-muted-foreground"><span class="size-1.5 rounded-full bg-foreground"></span>"Send us your problem, and we will tell you honestly whether AI can solve it"</p>
                <button type="button" class="mt-6 flex cursor-pointer items-center gap-4 text-5xl font-medium tracking-tight hover:underline @3xl:text-7xl [&_svg]:size-10">"Tell us your problem"<Icon d=ARROW_RIGHT /></button>
                <div class="mt-16 grid grid-cols-2 gap-8 @3xl:grid-cols-[1fr_1fr_1fr_2fr]"><div><h3 class="text-sm font-medium">"Pages"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Home"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li></ul></div><div><h3 class="text-sm font-medium">"Services"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Machine learning"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Assistants"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Analytics"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Custom systems"</button></li></ul></div><div><h3 class="text-sm font-medium">"Other"</h3><ul class="mt-3 grid gap-2"><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Clients"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Partners"</button></li><li><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Careers"</button></li></ul></div>
                    <div class="col-span-2 @3xl:col-span-1"><h3 class="text-sm font-medium">"Get in touch"</h3><dl class="mt-3 grid grid-cols-[auto_1fr] gap-x-6 gap-y-2 text-sm"><dt class="text-muted-foreground">"Email"</dt><dd>"hello@lightbox.studio"</dd><dt class="text-muted-foreground">"Phone"</dt><dd>"+44 20 0000 0000"</dd><dt class="text-muted-foreground">"Office"</dt><dd>"London and Lisbon"</dd></dl></div>
                </div>
                <div class="mt-14 flex flex-wrap items-center justify-between gap-4 border-t border-border pt-6 text-sm text-muted-foreground">
                    <p>"© 2026 Lightbox Ltd."</p>
                    <div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></div>
                    <div class="flex gap-2"><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Email"><Icon d=MAIL /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Videos"><Icon d=VIDEO /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Newsletter"><Icon d=RSS /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Website"><Icon d=GLOBE /></button></div>
                </div>
            </div>
        </footer>
    }
    .into_any()
}
// </lightbox>
