//! Arete — Freelance Creative Developer: a template, one long page. The page is `arete()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_LEFT, ARROW_RIGHT, ARROW_UP_RIGHT, MENU, MOUSE_POINTER_2, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "arete",
    title: "Arete",
    summary: "A portfolio for a creative developer, set in very large type: a moving list of current work, a huge title, clients, numbers, four services, featured projects, a short story, a call to book and clients' words.",
    examples: &[("arete", "Arete — Freelance Creative Developer", "Freelance Creative Developer", "A creative developer's portfolio: a ticker of current work, a floating menu, a giant two-line title over light stripes, a client grid, three rows of figures, four numbered services, five featured projects, a wall of more work, an about section, a moving book-a-call band and a testimonial carousel.")],
    source: include_str!("arete.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "arete" => arete().into_any(),
        _ => ().into_any(),
    }
}

// <arete>
/// Arete — Freelance Creative Developer.
pub fn arete() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.6 0.22 260);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.6 0.22 260)">
            {ticker()}
            {header()}
            {hero()}
            {clients()}
            {numbers()}
            {services()}
            {projects()}
            {more()}
            {about()}
            {book()}
            {testimonials()}
            {footer()}
        </div>
    }
}

fn ticker() -> AnyView {
    view! {
        <div data-block="" class="flex items-center gap-4 border-b border-border bg-background px-4 py-2 text-xs text-foreground">
            <span class="flex shrink-0 items-center gap-1.5 font-medium"><span class="size-1.5 rounded-full bg-primary"></span>"Now making"</span>
            <Marquee label="What Arete is making now" speed=30.0 class="min-w-0 flex-1">
                <MarqueeContent>
                    <MarqueeItem><span class="whitespace-nowrap text-muted-foreground">"App design for "<span class="font-medium text-foreground">"Northline"</span></span></MarqueeItem><MarqueeItem><span class="whitespace-nowrap text-muted-foreground">"Web development for "<span class="font-medium text-foreground">"Quanta Labs"</span></span></MarqueeItem><MarqueeItem><span class="whitespace-nowrap text-muted-foreground">"Search for "<span class="font-medium text-foreground">"Halcyon"</span></span></MarqueeItem><MarqueeItem><span class="whitespace-nowrap text-muted-foreground">"App design for "<span class="font-medium text-foreground">"Kestrel"</span></span></MarqueeItem><MarqueeItem><span class="whitespace-nowrap text-muted-foreground">"Web design for "<span class="font-medium text-foreground">"Solstice"</span></span></MarqueeItem>
                </MarqueeContent>
            </Marquee>
        </div>
    }
    .into_any()
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="bg-background px-4 pt-4">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-8 rounded-2xl border border-border bg-card/70 px-4 shadow-sm">
                <span class="flex size-8 items-center justify-center rounded-full bg-foreground text-sm font-bold text-background">"A"</span>
                <div class="hidden flex-1 items-center justify-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Portfolio"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About me"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button size=Size::Sm>"Download CV"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto mt-2 grid max-w-5xl gap-1 rounded-2xl border border-border bg-card p-2 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Services"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Portfolio"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About me"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Contact"</button>
                <div class="mt-2 flex gap-2"><Button size=Size::Sm>"Download CV"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-6 pb-16 pt-24">
            <div class="pointer-events-none absolute inset-y-0 right-0 w-2/3" style="background:repeating-linear-gradient(135deg, transparent 0 28px, color-mix(in oklab, var(--primary) 70%, transparent) 28px 40px, transparent 40px 76px);mask-image:linear-gradient(200deg, black 20%, transparent 75%)" aria-hidden="true"></div>
            <div class="relative mx-auto max-w-6xl">
                <h1 class="text-[length:12cqw] font-medium uppercase leading-[0.9] tracking-tight">"Design"<br />"meets code"</h1>
                <span class="mt-4 block text-7xl leading-none text-primary" aria-hidden="true">"*"</span>
                <div class="mt-16 grid gap-8 text-sm @3xl:grid-cols-3 @3xl:items-end">
                    <p class="max-w-xs text-pretty">"I help brands make sites and apps that look like no one else's and work like they should. Based in Lisbon, working everywhere."</p>
                    <p class="flex items-center gap-2 text-muted-foreground @3xl:justify-center [&_svg]:size-4"><Icon d=MOUSE_POINTER_2 />"Scroll"</p>
                    <p class="font-medium uppercase tracking-wider @3xl:text-right">"Available for work"</p>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn clients() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="text-2xl font-medium tracking-tight">"Clients I have made things with"</h2>
                <div class="mt-10 grid grid-cols-2 gap-x-8 gap-y-10 @2xl:grid-cols-3 @4xl:grid-cols-5"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Vertex"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Brightside"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Tidewater"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Corvid"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn numbers() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="divide-y divide-border border-y border-border">
                    <div class="grid gap-6 py-10 @3xl:grid-cols-[1fr_1fr_1fr]">
                        <p class="text-sm uppercase tracking-wider text-muted-foreground">"(Experience)"</p>
                        <div><p class="text-sm">"Years of practice"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"7+"</p></div>
                        <div><p class="text-sm">"Studios worked in"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"3"</p></div>
                    </div>
                    <div class="grid gap-6 py-10 @3xl:grid-cols-[1fr_1fr_1fr]">
                        <p class="text-sm uppercase tracking-wider text-muted-foreground">"(So far)"</p>
                        <div><p class="text-sm">"Things shipped"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"40"</p></div>
                        <div><p class="text-sm">"Delivered on time"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"98%"</p></div>
                    </div>
                    <div class="grid gap-6 py-10 @3xl:grid-cols-[1fr_1fr_1fr]">
                        <p class="text-sm uppercase tracking-wider text-muted-foreground">"(Impact)"</p>
                        <div><p class="text-sm">"More sign-ups, on average"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"2.4×"</p></div>
                        <div><p class="text-sm">"Raised by clients"</p><p class="mt-1 text-6xl font-medium tracking-tight @3xl:text-8xl">"$3M"</p></div>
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
                <h2 class="text-5xl @3xl:text-8xl font-medium uppercase leading-[0.9] tracking-tight">"Ways to work together /"</h2>
                <div class="mt-10 grid gap-4 @3xl:grid-cols-[1fr_2fr]">
                    <p class="text-sm uppercase tracking-wider text-muted-foreground">"(Services)"</p>
                    <p class="max-w-xl text-pretty text-lg">"If your site does not sound like you, or does not bring in the work it should, I design and build one that does."</p>
                </div>
                <div class="mt-16 grid gap-6">
                    <article class="rounded-3xl border border-border bg-card p-6 @3xl:p-10">
                        <div class="flex items-start gap-6">
                            <span class="hidden pt-3 font-mono text-lg text-muted-foreground @2xl:block">"(01)"</span>
                            <h3 class="min-w-0 flex-1 break-words text-3xl @2xl:text-5xl @3xl:text-7xl font-medium uppercase leading-[0.9] tracking-tight">"App design"</h3>
                            <span class="text-4xl text-primary" aria-hidden="true">"*"</span>
                        </div>
                        <div class="mt-8 grid gap-8 @3xl:grid-cols-2">
                            <div>
                                <p class="text-pretty text-muted-foreground">"Apps that feel calm on the first open and still make sense on the hundredth."</p>
                                <div class="mt-6 aspect-[4/3] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 65%, transparent), color-mix(in oklab, var(--chart-3) 55%, transparent))" role="img" aria-label="App design work"></div>
                            </div>
                            <ul class="divide-y divide-border self-start border-y border-border"><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"01. Flows and screens"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"02. Native apps"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"03. One codebase, two stores"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li></ul>
                        </div>
                        <div class="mt-8"><Button size=Size::Sm class="rounded-full">"Learn more"<Icon d=ARROW_UP_RIGHT /></Button></div>
                    </article>
                    <article class="rounded-3xl border border-border bg-card p-6 @3xl:p-10">
                        <div class="flex items-start gap-6">
                            <span class="hidden pt-3 font-mono text-lg text-muted-foreground @2xl:block">"(02)"</span>
                            <h3 class="min-w-0 flex-1 break-words text-3xl @2xl:text-5xl @3xl:text-7xl font-medium uppercase leading-[0.9] tracking-tight">"Web design"</h3>
                            <span class="text-4xl text-primary" aria-hidden="true">"*"</span>
                        </div>
                        <div class="mt-8 grid gap-8 @3xl:grid-cols-2">
                            <div>
                                <p class="text-pretty text-muted-foreground">"Sites with a clear point of view, designed for the screens your visitors actually use."</p>
                                <div class="mt-6 aspect-[4/3] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 65%, transparent), color-mix(in oklab, var(--chart-2) 55%, transparent))" role="img" aria-label="Web design work"></div>
                            </div>
                            <ul class="divide-y divide-border self-start border-y border-border"><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"01. Layouts for every screen"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"02. Wireframes"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"03. Words on the page"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"04. Conversion"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li></ul>
                        </div>
                        <div class="mt-8"><Button size=Size::Sm class="rounded-full">"Learn more"<Icon d=ARROW_UP_RIGHT /></Button></div>
                    </article>
                    <article class="rounded-3xl border border-border bg-card p-6 @3xl:p-10">
                        <div class="flex items-start gap-6">
                            <span class="hidden pt-3 font-mono text-lg text-muted-foreground @2xl:block">"(03)"</span>
                            <h3 class="min-w-0 flex-1 break-words text-3xl @2xl:text-5xl @3xl:text-7xl font-medium uppercase leading-[0.9] tracking-tight">"Web development"</h3>
                            <span class="text-4xl text-primary" aria-hidden="true">"*"</span>
                        </div>
                        <div class="mt-8 grid gap-8 @3xl:grid-cols-2">
                            <div>
                                <p class="text-pretty text-muted-foreground">"Hand-built front ends that load fast and are a pleasure to edit afterwards."</p>
                                <div class="mt-6 aspect-[4/3] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 65%, transparent), color-mix(in oklab, var(--chart-5) 55%, transparent))" role="img" aria-label="Web development work"></div>
                            </div>
                            <ul class="divide-y divide-border self-start border-y border-border"><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"01. Motion"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"02. Editing tools for your team"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"03. Live data"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li></ul>
                        </div>
                        <div class="mt-8"><Button size=Size::Sm class="rounded-full">"Learn more"<Icon d=ARROW_UP_RIGHT /></Button></div>
                    </article>
                    <article class="rounded-3xl border border-border bg-card p-6 @3xl:p-10">
                        <div class="flex items-start gap-6">
                            <span class="hidden pt-3 font-mono text-lg text-muted-foreground @2xl:block">"(04)"</span>
                            <h3 class="min-w-0 flex-1 break-words text-3xl @2xl:text-5xl @3xl:text-7xl font-medium uppercase leading-[0.9] tracking-tight">"Search"</h3>
                            <span class="text-4xl text-primary" aria-hidden="true">"*"</span>
                        </div>
                        <div class="mt-8 grid gap-8 @3xl:grid-cols-2">
                            <div>
                                <p class="text-pretty text-muted-foreground">"Pages people find, and keep reading once they do."</p>
                                <div class="mt-6 aspect-[4/3] rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 65%, transparent), color-mix(in oklab, var(--chart-4) 55%, transparent))" role="img" aria-label="Search work"></div>
                            </div>
                            <ul class="divide-y divide-border self-start border-y border-border"><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"01. Site health"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"02. Pages that rank"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li><li class="flex items-center justify-between gap-4 py-4 text-base font-medium uppercase tracking-tight @2xl:text-xl"><span>"03. Monthly reports"</span><span class="flex text-muted-foreground [&_svg]:size-5"><Icon d=ARROW_UP_RIGHT /></span></li></ul>
                        </div>
                        <div class="mt-8"><Button size=Size::Sm class="rounded-full">"Learn more"<Icon d=ARROW_UP_RIGHT /></Button></div>
                    </article>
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
                <h2 class="text-5xl @3xl:text-8xl font-medium uppercase leading-[0.9] tracking-tight">"Featured projects"</h2>
                <div class="mt-16 grid gap-x-6 gap-y-14 @3xl:grid-cols-2">
                    <article class="">
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-3) 60%, transparent))" role="img" aria-label="Northline Festival"><span class="text-3xl font-semibold tracking-tight">"Tenth edition"</span></div>
                        <div class="mt-5 flex flex-wrap gap-2"><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Design"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Dev"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"2026"</span></div>
                        <h3 class="mt-4 text-3xl font-medium tracking-tight">"Northline Festival"</h3>
                        <p class="mt-2 max-w-md text-pretty text-muted-foreground">"A ticketing site that sold out the tenth edition in a day."</p>
                    </article>
                    <article class="">
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))" role="img" aria-label="Quanta Labs"><span class="text-3xl font-semibold tracking-tight">"Lab notes"</span></div>
                        <div class="mt-5 flex flex-wrap gap-2"><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Design"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Dev"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"2026"</span></div>
                        <h3 class="mt-4 text-3xl font-medium tracking-tight">"Quanta Labs"</h3>
                        <p class="mt-2 max-w-md text-pretty text-muted-foreground">"A research lab's site where every paper opens as an interactive page."</p>
                    </article>
                    <article class="@3xl:col-span-2">
                        <div class="flex aspect-[21/9] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 70%, transparent), color-mix(in oklab, var(--chart-4) 60%, transparent))" role="img" aria-label="Halcyon Shop"><span class="text-3xl font-semibold tracking-tight">"Checkout, simplified"</span></div>
                        <div class="mt-5 flex flex-wrap gap-2"><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Dev"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"SEO"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"2025"</span></div>
                        <h3 class="mt-4 text-3xl font-medium tracking-tight">"Halcyon Shop"</h3>
                        <p class="mt-2 max-w-md text-pretty text-muted-foreground">"A storefront with a checkout that fits in one screen, and sales up 23%."</p>
                    </article>
                    <article class="">
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-1) 60%, transparent))" role="img" aria-label="Corvid Records"><span class="text-3xl font-semibold tracking-tight">"30 years"</span></div>
                        <div class="mt-5 flex flex-wrap gap-2"><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Design"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"2025"</span></div>
                        <h3 class="mt-4 text-3xl font-medium tracking-tight">"Corvid Records"</h3>
                        <p class="mt-2 max-w-md text-pretty text-muted-foreground">"Thirty years of a record label's archive, searchable by sound."</p>
                    </article>
                    <article class="">
                        <div class="flex aspect-[4/3] items-end rounded-3xl p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 70%, transparent), color-mix(in oklab, var(--chart-2) 60%, transparent))" role="img" aria-label="Solstice Studio"><span class="text-3xl font-semibold tracking-tight">"Long nights"</span></div>
                        <div class="mt-5 flex flex-wrap gap-2"><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Design"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"Dev"</span><span class="rounded-full border border-border px-3 py-1 text-xs uppercase">"2024"</span></div>
                        <h3 class="mt-4 text-3xl font-medium tracking-tight">"Solstice Studio"</h3>
                        <p class="mt-2 max-w-md text-pretty text-muted-foreground">"A portfolio that changes palette with the time of day."</p>
                    </article>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn more() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-2 py-10">
            <div class="grid grid-cols-3 gap-3 opacity-60 @3xl:grid-cols-5" aria-hidden="true"><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-[4/3] rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div></div>
            <h2 class="absolute inset-0 flex items-center justify-center text-center text-5xl @3xl:text-7xl font-medium uppercase leading-[0.9] tracking-tight">"Forty more where"<br />"those came from"</h2>
        </section>
    }
    .into_any()
}

