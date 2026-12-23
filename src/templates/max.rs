//! Max — Creative Developer: a template, one long page. The page is `max()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_DOWN, ARROW_LEFT, ARROW_RIGHT, CAMERA, CODE, GLOBE, MAIL, MENU, MESSAGE_CIRCLE, PLUS, X};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "max",
    title: "Max",
    summary: "A portfolio for a creative developer: a portrait under a very large name, services that open, the brands worked with, selected projects, work sliding past, clients' words and a large footer to get in touch.",
    examples: &[("max", "Max — Creative Developer", "Creative Developer", "A personal portfolio: a menu button, a portrait with the name set huge across it, three services that expand, a grid of brands, a statement and a list of projects, two rows of moving thumbnails, a testimonial carousel and a footer with contact circles.")],
    source: include_str!("max.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "max" => max().into_any(),
        _ => ().into_any(),
    }
}

// <max>
/// Max — Creative Developer.
pub fn max() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.88 0.18 118);--primary-foreground:oklch(0.22 0.04 118);--ring:oklch(0.88 0.18 118)">
            {header()}
            {hero()}
            {services()}
            {brands()}
            {projects()}
            {gallery()}
            {testimonials()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="relative z-20 bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center justify-between">
                <span class="text-sm font-semibold tracking-[0.3em]">"MAX"</span>
                <button type="button" class="flex cursor-pointer items-center gap-2 rounded-full border border-border bg-card px-4 py-1.5 text-xs font-medium uppercase tracking-wider [&_svg]:size-3.5" aria-expanded={move || menu.get().to_string()} on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                    "Menu"
                </button>
            </nav>
            <div class="absolute right-6 top-14 w-56 rounded-2xl border border-border bg-card p-2 shadow-lg" class:hidden=move || !menu.get()>
                <button type="button" class="block w-full cursor-pointer rounded-xl px-3 py-2 text-left text-lg hover:bg-muted">"Work"</button><button type="button" class="block w-full cursor-pointer rounded-xl px-3 py-2 text-left text-lg hover:bg-muted">"Services"</button><button type="button" class="block w-full cursor-pointer rounded-xl px-3 py-2 text-left text-lg hover:bg-muted">"About"</button><button type="button" class="block w-full cursor-pointer rounded-xl px-3 py-2 text-left text-lg hover:bg-muted">"Contact"</button>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden pb-16 pt-6">
            <div class="relative mx-auto max-w-6xl">
                <div class="mx-auto aspect-[3/4] w-64 rounded-t-full @3xl:w-96" style="background:radial-gradient(circle at 50% 32%, oklch(0.62 0 0), oklch(0.32 0 0) 45%, oklch(0.18 0 0) 75%)" role="img" aria-label="A portrait of Max"></div>
                <span class="absolute left-0 top-1/3 hidden items-center gap-3 rounded-full border border-border bg-card py-1.5 pl-4 pr-1.5 text-sm @3xl:flex">"Based in Porto"<span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=GLOBE /></span></span>
                <p class="absolute right-0 top-1/3 hidden max-w-48 text-lg leading-snug @3xl:block"><span class="mb-2 flex [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>"Independent designer who codes"</p>
            </div>
            <p class="relative -mt-[6cqw] whitespace-nowrap text-center text-[length:16cqw] font-medium leading-none tracking-tighter" aria-label="Max Ortega">"Max Ortega"</p>
            <div class="mt-6 flex justify-center"><span class="flex items-center gap-2 rounded-full bg-primary px-4 py-1.5 text-sm font-medium text-primary-foreground"><span class="size-2 rounded-full bg-primary-foreground"></span>"Booking projects from August"</span></div>
        </section>
    }
    .into_any()
}

