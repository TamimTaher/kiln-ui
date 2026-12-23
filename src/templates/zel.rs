//! Zel Designs — Freelance Designer: a template, one long page. The page is `zel()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_LEFT, ARROW_RIGHT, ARROW_UP_RIGHT, COPY, MAIL, MENU, X};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "zel",
    title: "Zel Designs",
    summary: "A portfolio for a freelance product designer in fintech: a large title over her name, two lines about her, a table of projects that open into case studies, clients' words on a dark band and a large way to get in touch.",
    examples: &[("zel", "Zel Designs — Freelance Designer", "Freelance Designer", "A designer's portfolio: pill links and a copy-email button, a title over a huge name, two numbered statements, a project table whose rows open into short case studies, a testimonial band with stacked portraits, and a footer with links and an email to copy.")],
    source: include_str!("zel.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "zel" => zel().into_any(),
        _ => ().into_any(),
    }
}

// <zel>
/// Zel Designs — Freelance Designer.
pub fn zel() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:var(--foreground);--primary-foreground:var(--background);--ring:var(--foreground)">
            {header()}
            {hero()}
            {about()}
            {projects()}
            {testimonials()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let (menu, copied) = (RwSignal::new(false), RwSignal::new(false));
    view! {
        <header data-block="" class="bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-4">
                <span class="flex size-8 items-center justify-center rounded-lg bg-foreground text-sm font-bold text-background">"Z"</span>
                <div class="hidden flex-1 items-center gap-2 @3xl:flex"><button type="button" class="flex cursor-pointer items-center gap-2 rounded-full bg-muted px-3 py-1 text-xs hover:bg-accent"><span class="size-1.5 rounded-full bg-foreground"></span>"About"</button><button type="button" class="flex cursor-pointer items-center gap-2 rounded-full bg-muted px-3 py-1 text-xs hover:bg-accent"><span class="size-1.5 rounded-full bg-foreground"></span>"Projects"</button><button type="button" class="flex cursor-pointer items-center gap-2 rounded-full bg-muted px-3 py-1 text-xs hover:bg-accent"><span class="size-1.5 rounded-full bg-foreground"></span>"Testimonials"</button><button type="button" class="flex cursor-pointer items-center gap-2 rounded-full bg-muted px-3 py-1 text-xs hover:bg-accent"><span class="size-1.5 rounded-full bg-foreground"></span>"Contact"</button></div>
                <button type="button" class="ml-auto flex cursor-pointer items-center gap-2 rounded-full bg-muted px-3 py-1.5 text-xs [&_svg]:size-3.5" on:click=move |_| copied.set(true)><Icon d=COPY />{move || if copied.get() { "Copied" } else { "Copy email" }}</button>
                <Button variant=Variant::Ghost size=Size::IconSm class="@3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Projects"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Testimonials"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Contact"</button>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden pt-24">
            <div class="mx-auto max-w-6xl px-6">
                <h1 class="text-balance text-5xl font-medium leading-[1.05] tracking-tight @3xl:text-7xl">"Product designer for money apps"</h1>
                <p class="mt-4 text-muted-foreground">"Finance apps that people trust on sight."</p>
            </div>
            <p class="mt-20 whitespace-nowrap px-2 text-[length:15cqw] font-medium leading-none tracking-tighter text-muted-foreground/40" aria-hidden="true">"Zel Amari"</p>
        </section>
    }
    .into_any()
}

