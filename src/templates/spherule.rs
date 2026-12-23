//! Spherule — Social Media Growth SaaS: a template, one long page. The page is `spherule()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, BATTERY_FULL, CAMERA, CHEVRON_RIGHT, CIRCLE_CHECK, HEART, MAIL, MENU, MESSAGE_CIRCLE, MUSIC, PALETTE, PLAY, SIGNAL, TRENDING_UP, USER_PLUS, VIDEO, WIFI, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem, MarqueeOrientation};
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "spherule",
    title: "Spherule",
    summary: "A landing page for a tool that grows social media audiences: a hero with a creator and live numbers, why it works, before and after, three steps, stories, plans, questions and creators' words.",
    examples: &[("spherule", "Spherule — Social Media Growth SaaS", "Social Media Growth SaaS", "A SaaS landing page for social media growth: an offer bar, a hero, a logo strip, three reasons beside a phone, three profiles you can switch from before to after, three steps that change the phone, two stories, plans on a coloured band, questions on a dark band, scrolling creator quotes, a closing call and a coloured footer.")],
    source: include_str!("spherule.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "spherule" => spherule().into_any(),
        _ => ().into_any(),
    }
}

// <spherule>
/// Spherule — Social Media Growth SaaS.
pub fn spherule() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.62 0.23 25);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.62 0.23 25)">
            {offer()}
            {header()}
            {hero()}
            {logos()}
            {why()}
            {results()}
            {steps()}
            {stories()}
            {pricing()}
            {faq()}
            {creators()}
            {closing()}
            {footer()}
        </div>
    }
}