fn services() -> AnyView {
    let open = RwSignal::new(Some(0usize));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-24">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-6 @3xl:grid-cols-[2fr_1fr] @3xl:items-end">
                    <h2 class="text-balance text-5xl font-medium tracking-tight @3xl:text-7xl">"What I do"</h2>
                    <p class="max-w-56 text-pretty text-muted-foreground">"Careful design and solid code, so your idea looks right and works on every screen."</p>
                </div>
                <p class="mt-16 text-xs font-medium uppercase tracking-widest text-muted-foreground">"What I can do"</p>
                <ul class="mt-4 divide-y divide-border border-y border-border">
                    <li>
                        <button type="button" class="flex w-full cursor-pointer items-center justify-between gap-6 py-6 text-left" aria-expanded={move || (open.get() == Some(0)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(0) { None } else { Some(0) })>
                            <span class="text-3xl font-medium tracking-tight @3xl:text-5xl">"Web design"</span>
                            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground transition-transform [&_svg]:size-5" class:rotate-45={move || open.get() == Some(0)}><Icon d=PLUS /></span>
                        </button>
                        <div class="grid gap-4 pb-8 @3xl:grid-cols-[2fr_1fr]" class:hidden={move || open.get() != Some(0)}>
                            <p class="max-w-xl text-pretty text-lg text-muted-foreground">"Sites with a point of view: type, layout and motion designed together, then tested on real screens."</p>
                            <div class="flex flex-wrap content-start gap-2"><Badge variant=BadgeVariant::Outline>"Art direction"</Badge><Badge variant=BadgeVariant::Outline>"Interaction"</Badge><Badge variant=BadgeVariant::Outline>"Design systems"</Badge></div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="flex w-full cursor-pointer items-center justify-between gap-6 py-6 text-left" aria-expanded={move || (open.get() == Some(1)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(1) { None } else { Some(1) })>
                            <span class="text-3xl font-medium tracking-tight @3xl:text-5xl">"Web development"</span>
                            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground transition-transform [&_svg]:size-5" class:rotate-45={move || open.get() == Some(1)}><Icon d=PLUS /></span>
                        </button>
                        <div class="grid gap-4 pb-8 @3xl:grid-cols-[2fr_1fr]" class:hidden={move || open.get() != Some(1)}>
                            <p class="max-w-xl text-pretty text-lg text-muted-foreground">"Hand-built front ends that load fast and stay easy to edit, on the stack your team already knows."</p>
                            <div class="flex flex-wrap content-start gap-2"><Badge variant=BadgeVariant::Outline>"Front end"</Badge><Badge variant=BadgeVariant::Outline>"CMS"</Badge><Badge variant=BadgeVariant::Outline>"Animation"</Badge></div>
                        </div>
                    </li>
                    <li>
                        <button type="button" class="flex w-full cursor-pointer items-center justify-between gap-6 py-6 text-left" aria-expanded={move || (open.get() == Some(2)).to_string()} on:click=move |_| open.update(|o| *o = if *o == Some(2) { None } else { Some(2) })>
                            <span class="text-3xl font-medium tracking-tight @3xl:text-5xl">"Search and speed"</span>
                            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground transition-transform [&_svg]:size-5" class:rotate-45={move || open.get() == Some(2)}><Icon d=PLUS /></span>
                        </button>
                        <div class="grid gap-4 pb-8 @3xl:grid-cols-[2fr_1fr]" class:hidden={move || open.get() != Some(2)}>
                            <p class="max-w-xl text-pretty text-lg text-muted-foreground">"Pages that rank and load in under a second, with the reports to prove it each month."</p>
                            <div class="flex flex-wrap content-start gap-2"><Badge variant=BadgeVariant::Outline>"Technical SEO"</Badge><Badge variant=BadgeVariant::Outline>"Performance"</Badge><Badge variant=BadgeVariant::Outline>"Analytics"</Badge></div>
                        </div>
                    </li>
                </ul>
            </div>
        </section>
    }
    .into_any()
}

fn brands() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="text-2xl font-medium tracking-tight">"Some of my clients"</h2>
                <div class="mt-12 grid grid-cols-2 gap-x-8 gap-y-12 @2xl:grid-cols-3 @4xl:grid-cols-5"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn projects() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid gap-8 @3xl:grid-cols-[2fr_1fr_auto] @3xl:items-start">
                    <p class="text-balance text-2xl font-medium leading-snug tracking-tight @3xl:text-4xl">"I make sites people remember and teams can keep up, without jargon and without bloat."</p>
                    <p class="max-w-56 text-pretty text-muted-foreground">"Design, code and motion from one person means nothing gets lost between them."</p>
                    <button type="button" class="flex size-32 cursor-pointer items-center justify-center rounded-full border border-border text-sm hover:bg-primary hover:text-primary-foreground">"About me"</button>
                </div>
                <p class="mt-20 text-xs font-medium uppercase tracking-widest text-muted-foreground">"Projects"</p>
                <ul class="mt-4 divide-y divide-border border-y border-border">
                    <li class="flex flex-wrap items-baseline justify-between gap-2 py-8"><button type="button" class="cursor-pointer text-4xl font-medium tracking-tight hover:underline @3xl:text-6xl">"Northline Festival"</button><span class="text-sm text-muted-foreground">"Design and development"</span></li>
                    <li class="flex flex-wrap items-baseline justify-between gap-2 py-8"><button type="button" class="cursor-pointer text-4xl font-medium tracking-tight hover:underline @3xl:text-6xl">"Halcyon Studio"</button><span class="text-sm text-muted-foreground">"Design and development"</span></li>
                    <li class="flex flex-wrap items-baseline justify-between gap-2 py-8"><button type="button" class="cursor-pointer text-4xl font-medium tracking-tight hover:underline @3xl:text-6xl">"Quanta Labs"</button><span class="text-sm text-muted-foreground">"Development"</span></li>
                    <li class="flex flex-wrap items-baseline justify-between gap-2 py-8"><button type="button" class="cursor-pointer text-4xl font-medium tracking-tight hover:underline @3xl:text-6xl">"Corvid Records"</button><span class="text-sm text-muted-foreground">"Design"</span></li>
                </ul>
                <div class="mt-12 flex justify-center"><Button variant=Variant::Outline class="rounded-full">"More work"</Button></div>
            </div>
        </section>
    }
    .into_any()
}