fn about() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="text-5xl @3xl:text-8xl font-medium uppercase leading-[0.9] tracking-tight">"One person,"<br />"design to deploy /"</h2>
                <div class="mt-12 grid gap-8 @3xl:grid-cols-[1fr_1fr]">
                    <div class="aspect-[3/4] max-w-sm rounded-3xl" style="background:radial-gradient(circle at 50% 35%, oklch(0.7 0 0), oklch(0.3 0 0) 70%)" role="img" aria-label="A portrait of Arete"></div>
                    <div class="grid content-between gap-10">
                        <p class="max-w-sm text-pretty text-lg">"I design and build sites and apps that feel good to use and do their job: bring in customers, explain the product, sell the ticket."</p>
                        <div class="grid gap-4 @2xl:grid-cols-[auto_1fr]">
                            <p class="text-sm uppercase tracking-wider text-muted-foreground">"(About me)"</p>
                            <div class="grid max-w-sm gap-3 text-pretty text-sm text-muted-foreground">
                                <p>"Ten years ago I started making sites for friends' bands. Today it is museums, labels and startups, but the care is the same."</p>
                                <p>"When I am not designing or coding, I am making music, playing something with a controller or taking apart a new tool to see how it works."</p>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn book() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden py-20">
            <div class="pointer-events-none absolute inset-0" style="background:repeating-linear-gradient(135deg, transparent 0 28px, color-mix(in oklab, var(--primary) 70%, transparent) 28px 40px, transparent 40px 76px);mask-image:linear-gradient(200deg, black 20%, transparent 75%)" aria-hidden="true"></div>
            <p class="relative text-center text-sm">"(Let's see if we are a good fit: a 30-minute call)"</p>
            <Marquee label="Book a call" speed=60.0 class="relative mt-6">
                <MarqueeContent>
                    <MarqueeItem><button type="button" class="flex cursor-pointer items-center gap-6 whitespace-nowrap px-4 text-6xl font-medium uppercase tracking-tight hover:text-primary @3xl:text-8xl">"Book a call"<span class="text-primary">"*"</span></button></MarqueeItem><MarqueeItem><button type="button" class="flex cursor-pointer items-center gap-6 whitespace-nowrap px-4 text-6xl font-medium uppercase tracking-tight hover:text-primary @3xl:text-8xl">"Book a call"<span class="text-primary">"*"</span></button></MarqueeItem><MarqueeItem><button type="button" class="flex cursor-pointer items-center gap-6 whitespace-nowrap px-4 text-6xl font-medium uppercase tracking-tight hover:text-primary @3xl:text-8xl">"Book a call"<span class="text-primary">"*"</span></button></MarqueeItem>
                </MarqueeContent>
            </Marquee>
            <div class="relative mx-auto mt-10 flex max-w-6xl flex-wrap justify-between gap-6 px-6 text-sm">
                <p><span class="block text-muted-foreground">"Working worldwide"</span><span class="block font-medium uppercase">"Booking from March"</span></p>
                <p class="text-right"><span class="block text-muted-foreground">"Anything else, email"</span><span class="block font-medium uppercase">"hello@arete.studio"</span></p>
            </div>
        </section>
    }
    .into_any()
}