fn about() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <p class="text-sm font-medium">"About me"</p>
                <div class="mt-10 grid max-w-3xl gap-10 @3xl:ml-[20%]">
                    <p class="flex items-end gap-4 text-pretty text-2xl leading-snug @3xl:text-3xl"><span class="shrink-0 pb-1.5 font-mono text-xs text-muted-foreground">"01"</span><span>"People make decisions about their money on the screens I draw, so each one is tested with real users before it ships."</span></p>
                    <p class="flex items-end gap-4 text-pretty text-2xl leading-snug @3xl:text-3xl"><span class="shrink-0 pb-1.5 font-mono text-xs text-muted-foreground">"02"</span><span>"Nothing goes on a screen unless I can say why it is there."</span></p>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn projects() -> AnyView {
    let open = RwSignal::new(None::<usize>);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="hidden grid-cols-[2fr_2fr_1fr_auto] gap-4 border-b border-border pb-3 text-sm text-muted-foreground @3xl:grid">
                    <span>"Project"</span><span>"Service"</span><span>"Duration"</span><span class="w-12 text-right">"Year"</span>
                </div>
                <ul class="divide-y divide-border border-b border-border">
                    <li>
                        <button type="button" class="grid w-full cursor-pointer grid-cols-[1fr_auto] gap-x-4 gap-y-1 py-5 text-left hover:bg-muted/50 @3xl:grid-cols-[2fr_2fr_1fr_auto]" aria-expanded={move || (open.get() == Some(0)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(0) { None } else { Some(0) })>
                            <span class="font-semibold">"Halcyon Pay"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"Design"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"3 weeks"</span>
                            <span class="w-12 text-right">"2026"</span>
                        </button>
                        <div class="grid gap-6 pb-8 @3xl:grid-cols-[1fr_1.5fr]" class:hidden={move || open.get() != Some(0)}>
                            <div class="aspect-video rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 50%, transparent), color-mix(in oklab, var(--chart-3) 40%, transparent))" role="img" aria-label="A checkout that fits on one screen"></div>
                            <div>
                                <h3 class="text-xl font-semibold tracking-tight">"A checkout that fits on one screen"</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"Card, wallet and bank transfer on one page, with the total always in view. Abandoned checkouts fell by a fifth in the first month."</p>
                            </div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="grid w-full cursor-pointer grid-cols-[1fr_auto] gap-x-4 gap-y-1 py-5 text-left hover:bg-muted/50 @3xl:grid-cols-[2fr_2fr_1fr_auto]" aria-expanded={move || (open.get() == Some(1)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(1) { None } else { Some(1) })>
                            <span class="font-semibold">"Quanta Ledger"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"Design"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"2 weeks"</span>
                            <span class="w-12 text-right">"2026"</span>
                        </button>
                        <div class="grid gap-6 pb-8 @3xl:grid-cols-[1fr_1.5fr]" class:hidden={move || open.get() != Some(1)}>
                            <div class="aspect-video rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 50%, transparent), color-mix(in oklab, var(--chart-4) 40%, transparent))" role="img" aria-label="Month-end without the spreadsheet"></div>
                            <div>
                                <h3 class="text-xl font-semibold tracking-tight">"Month-end without the spreadsheet"</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"A close dashboard for finance teams: what is matched, what is missing and who to ask, in that order."</p>
                            </div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="grid w-full cursor-pointer grid-cols-[1fr_auto] gap-x-4 gap-y-1 py-5 text-left hover:bg-muted/50 @3xl:grid-cols-[2fr_2fr_1fr_auto]" aria-expanded={move || (open.get() == Some(2)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(2) { None } else { Some(2) })>
                            <span class="font-semibold">"Northline Banking"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"Design, branding"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"4 weeks"</span>
                            <span class="w-12 text-right">"2025"</span>
                        </button>
                        <div class="grid gap-6 pb-8 @3xl:grid-cols-[1fr_1.5fr]" class:hidden={move || open.get() != Some(2)}>
                            <div class="aspect-video rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 50%, transparent), color-mix(in oklab, var(--chart-5) 40%, transparent))" role="img" aria-label="A bank app for people who hate bank apps"></div>
                            <div>
                                <h3 class="text-xl font-semibold tracking-tight">"A bank app for people who hate bank apps"</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"Plain words, one action per screen and a balance that never hides. App store rating went from 3.1 to 4.6."</p>
                            </div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="grid w-full cursor-pointer grid-cols-[1fr_auto] gap-x-4 gap-y-1 py-5 text-left hover:bg-muted/50 @3xl:grid-cols-[2fr_2fr_1fr_auto]" aria-expanded={move || (open.get() == Some(3)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(3) { None } else { Some(3) })>
                            <span class="font-semibold">"Kestrel Invest"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"Design, branding"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"10 weeks"</span>
                            <span class="w-12 text-right">"2025"</span>
                        </button>
                        <div class="grid gap-6 pb-8 @3xl:grid-cols-[1fr_1.5fr]" class:hidden={move || open.get() != Some(3)}>
                            <div class="aspect-video rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 50%, transparent), color-mix(in oklab, var(--chart-1) 40%, transparent))" role="img" aria-label="Investing explained in the interface"></div>
                            <div>
                                <h3 class="text-xl font-semibold tracking-tight">"Investing explained in the interface"</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"Every number explains itself on tap. New investors finish onboarding twice as often."</p>
                            </div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="grid w-full cursor-pointer grid-cols-[1fr_auto] gap-x-4 gap-y-1 py-5 text-left hover:bg-muted/50 @3xl:grid-cols-[2fr_2fr_1fr_auto]" aria-expanded={move || (open.get() == Some(4)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(4) { None } else { Some(4) })>
                            <span class="font-semibold">"Meridian Cover"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"Design"</span>
                            <span class="text-muted-foreground @3xl:text-foreground">"8 weeks"</span>
                            <span class="w-12 text-right">"2024"</span>
                        </button>
                        <div class="grid gap-6 pb-8 @3xl:grid-cols-[1fr_1.5fr]" class:hidden={move || open.get() != Some(4)}>
                            <div class="aspect-video rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 50%, transparent), color-mix(in oklab, var(--chart-2) 40%, transparent))" role="img" aria-label="An insurance quote in ninety seconds"></div>
                            <div>
                                <h3 class="text-xl font-semibold tracking-tight">"An insurance quote in ninety seconds"</h3>
                                <p class="mt-2 text-pretty text-muted-foreground">"Twelve questions became five, with answers filled in from what we already knew."</p>
                            </div>
                        </div>
                    </li>
                </ul>
                <div class="mt-12 flex justify-center"><Button variant=Variant::Secondary size=Size::Sm class="rounded-full"><Icon d=ARROW_UP_RIGHT />"All projects"</Button></div>
            </div>
        </section>
    }
    .into_any()
}

fn testimonials() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("Zel took a dense finance product and made it feel obvious. She listened, pushed back where it mattered and handed over files the developers loved.", "Jonas Keller", "COO, Meridian", "JK"),
        ("Fast, clear and calm under deadlines. Our new onboarding is the first thing investors comment on.", "Priya Nair", "Head of Product, Kestrel", "PN"),
        ("The most useful designer I have worked with: every screen came with the reason it looked the way it did.", "Sam Okafor", "CTO, Quanta", "SO"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-foreground px-6 py-20 text-background">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid grid-cols-3 gap-4 text-sm">
                    <p class="font-medium">"Testimonials"</p>
                    <p class="opacity-70">"2022 – 2026"<br />"Designer for finance"<br />"Zel Amari"</p>
                    <p class="text-right font-mono opacity-70">"/03"</p>
                </div>
                <div class="mt-16 grid items-center gap-12 @3xl:grid-cols-2">
                    <div class="relative mx-auto aspect-square w-64 @3xl:w-80">
                        <div class="absolute inset-0 -rotate-6 rounded-3xl bg-background/15"></div>
                        <div class="absolute inset-0 rotate-3 rounded-3xl bg-background/25"></div>
                        {move || view! {
                            <div class="absolute inset-0 flex items-center justify-center rounded-3xl text-5xl font-semibold" style="background:radial-gradient(circle at 50% 35%, oklch(0.7 0 0), oklch(0.35 0 0) 70%)" role="img" aria-label="A portrait of the person quoted">{quotes[at.get()].3}</div>
                        }}
                    </div>
                    {move || {
                        let (quote, who, role, _) = quotes[at.get()];
                        view! {
                            <figure>
                                <figcaption><span class="block text-4xl font-medium tracking-tight">{who}</span><span class="mt-1 block text-sm opacity-70">{role}</span></figcaption>
                                <blockquote class="mt-8 text-pretty text-lg leading-relaxed">{quote}</blockquote>
                            </figure>
                        }
                    }}
                </div>
                <div class="mt-10 flex justify-end gap-2">
                    <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-background/30 hover:bg-background/10 [&_svg]:size-4" aria-label="Previous quote" on:click=move |_| at.update(|n| *n = (*n + 2) % 3)><Icon d=ARROW_LEFT /></button>
                    <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-background/30 hover:bg-background/10 [&_svg]:size-4" aria-label="Next quote" on:click=move |_| at.update(|n| *n = (*n + 1) % 3)><Icon d=ARROW_RIGHT /></button>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    let copied = RwSignal::new(false);
    view! {
        <footer data-block="" class="@container w-full bg-background px-6 pb-8 pt-24 text-foreground">
            <div class="mx-auto max-w-6xl">
                <div class="grid gap-12 @3xl:grid-cols-[1.4fr_1fr]">
                    <h2 class="text-balance text-5xl font-medium leading-[1.05] tracking-tight @3xl:text-7xl">"Got a product "<span class="inline-block h-[0.8em] w-[1.8em] rounded-full align-middle" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))" role="img" aria-label="A picture of Zel at work"></span>" that needs a designer?"</h2>
                    <div>
                        <div class="flex justify-between text-sm text-muted-foreground"><span>"Elsewhere"</span><span class="font-mono">"/04"</span></div>
                        <div class="mt-3 grid grid-cols-2 gap-3 @2xl:grid-cols-4"><button type="button" class="cursor-pointer text-left text-sm hover:underline">"Portfolio"</button><button type="button" class="cursor-pointer text-left text-sm hover:underline">"Journal"</button><button type="button" class="cursor-pointer text-left text-sm hover:underline">"Messages"</button><button type="button" class="cursor-pointer text-left text-sm hover:underline">"Video"</button></div>
                    </div>
                </div>
                <div class="relative mt-16 flex items-center border-t border-border">
                    <button type="button" class="-mt-px flex size-20 -translate-y-1/2 cursor-pointer items-center justify-center rounded-full border border-border bg-background text-sm hover:bg-muted" on:click=move |_| copied.set(true)>{move || if copied.get() { "Copied" } else { "Copy" }}</button>
                    <span class="ml-auto flex items-center gap-2 text-lg [&_svg]:size-5"><Icon d=MAIL />"hello@zeldesigns.studio"</span>
                </div>
                <div class="mt-6 flex justify-between border-t border-border pt-6 text-sm text-muted-foreground"><p>"© 2026"</p><p>"All rights reserved"</p></div>
            </div>
        </footer>
    }
    .into_any()
}
// </zel>