fn offer() -> AnyView {
    view! {
        <div data-block="" class="bg-primary px-4 py-2 text-center text-xs font-medium text-primary-foreground">"Try Spherule free for 14 days. No card needed."</div>
    }
    .into_any()
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Spherule"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Results"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Reviews"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button size=Size::Sm>"Start a 7-day trial"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Features"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Results"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Reviews"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"FAQ"</button>
                <div class="mt-2 flex gap-2"><Button size=Size::Sm>"Start a 7-day trial"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-10 overflow-hidden rounded-3xl p-8 @3xl:grid-cols-[1.1fr_1fr] @3xl:p-12" style="background:color-mix(in oklab, var(--primary) 9%, var(--background))">
                    <div>
                        <span class="inline-flex items-center gap-2 rounded-full border border-border bg-card py-1 pl-1 pr-3 text-xs font-medium"><Badge>"v3.0"</Badge>"Smart targeting is here"<span class="flex shrink-0 text-muted-foreground [&_svg]:size-3.5"><Icon d=CHEVRON_RIGHT /></span></span>
                        <h1 class="mt-6 text-balance text-5xl font-semibold tracking-tight @3xl:text-6xl">"Grow a following that actually shows up"</h1>
                        <p class="mt-5 max-w-md text-pretty text-lg text-muted-foreground">"Real people who care about what you post, found and engaged for you every day."</p>
                        <div class="mt-8"><Button size=Size::Lg>"Start a 7-day trial"</Button></div>
                        <div class="mt-8 flex items-center gap-3"><div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"ID"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"MO"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"IB"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"TB"</AvatarFallback></Avatar></div><p class="text-sm text-muted-foreground">"Join 2,000+ creators growing with us"</p></div>
                    </div>
                    <div class="relative mx-auto w-full max-w-sm">
                        <div class="flex aspect-[4/5] items-end justify-center rounded-3xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))" role="img" aria-label="A creator holding a phone">
                            <span class="mb-10 flex size-32 items-center justify-center rounded-full bg-background/70 text-3xl font-semibold">"ID"</span>
                        </div>
                        <span class="absolute left-[-1rem] top-16 flex items-center gap-1.5 rounded-xl bg-primary px-2.5 py-1.5 text-xs font-semibold text-primary-foreground shadow-lg [&_svg]:size-3.5"><Icon d=HEART />"2.4K"</span>
                        <span class="absolute right-[-1rem] top-6 flex items-center gap-1.5 rounded-xl bg-primary px-2.5 py-1.5 text-xs font-semibold text-primary-foreground shadow-lg [&_svg]:size-3.5"><Icon d=USER_PLUS />"+318 today"</span>
                        <span class="absolute bottom-24 left-[-1.5rem] flex items-center gap-1.5 rounded-xl bg-primary px-2.5 py-1.5 text-xs font-semibold text-primary-foreground shadow-lg [&_svg]:size-3.5"><Icon d=TRENDING_UP />"81K reach"</span>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn logos() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <p class="text-center text-sm text-muted-foreground">"Featured in creator newsletters and podcasts"</p>
                <div class="mt-6 flex flex-wrap items-center justify-center gap-x-10 gap-y-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><circle cx="8" cy="8" r="6" /></svg>"Northline"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><rect x="2" y="2" width="12" height="12" rx="3" /></svg>"Meridian"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 13h-13z" /></svg>"Quanta"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M8 1.5 14.5 8 8 14.5 1.5 8z" /></svg>"Halcyon"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 8a6 6 0 0 1 12 0v6H2z" /></svg>"Kestrel"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight text-muted-foreground"><svg viewBox="0 0 16 16" class="size-5 fill-current" aria-hidden="true"><path d="M2 2h5v5H2zM9 9h5v5H9z" /><circle cx="11.5" cy="4.5" r="2.5" /><circle cx="4.5" cy="11.5" r="2.5" /></svg>"Lumen"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn why() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-12 @3xl:grid-cols-2">
                    <div>
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"What makes it work"</h2>
                        <ul class="mt-10 grid gap-8">
                            <li class="flex gap-4"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-6"><Icon d=CIRCLE_CHECK /></span><div><h3 class="text-lg font-semibold">"Followers who chose you"</h3><p class="mt-1 text-pretty text-muted-foreground">"Everyone who follows you chose to. No fake accounts, nothing that gets you flagged."</p></div></li>
                            <li class="flex gap-4"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-6"><Icon d=CIRCLE_CHECK /></span><div><h3 class="text-lg font-semibold">"Targeting that fits your niche"</h3><p class="mt-1 text-pretty text-muted-foreground">"Tell us who your people are, and we find them where they already spend time."</p></div></li>
                            <li class="flex gap-4"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-6"><Icon d=CIRCLE_CHECK /></span><div><h3 class="text-lg font-semibold">"More likes, comments and shares"</h3><p class="mt-1 text-pretty text-muted-foreground">"An audience that cares engages, and engagement is what puts posts in front of more people."</p></div></li>
                        </ul>
                    </div>
                    <div class="relative mx-auto">
                        <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                            <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                            <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                                <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                                <p class="mt-1 text-center text-xs font-semibold">"inesbakes"</p>
                                <div class="mt-3 flex items-center gap-3">
                                    <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"ID"</span></span>
                                    <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                        <span><span class="block text-sm font-semibold text-foreground">"433"</span>"Posts"</span>
                                        <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">"112K"</span>"Followers"</span>
                                        <span><span class="block text-sm font-semibold text-foreground">"42"</span>"Following"</span>
                                    </div>
                                </div>
                                <p class="mt-2 text-xs font-semibold">"Inês Duarte"</p>
                                <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                                <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                                <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div></div>
                            </div>
                        </div>
                        <span class="absolute right-[-2rem] top-32 flex items-center gap-2 rounded-xl border border-border bg-card px-3 py-2 text-xs font-medium shadow-lg"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=TRENDING_UP /></span>"Engagement +8.2%"</span>
                        <span class="absolute bottom-16 left-[-3rem] flex items-center gap-2 rounded-xl border border-border bg-card px-3 py-2 text-xs font-medium shadow-lg"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=USER_PLUS /></span>"1,000 new followers in 2 days"</span>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn results() -> AnyView {
    let after = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-col items-center gap-4 text-center">
                    <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Before Spherule, and after"</h2>
                    <div class="flex items-center gap-3 text-sm"><span class:text-muted-foreground=move || after.get()>"Before"</span><Switch label="Show after" checked=after on_checked_change=Callback::new(move |on| after.set(on)) /><span class:text-muted-foreground=move || !after.get()>"After"</span></div>
                </div>
                <div class="mt-6 overflow-hidden bg-primary py-2 text-primary-foreground">
                    <p class="flex justify-center gap-6 whitespace-nowrap text-sm font-medium">{move || if after.get() { "After Spherule · 112K · 76.4K · 33K followers" } else { "Before Spherule · 10.8K · 4.2K · 4.8K followers" }}</p>
                </div>
                <div class="mt-10 grid justify-items-center gap-8 @3xl:grid-cols-3">
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"inesbakes"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"ID"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"433"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">{move || if after.get() { "112K" } else { "10.8K" }}</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"42"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Inês Duarte"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div></div>
                        </div>
                    </div>
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"marcusruns"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"MO"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"907"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">{move || if after.get() { "76.4K" } else { "4.2K" }}</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"376"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Marcus Oyelaran"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div></div>
                        </div>
                    </div>
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"ilse.draws"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"IB"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"325"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">{move || if after.get() { "33K" } else { "4.8K" }}</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"248"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Ilse Brandt"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn steps() -> AnyView {
    let step = RwSignal::new(0usize);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-12 @3xl:grid-cols-2">
                    <div>
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Three steps to a bigger audience"</h2>
                        <ol class="mt-10 grid gap-6">
                            <li><button type="button" class="flex w-full cursor-pointer gap-4 text-left transition-opacity" class:opacity-40={move || step.get() != 0} on:click=move |_| step.set(0)><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-foreground">"1"</span><span><span class="block text-lg font-semibold">"Link your profile"</span><span class="mt-1 block text-pretty text-muted-foreground">"Make an account and link your profile in two taps. We never ask for your password."</span></span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer gap-4 text-left transition-opacity" class:opacity-40={move || step.get() != 1} on:click=move |_| step.set(1)><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-foreground">"2"</span><span><span class="block text-lg font-semibold">"Describe your people"</span><span class="mt-1 block text-pretty text-muted-foreground">"Name the creators, places and hashtags your future followers already care about."</span></span></button></li>
                            <li><button type="button" class="flex w-full cursor-pointer gap-4 text-left transition-opacity" class:opacity-40={move || step.get() != 2} on:click=move |_| step.set(2)><span class="flex size-8 shrink-0 items-center justify-center rounded-full bg-primary text-sm font-semibold text-primary-foreground">"3"</span><span><span class="block text-lg font-semibold">"Watch it grow"</span><span class="mt-1 block text-pretty text-muted-foreground">"Spherule engages with those people every day, and a weekly report shows what worked."</span></span></button></li>
                        </ol>
                    </div>
                    <div class="mx-auto">
                        <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                            <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                            <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                                <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                                <div class="mt-4">
                                    {move || match step.get() {
                                        0 => view! { <p class="text-xs font-semibold">"Connect your profile"</p><div class="mt-3 rounded-lg border border-border px-3 py-2 text-xs text-muted-foreground">"@yourhandle"</div><span class="mt-2 block rounded-lg bg-primary py-2 text-center text-xs font-medium text-primary-foreground">"Connect"</span><p class="mt-3 text-[10px] text-muted-foreground">"Read-only access. Disconnect any time."</p> }.into_any(),
                                        1 => view! { <p class="text-xs font-semibold">"Who should find you?"</p><div class="mt-3 flex flex-wrap gap-1.5 text-[10px]"><span class="rounded-full bg-primary text-primary-foreground px-2 py-1">"#sourdough"</span><span class="rounded-full bg-primary text-primary-foreground px-2 py-1">"@lisboneats"</span><span class="rounded-full bg-primary text-primary-foreground px-2 py-1">"#homebaking"</span><span class="rounded-full bg-muted px-2 py-1">"#foodphoto"</span><span class="rounded-full bg-muted px-2 py-1">"@breadclub"</span><span class="rounded-full bg-muted px-2 py-1">"#brunch"</span></div><p class="mt-3 text-[10px] text-muted-foreground">"3 picked · about 240,000 people"</p> }.into_any(),
                                        _ => view! { <p class="text-xs font-semibold">"This week"</p><p class="mt-2 text-2xl font-semibold tabular-nums">"+1,284"</p><p class="text-[10px] text-muted-foreground">"new followers"</p><div class="mt-3 flex h-20 items-end gap-1"><span class="flex-1 rounded-sm bg-primary" style="height:30%"></span><span class="flex-1 rounded-sm bg-primary" style="height:42%"></span><span class="flex-1 rounded-sm bg-primary" style="height:38%"></span><span class="flex-1 rounded-sm bg-primary" style="height:55%"></span><span class="flex-1 rounded-sm bg-primary" style="height:61%"></span><span class="flex-1 rounded-sm bg-primary" style="height:74%"></span><span class="flex-1 rounded-sm bg-primary" style="height:90%"></span></div> }.into_any(),
                                    }}
                                </div>
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn stories() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-4xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Stories from creators"</h2>
                </div>
                <div class="mt-12 grid gap-6 @2xl:grid-cols-2">
                    <article class="relative flex aspect-[4/5] flex-col justify-between overflow-hidden rounded-3xl p-6 text-white" style="background:linear-gradient(180deg, transparent 40%, oklch(0.15 0 0 / 0.85)), linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 70%, transparent), color-mix(in oklab, var(--chart-4) 60%, transparent))">
                        <span class="self-start"><Badge>"Story"</Badge></span>
                        <div class="flex items-end justify-between gap-4">
                            <h3 class="max-w-xs text-balance text-2xl font-semibold leading-tight">"Inês went from 10K to 112K followers in six months"</h3>
                            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-white/20 [&_svg]:size-4" aria-label="Play the story"><Icon d=PLAY /></span>
                        </div>
                    </article>
                    <article class="relative flex aspect-[4/5] flex-col justify-between overflow-hidden rounded-3xl p-6 text-white" style="background:linear-gradient(180deg, transparent 40%, oklch(0.15 0 0 / 0.85)), linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 70%, transparent), color-mix(in oklab, var(--chart-5) 60%, transparent))">
                        <span class="self-start"><Badge>"Story"</Badge></span>
                        <div class="flex items-end justify-between gap-4">
                            <h3 class="max-w-xs text-balance text-2xl font-semibold leading-tight">"Marcus added 72K runners to his audience in 46 days"</h3>
                            <span class="flex size-11 shrink-0 items-center justify-center rounded-full bg-white/20 [&_svg]:size-4" aria-label="Play the story"><Icon d=PLAY /></span>
                        </div>
                    </article>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn pricing() -> AnyView {
    let yearly = RwSignal::new(true);
    view! {
        <section data-block="" class="@container w-full bg-primary px-6 py-20 text-primary-foreground">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto max-w-2xl text-center">
                    <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Plans for every stage"</h2>
                    <p class="mt-3 opacity-80">"Try any plan free for 7 days, with your money back for 30."</p>
                </div>
                <div class="mt-8 flex justify-center">
                    <div class="flex gap-1 rounded-full bg-primary-foreground/15 p-1 text-sm" role="group" aria-label="Billing period">
                        <button type="button" class="cursor-pointer rounded-full px-4 py-1.5 aria-pressed:bg-background aria-pressed:text-foreground" aria-pressed={move || (!yearly.get()).to_string()} on:click=move |_| yearly.set(false)>"Monthly"</button>
                        <button type="button" class="cursor-pointer rounded-full px-4 py-1.5 aria-pressed:bg-background aria-pressed:text-foreground" aria-pressed={move || yearly.get().to_string()} on:click=move |_| yearly.set(true)>"Yearly"</button>
                    </div>
                </div>
                <div class="mx-auto mt-10 grid max-w-5xl items-stretch gap-4 @3xl:grid-cols-3">
                    <div class="flex flex-col rounded-2xl p-6 border border-primary-foreground/30 bg-primary-foreground/10">
                        <div class="flex items-center justify-between gap-2"><h3 class="font-semibold">"Starter"</h3></div>
                        <p class="mt-4 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$0" } else { "$0" }}</span><span class="text-sm opacity-80">"a month"</span></p>
                        <p class="mt-2 text-sm opacity-80">"For trying it on one account."</p>
                        <ul class="mt-6 grid flex-1 gap-2 text-sm"><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"1 account"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Basic analytics"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"5 scheduled posts"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Community support"</span></li></ul>
                        <div class="mt-8"><Button variant=Variant::Secondary class="w-full">"Choose Starter"</Button></div>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 bg-background text-foreground shadow-xl">
                        <div class="flex items-center justify-between gap-2"><h3 class="font-semibold">"Growth"</h3><Badge>"Most popular"</Badge></div>
                        <p class="mt-4 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$7" } else { "$9" }}</span><span class="text-sm text-muted-foreground">"a month"</span></p>
                        <p class="mt-2 text-sm text-muted-foreground">"For creators who post every week."</p>
                        <ul class="mt-6 grid flex-1 gap-2 text-sm"><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"3 accounts"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Audience targeting"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Unlimited scheduled posts"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Weekly growth report"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Priority support"</span></li></ul>
                        <div class="mt-8"><Button class="w-full">"Choose Growth"</Button></div>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 border border-primary-foreground/30 bg-primary-foreground/10">
                        <div class="flex items-center justify-between gap-2"><h3 class="font-semibold">"Pro"</h3></div>
                        <p class="mt-4 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$15" } else { "$19" }}</span><span class="text-sm opacity-80">"a month"</span></p>
                        <p class="mt-2 text-sm opacity-80">"For brands and agencies running many accounts."</p>
                        <ul class="mt-6 grid flex-1 gap-2 text-sm"><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Unlimited accounts"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Team seats"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"A named account manager"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Custom reports"</span></li><li class="flex items-start gap-2"><span class="flex shrink-0 mt-0.5  [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"Early access to new tools"</span></li></ul>
                        <div class="mt-8"><Button variant=Variant::Secondary class="w-full">"Choose Pro"</Button></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-foreground px-6 py-20 text-background">
            <div class="mx-auto w-full max-w-5xl">
                <div class="text-center">
                    <p class="text-sm opacity-70">"A few answers first"</p>
                    <h2 class="mt-2 text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Before you sign up"</h2>
                </div>
                <div class="mx-auto mt-10 max-w-3xl">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"Is this real growth?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"Yes. It has helped thousands of accounts grow, by putting them in front of people who are likely to follow and stay."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"Could my account get flagged?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"We stay inside each platform's rules and limits, and never ask for your password."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"My niche is tiny. Will it work?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"If people post about it, we can find them. Bakers, runners, artists and repair shops all grow with us."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"When will I notice a difference?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"Most accounts see new followers within two days of choosing an audience."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"What does a normal month look like?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"It depends on your niche and how often you post. Most creators gain between 800 and 3,000 followers a month."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"What happens when I stop?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty opacity-75">"Yes. They followed you, not us."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn creators() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-10 overflow-hidden rounded-3xl p-8 @3xl:grid-cols-2 @3xl:p-12" style="background:color-mix(in oklab, var(--primary) 9%, var(--background))">
                    <div>
                        <div class="flex items-center gap-3"><div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"ID"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"MO"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"IB"</AvatarFallback></Avatar></div><p class="text-sm text-muted-foreground">"2,000+ creators trust Spherule"</p></div>
                        <h2 class="mt-6 text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Creators who grew with us"</h2>
                        <p class="mt-3 text-pretty text-muted-foreground">"Do not take our word for it. Here is what they say."</p>
                    </div>
                    <div class="grid h-[28rem] gap-4 @2xl:grid-cols-2">
                        <Marquee label="What creators say" orientation=MarqueeOrientation::Vertical speed=25.0 class="h-full max-h-[28rem]">
                            <MarqueeContent>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"ID"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Inês Duarte"</span><span class="block text-muted-foreground">"@inesbakes"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CAMERA /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"Three months in and my bakery account has more people asking for orders than I can bake for."</blockquote>
                                    </figure>
                                </MarqueeItem>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"MO"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Marcus Oyelaran"</span><span class="block text-muted-foreground">"@marcusruns"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=VIDEO /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"The followers are real runners who comment on my routes. That was the whole point."</blockquote>
                                    </figure>
                                </MarqueeItem>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"IB"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Ilse Brandt"</span><span class="block text-muted-foreground">"@ilse.draws"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=PALETTE /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"I stopped posting into the void. Now each drawing gets a few hundred likes from people who buy prints."</blockquote>
                                    </figure>
                                </MarqueeItem>
                            </MarqueeContent>
                        </Marquee>
                        <Marquee label="What creators say, continued" orientation=MarqueeOrientation::Vertical speed=25.0 reverse=true class="hidden h-full max-h-[28rem] @2xl:block">
                            <MarqueeContent>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"TB"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Tom Becker"</span><span class="block text-muted-foreground">"@tomcooks"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=VIDEO /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"Set up in ten minutes, and the weekly report tells me exactly which posts to repeat."</blockquote>
                                    </figure>
                                </MarqueeItem>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"AR"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Ana Ruiz"</span><span class="block text-muted-foreground">"@ana.outdoors"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CAMERA /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"My audience doubled before my trip season started, and brands started writing to me first."</blockquote>
                                    </figure>
                                </MarqueeItem>
                                <MarqueeItem>
                                    <figure class="w-full rounded-2xl border border-border bg-card p-4">
                                        <figcaption class="flex items-center gap-2.5"><Avatar class="size-9"><AvatarFallback>"SO"</AvatarFallback></Avatar><span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Sam Okafor"</span><span class="block text-muted-foreground">"@samfixesbikes"</span></span><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=MUSIC /></span></figcaption>
                                        <blockquote class="mt-3 text-pretty text-sm">"Targeting other repair shops' followers was the trick. Local people, local customers."</blockquote>
                                    </figure>
                                </MarqueeItem>
                            </MarqueeContent>
                        </Marquee>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn closing() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden pt-20">
            <div class="mx-auto flex max-w-3xl flex-col items-center px-6 text-center">
                <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Grow your audience, starting today"</h2>
                <div class="mt-8"><Button size=Size::Lg>"Start growing"</Button></div>
            </div>
            <div class="mt-12 flex h-80 items-start justify-center overflow-hidden">
                <div class="-mr-12 mt-12 hidden -rotate-6 @3xl:block">
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"ana.outdoors"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"AR"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"212"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">"48K"</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"190"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Ana Ruiz"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div></div>
                        </div>
                    </div>
                </div>
                <div class="relative z-10">
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"inesbakes"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"ID"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"433"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">"112K"</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"42"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Inês Duarte"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div></div>
                        </div>
                    </div>
                </div>
                <div class="-ml-12 mt-12 hidden rotate-6 @3xl:block">
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <div class="flex items-center justify-between text-[10px] font-medium"><span>"9:41"</span><span class="flex gap-1 [&_svg]:size-3"><Icon d=SIGNAL /><Icon d=WIFI /><Icon d=BATTERY_FULL /></span></div>
                            <p class="mt-1 text-center text-xs font-semibold">"samfixesbikes"</p>
                            <div class="mt-3 flex items-center gap-3">
                                <span class="flex size-14 shrink-0 rounded-full p-0.5" style="background:conic-gradient(var(--primary), oklch(0.8 0.16 70), var(--primary))"><span class="flex size-full items-center justify-center rounded-full bg-card text-sm font-semibold">"SO"</span></span>
                                <div class="grid flex-1 grid-cols-3 text-center text-[10px] text-muted-foreground">
                                    <span><span class="block text-sm font-semibold text-foreground">"318"</span>"Posts"</span>
                                    <span class="rounded-md ring-2 ring-primary"><span class="block text-sm font-semibold text-foreground">"21K"</span>"Followers"</span>
                                    <span><span class="block text-sm font-semibold text-foreground">"402"</span>"Following"</span>
                                </div>
                            </div>
                            <p class="mt-2 text-xs font-semibold">"Sam Okafor"</p>
                            <p class="text-[10px] text-muted-foreground">"Creator · posts daily"</p>
                            <div class="mt-2 grid grid-cols-2 gap-1.5 text-[10px] font-medium"><span class="rounded-md bg-primary py-1 text-center text-primary-foreground">"Follow"</span><span class="rounded-md bg-muted py-1 text-center">"Message"</span></div>
                            <div class="mt-3 grid grid-cols-3 gap-1"><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 55%, transparent), color-mix(in oklab, var(--chart-5) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 55%, transparent), color-mix(in oklab, var(--chart-1) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 55%, transparent), color-mix(in oklab, var(--chart-2) 45%, transparent))"></div><div class="aspect-square rounded-sm" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 55%, transparent), color-mix(in oklab, var(--chart-3) 45%, transparent))"></div></div>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full bg-background px-4 pb-4 text-foreground">
            <div class="rounded-3xl bg-primary p-8 text-primary-foreground @3xl:p-12">
                <div class="flex flex-col gap-6 @3xl:flex-row @3xl:items-center @3xl:justify-between">
                    <h2 class="max-w-xl text-balance text-3xl font-semibold tracking-tight @3xl:text-4xl">"More of the right followers, every week"</h2>
                    <Button variant=Variant::Secondary>"Try Spherule free for 14 days"</Button>
                </div>
                <div class="mt-12 flex flex-col gap-6 border-t border-primary-foreground/20 pt-8 @3xl:flex-row @3xl:items-center @3xl:justify-between">
                    <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-primary-foreground text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Spherule"</span>
                    <div class="flex flex-wrap gap-x-6 gap-y-2"><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"About"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Features"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Results"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Reviews"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Pricing"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"FAQ"</button></div>
                    <div class="flex gap-4"><button type="button" class="flex cursor-pointer opacity-80 hover:opacity-100 [&_svg]:size-4" aria-label="Photos"><Icon d=CAMERA /></button><button type="button" class="flex cursor-pointer opacity-80 hover:opacity-100 [&_svg]:size-4" aria-label="Community"><Icon d=MESSAGE_CIRCLE /></button><button type="button" class="flex cursor-pointer opacity-80 hover:opacity-100 [&_svg]:size-4" aria-label="Email"><Icon d=MAIL /></button></div>
                </div>
                <div class="mt-8 flex flex-wrap justify-between gap-3 text-sm opacity-80"><p>"© 2026 Spherule"</p><div class="flex gap-4"><button type="button" class="cursor-pointer">"Privacy"</button><button type="button" class="cursor-pointer">"Terms"</button></div></div>
            </div>
        </footer>
    }
    .into_any()
}
// </spherule>