fn testimonials() -> AnyView {
    let at = RwSignal::new(0usize);
    let quotes = [
        ("Our launch had a hundred moving parts, and the website was the one I never worried about.", "Lena Fischer", "Head of Brand, Northline", "LF"),
        ("She rebuilt our site in six weeks and our sign-ups doubled. We still get compliments on it.", "Ravi Menon", "Founder, Quanta Labs", "RM"),
        ("Clear plans, no surprises and a site our team can edit without calling anyone.", "Chloé Martin", "Producer, Solstice Studio", "CM"),
    ];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="text-5xl @3xl:text-8xl font-medium uppercase leading-[0.9] tracking-tight">"In their"<br />"words /"</h2>
                {move || {
                    let (quote, who, role, initials) = quotes[at.get()];
                    view! {
                        <figure class="mt-16 grid gap-8 @3xl:grid-cols-[14rem_1fr]">
                            <figcaption class="flex items-center gap-3 @3xl:flex-col @3xl:items-start">
                                <span class="flex size-16 items-center justify-center rounded-2xl text-lg font-semibold" style="background:radial-gradient(circle at 50% 35%, oklch(0.7 0 0), oklch(0.35 0 0) 70%)">{initials}</span>
                                <span><span class="block font-medium">{who}</span><span class="block text-sm text-muted-foreground">{role}</span></span>
                            </figcaption>
                            <blockquote class="text-pretty text-2xl font-medium uppercase leading-tight tracking-tight @3xl:text-4xl">{format!("“{quote}”")}</blockquote>
                        </figure>
                    }
                }}
                <div class="mt-10 flex items-center justify-between">
                    <div class="flex gap-2">
                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Previous quote" on:click=move |_| at.update(|n| *n = (*n + 2) % 3)><Icon d=ARROW_LEFT /></button>
                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full border border-border hover:bg-muted [&_svg]:size-4" aria-label="Next quote" on:click=move |_| at.update(|n| *n = (*n + 1) % 3)><Icon d=ARROW_RIGHT /></button>
                    </div>
                    <div class="flex gap-1.5">{(0..3usize).map(|i| view! { <span class="h-1 rounded-full" class:w-8={move || at.get() == i} class:bg-foreground={move || at.get() == i} class:w-3={move || at.get() != i} class:bg-muted={move || at.get() != i}></span> }).collect_view()}</div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full border-t border-border bg-background px-6 py-8 text-sm text-muted-foreground">
            <div class="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-4">
                <p>"© 2026 Arete Studio"</p>
                <div class="flex flex-wrap gap-5"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Services"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Portfolio"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></div>
            </div>
        </footer>
    }
    .into_any()
}
// </arete>