fn gallery() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden py-16">
            <div class="-rotate-2 grid gap-4">
                <Marquee label="Project thumbnails" speed=30.0>
                    <MarqueeContent>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))" role="img" aria-label="Northline Festival"><span class="text-xs font-medium">"Northline Festival"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Tenth edition"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 70%, transparent), color-mix(in oklab, var(--chart-4) 60%, transparent))" role="img" aria-label="Halcyon Studio"><span class="text-xs font-medium">"Halcyon Studio"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Design is play"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))" role="img" aria-label="Quanta Labs"><span class="text-xs font-medium">"Quanta Labs"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Lab notes"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-1) 60%, transparent))" role="img" aria-label="Corvid Records"><span class="text-xs font-medium">"Corvid Records"</span><span class="text-2xl font-semibold leading-none tracking-tight">"30 years"</span></div></MarqueeItem>
                    </MarqueeContent>
                </Marquee>
                <Marquee label="Project thumbnails, second row" speed=30.0 reverse=true>
                    <MarqueeContent>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))" role="img" aria-label="Brightside"><span class="text-xs font-medium">"Brightside"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Summer drop"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-1) 60%, transparent))" role="img" aria-label="Tidewater"><span class="text-xs font-medium">"Tidewater"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Coastlines"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 70%, transparent), color-mix(in oklab, var(--chart-2) 60%, transparent))" role="img" aria-label="Solstice"><span class="text-xs font-medium">"Solstice"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Long nights"</span></div></MarqueeItem>
                        <MarqueeItem><div class="flex aspect-[4/3] w-64 flex-col justify-between rounded-lg border border-border p-4" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))" role="img" aria-label="Fathom"><span class="text-xs font-medium">"Fathom"</span><span class="text-2xl font-semibold leading-none tracking-tight">"Deep reads"</span></div></MarqueeItem>
                    </MarqueeContent>
                </Marquee>
            </div>
        </section>
    }
    .into_any()
}

fn testimonials() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("Max is my first call for anything that has to look great and ship on time. He questions the brief in the most useful way, then beats it.", "Lena Fischer", "Head of Brand, Northline", "LF"),
        ("Our site went from a template to the thing people mention in sales calls. It also loads twice as fast.", "Ravi Menon", "Founder, Quanta Labs", "RM"),
        ("Calm, quick and honest about what will and will not work. We have already booked him for the next one.", "Chloé Martin", "Producer, Halcyon Studio", "CM"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-24">
            <div class="mx-auto w-full max-w-5xl">
                <p class="text-xs font-medium uppercase tracking-widest text-muted-foreground">"Testimonials"</p>
                {move || {
                    let (quote, who, role, initials) = quotes[at.get()];
                    view! {
                        <figure class="mt-6">
                            <blockquote class="text-pretty text-2xl font-medium leading-snug tracking-tight indent-[20%] @3xl:text-4xl">{quote}</blockquote>
                            <figcaption class="mt-10 flex items-center gap-3">
                                <Avatar class="size-11"><AvatarFallback>{initials}</AvatarFallback></Avatar>
                                <span><span class="block text-lg">{who}</span><span class="block text-sm text-muted-foreground">{role}</span></span>
                            </figcaption>
                        </figure>
                    }
                }}
                <div class="mt-10 flex items-center justify-between">
                    <div class="flex gap-1.5">
                        {(0..3usize).map(|i| view! { <span class="h-1 rounded-full transition-all" class:w-8={move || at.get() == i} class:bg-primary={move || at.get() == i} class:w-4={move || at.get() != i} class:bg-muted={move || at.get() != i}></span> }).collect_view()}
                    </div>
                    <div class="flex gap-2">
                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Previous quote" on:click=move |_| at.update(|n| *n = (*n + 2) % 3)><Icon d=ARROW_LEFT /></button>
                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Next quote" on:click=move |_| at.update(|n| *n = (*n + 1) % 3)><Icon d=ARROW_RIGHT /></button>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full overflow-hidden border-t border-border bg-background px-6 pt-20 text-foreground">
            <div class="mx-auto max-w-6xl">
                <div class="flex items-start justify-between gap-6">
                    <h2 class="max-w-3xl text-balance text-4xl font-medium tracking-tight @3xl:text-6xl">"Got a project in mind?"</h2>
                    <span class="hidden @3xl:flex [&_svg]:size-8"><Icon d=ARROW_DOWN /></span>
                </div>
                <div class="mt-8 flex flex-wrap items-center gap-6">
                    <div class="flex gap-2"><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4" aria-label="Email"><Icon d=MAIL /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4" aria-label="Photos"><Icon d=CAMERA /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4" aria-label="Code"><Icon d=CODE /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4" aria-label="Chat"><Icon d=MESSAGE_CIRCLE /></button><button type="button" class="flex size-9 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4" aria-label="Website"><Icon d=GLOBE /></button></div>
                    <button type="button" class="ml-auto flex size-36 cursor-pointer items-center justify-center rounded-full bg-primary text-primary-foreground hover:opacity-90">"Contact me"</button>
                </div>
                <div class="mt-8 flex flex-wrap gap-3 border-t border-border pt-8">
                    <span class="rounded-full border border-border px-5 py-3 text-sm">"hello@maxortega.dev"</span>
                    <span class="rounded-full border border-border px-5 py-3 text-sm">"+351 912 345 678"</span>
                </div>
                <div class="mt-10 flex flex-wrap justify-between gap-3 text-sm text-muted-foreground"><p>"© 2026 Max Ortega"</p><p>"Porto, 16:20 local time"</p></div>
                <p class="mt-6 whitespace-nowrap text-[length:22cqw] font-medium leading-[0.75] tracking-tighter" aria-hidden="true">"Max Ortega"</p>
            </div>
        </footer>
    }
    .into_any()
}
// </max>
