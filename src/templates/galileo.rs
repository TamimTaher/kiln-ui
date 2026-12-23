//! Galileo — Mobile App Waitlist: a template, one long page. The page is `galileo()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, APPLE, ARROW_DOWN, CIRCLE_CHECK, COMPASS, ELLIPSIS, MENU, PHONE, PLAY, PLUS, SEND, SHOPPING_BAG, SPARKLE, USER, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "galileo",
    title: "Galileo",
    summary: "A waitlist page for a mobile wallet before launch: a sign-up with a countdown over the app, three screens with what they do, two stories beside a phone, five benefits, questions and a last call to join.",
    examples: &[("galileo", "Galileo — Mobile App Waitlist", "Mobile App Waitlist", "A fintech app's waitlist page: a hero with a waitlist, a countdown and three phones, three featured screens (one lets you pick a card colour), two side-by-side stories with store buttons, a row of five benefits, questions and a closing call.")],
    source: include_str!("galileo.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "galileo" => galileo().into_any(),
        _ => ().into_any(),
    }
}

// <galileo>
/// Galileo — Mobile App Waitlist.
pub fn galileo() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.86 0.17 92);--primary-foreground:oklch(0.22 0.04 92);--ring:oklch(0.86 0.17 92)">
            {header()}
            {hero()}
            {features()}
            {stories()}
            {benefits()}
            {faq()}
            {closing()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-8 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=COMPASS /></span>"Galileo"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Benefits"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button size=Size::Sm class="rounded-full">"Get free demo"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Features"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Benefits"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"FAQ"</button>
                <div class="mt-2 flex gap-2"><Button size=Size::Sm class="rounded-full">"Get free demo"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    let (email, place) = (RwSignal::new(String::new()), RwSignal::new(None::<u32>));
    // Twenty-one days to launch, ticking down.
    let left = RwSignal::new(21 * 86_400 + 6 * 3_600 + 12 * 60u64);
    let handle = set_interval_with_handle(
        move || {
            let _ = left.try_update(|left| *left = left.saturating_sub(1));
        },
        std::time::Duration::from_secs(1),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = handle {
            handle.clear();
        }
    });
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden px-6 pt-16">
            <div class="pointer-events-none absolute inset-x-0 top-0 h-[34rem]" style="background:radial-gradient(40% 60% at 50% 30%, color-mix(in oklab, var(--muted-foreground) 18%, transparent), transparent 70%)" aria-hidden="true"></div>
            <div class="relative mx-auto flex max-w-2xl flex-col items-center text-center">
                <div class="flex items-center gap-3"><div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"AR"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"KO"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"LM"</AvatarFallback></Avatar></div><p class="text-sm"><span class="font-semibold">"4,102"</span>" people are on the waitlist"</p></div>
                <h1 class="mt-6 text-balance text-5xl font-semibold tracking-tight @3xl:text-7xl">"Be first in line"</h1>
                <p class="mt-4 max-w-md text-pretty text-lg text-muted-foreground">"Pay, save and send money from one app. Join the waitlist and be first in line on launch day."</p>
                <div class="mt-8 flex w-full justify-center">
                    <div class="w-full max-w-md" role="status">
                        {move || match place.get() {
                            Some(n) => view! {
                                <p class="flex items-center justify-center gap-2 rounded-xl border border-border bg-card px-4 py-3 text-sm"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"You are on the list. Your place: "<span class="font-semibold tabular-nums">{format!("#{n}")}</span></span></p>
                            }.into_any(),
                            None => view! {
                                <form class="flex flex-col gap-2 @md:flex-row" on:submit=move |ev| {
                                    ev.prevent_default();
                                    if email.with_untracked(|email| email.contains('@')) {
                                        place.set(Some(4103));
                                    }
                                }>

                                    <Input attr:id="galileo-email" attr:r#type="email" attr:required=true attr:aria-label="Email" attr:placeholder="you@email.com" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                                    <Button attr:r#type="submit">"Join the waitlist"</Button>
                                </form>
                                <p class="mt-2 text-xs text-muted-foreground">"One email on launch day. Nothing else."</p>
                            }.into_any(),
                        }}
                    </div>
                </div>
                <div class="mt-8 flex gap-6" role="timer" aria-live="off">
                    {[("days", 86_400u64, 1_000u64), ("hours", 3_600, 24), ("minutes", 60, 60), ("seconds", 1, 60)]
                        .into_iter()
                        .map(|(unit, size, wrap)| view! {
                            <p class="text-center"><span class="block text-3xl font-semibold tabular-nums">{move || format!("{:02}", left.get() / size % wrap)}</span><span class="text-xs text-muted-foreground">{unit}</span></p>
                        })
                        .collect_view()}
                </div>
            </div>
            <div class="relative mt-14 flex h-80 items-start justify-center gap-4 overflow-hidden">
                <div class="mt-10 hidden @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="mx-auto mt-4 h-24 w-40 -rotate-6 rounded-xl" style="background:linear-gradient(135deg, var(--primary), oklch(0.75 0.15 150))"></div><p class="mt-6 text-center text-lg font-bold uppercase">"Your first card"</p><p class="text-center text-[10px] text-muted-foreground">"Make your first card in a minute"</p><span class="mx-auto mt-3 block w-fit rounded-full bg-primary px-4 py-1.5 text-xs font-medium text-primary-foreground">"Create a card"</span>
                </div>
            </div></div>
                <div class="relative z-10"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="flex items-center justify-between text-xs"><span class="font-medium">"Wallet"</span><span class="rounded-full bg-primary px-2 py-0.5 font-medium text-primary-foreground">"+$20 bonus"</span></div>
                    <p class="mt-3 text-2xl font-semibold tabular-nums">"$1,240.50"</p>
                    <p class="text-[10px] text-muted-foreground">"Main balance"</p>
                    <div class="mt-3 flex justify-between text-[10px]"><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=PLUS /></span>"Add"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SEND /></span>"Send"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>"Withdraw"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ELLIPSIS /></span>"More"</span></div>
                    <p class="mt-4 text-xs font-semibold">"Transactions"</p>
                    <ul class="mt-2 grid gap-2 text-[10px]"><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=SHOPPING_BAG /></span><span class="flex-1"><span class="block font-medium">"Corner Market"</span><span class="block text-muted-foreground">"Today, 09:12"</span></span><span class="font-medium">"−$18.40"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=USER /></span><span class="flex-1"><span class="block font-medium">"From Ana"</span><span class="block text-muted-foreground">"Yesterday"</span></span><span class="font-medium">"+$60.00"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=PHONE /></span><span class="flex-1"><span class="block font-medium">"Phone top-up"</span><span class="block text-muted-foreground">"Mon"</span></span><span class="font-medium">"−$10.00"</span></li></ul>
                </div>
            </div></div>
                <div class="mt-10 hidden @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-xs font-semibold">"Cashback"</p><p class="mt-6 text-center text-4xl font-bold">"5%"</p><p class="text-center text-[10px] text-muted-foreground">"on every card purchase"</p><div class="mx-auto mt-6 h-24 w-40 rotate-6 rounded-xl" style="background:linear-gradient(135deg, oklch(0.55 0.18 350), oklch(0.45 0.15 320))"></div>
                </div>
            </div></div>
            </div>
        </section>
    }
    .into_any()
}

fn features() -> AnyView {
    let card = RwSignal::new("oklch(0.55 0.18 350)");
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-start gap-10 @3xl:grid-cols-3">
                    <div class="@3xl:pt-24">
                        <div class="mx-auto w-fit"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <div class="mx-auto mt-4 h-24 w-40 -rotate-6 rounded-xl" style="background:linear-gradient(135deg, var(--primary), oklch(0.75 0.15 150))"></div><p class="mt-6 text-center text-lg font-bold uppercase">"Your first card"</p><p class="text-center text-[10px] text-muted-foreground">"Make your first card in a minute"</p><span class="mx-auto mt-3 block w-fit rounded-full bg-primary px-4 py-1.5 text-xs font-medium text-primary-foreground">"Create a card"</span>
                    </div>
                </div></div>
                        <h3 class="mt-6 text-lg font-semibold">"Cards in a minute"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Make a virtual card for any shop online, and freeze it with one tap."</p>
                    </div>
                    <div class="@3xl:pt-12">
                        <div class="mx-auto w-fit"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <p class="text-xs font-semibold">"Your new card"</p>
                        <div class="mx-auto mt-4 h-28 w-44 rounded-xl p-3 text-[10px] text-white shadow-lg transition-colors" style:background=move || card.get()>"GALILEO"<span class="mt-12 block">"•••• 4821"</span></div>
                        <div class="mt-5 flex justify-center gap-2" role="group" aria-label="Card colour">
                            {["oklch(0.55 0.18 350)", "oklch(0.75 0.16 85)", "oklch(0.55 0.15 150)", "oklch(0.55 0.18 260)", "oklch(0.3 0 0)"].into_iter().map(|colour| view! {
                                <button type="button" class="size-6 cursor-pointer rounded-full ring-offset-2 ring-offset-card aria-pressed:ring-2 aria-pressed:ring-foreground" style:background=colour aria-label="Choose this colour" aria-pressed={move || (card.get() == colour).to_string()} on:click=move |_| card.set(colour)></button>
                            }).collect_view()}
                        </div>
                        <span class="mt-auto block rounded-full bg-primary py-2 text-center text-xs font-medium text-primary-foreground">"Create virtual card"</span>
                    </div>
                </div></div>
                        <h3 class="mt-6 text-lg font-semibold">"Make it yours"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Pick a colour for each card, so you know at a glance which one is for what."</p>
                    </div>
                    <div class="">
                        <div class="mx-auto w-fit"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <p class="text-xs font-semibold">"Notifications"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Payment received"</span>"Ana sent you $60.00"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Card used"</span>"$18.40 at Corner Market"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Goal reached"</span>"Holiday fund: $500 saved"</p>
                    </div>
                </div></div>
                        <h3 class="mt-6 text-lg font-semibold">"Know straight away"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"A notification for every payment in or out, as it happens."</p>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn stories() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-10 py-10 @3xl:grid-cols-2">
                    <div class="">
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Spend your phone balance anywhere online"</h2>
                        <p class="mt-4 max-w-md text-pretty text-muted-foreground">"Pay on any website with the money on your phone: safe, quick and without a bank card."</p>
                        <div class="mt-6 flex flex-wrap gap-3"><Button variant=Variant::Outline class="rounded-full"><Icon d=APPLE />"App Store, soon"</Button><Button variant=Variant::Outline class="rounded-full"><Icon d=PLAY />"Google Play, soon"</Button></div>
                    </div>
                    <div class="mx-auto"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <p class="text-lg font-bold uppercase leading-tight">"Pay anyone, anywhere"</p><p class="text-[10px] text-muted-foreground">"From your phone number, to any card"</p><div class="relative mx-auto mt-6 size-28 rounded-full" style="background:radial-gradient(circle at 35% 35%, oklch(0.75 0.12 200), oklch(0.5 0.12 160))"><div class="absolute -right-6 top-6 h-16 w-28 rounded-lg bg-primary shadow-lg"></div></div><span class="mt-auto block rounded-full bg-primary py-2 text-center text-xs font-medium text-primary-foreground">"Get started"</span>
                    </div>
                </div></div>
                </div>
                <div class="grid items-center gap-10 py-10 @3xl:grid-cols-2">
                    <div class="">
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Split, send and top up in seconds"</h2>
                        <p class="mt-4 max-w-md text-pretty text-muted-foreground">"Split bills, pay friends and top up your phone in a few taps, with fees shown before you pay."</p>
                        <div class="mt-6 flex flex-wrap gap-3"><Button variant=Variant::Outline class="rounded-full"><Icon d=APPLE />"App Store, soon"</Button><Button variant=Variant::Outline class="rounded-full"><Icon d=PLAY />"Google Play, soon"</Button></div>
                    </div>
                    <div class="mx-auto"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <div class="flex items-center justify-between text-xs"><span class="font-medium">"Wallet"</span><span class="rounded-full bg-primary px-2 py-0.5 font-medium text-primary-foreground">"+$20 bonus"</span></div>
                        <p class="mt-3 text-2xl font-semibold tabular-nums">"$2,380.00"</p>
                        <p class="text-[10px] text-muted-foreground">"Main balance"</p>
                        <div class="mt-3 flex justify-between text-[10px]"><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=PLUS /></span>"Add"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SEND /></span>"Send"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>"Withdraw"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ELLIPSIS /></span>"More"</span></div>
                        <p class="mt-4 text-xs font-semibold">"Transactions"</p>
                        <ul class="mt-2 grid gap-2 text-[10px]"><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=SHOPPING_BAG /></span><span class="flex-1"><span class="block font-medium">"Corner Market"</span><span class="block text-muted-foreground">"Today, 09:12"</span></span><span class="font-medium">"−$18.40"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=USER /></span><span class="flex-1"><span class="block font-medium">"From Ana"</span><span class="block text-muted-foreground">"Yesterday"</span></span><span class="font-medium">"+$60.00"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=PHONE /></span><span class="flex-1"><span class="block font-medium">"Phone top-up"</span><span class="block text-muted-foreground">"Mon"</span></span><span class="font-medium">"−$10.00"</span></li></ul>
                    </div>
                </div></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn benefits() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden py-20">
            <div class="flex flex-col items-center px-6 text-center">
                <span class="flex items-center gap-2 rounded-full border border-border bg-card px-3 py-1 text-xs"><span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=SPARKLE /></span>"Benefits"</span>
                <h2 class="mt-4 text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Why people are waiting"</h2>
            </div>
            <div class="mt-12 flex snap-x gap-6 overflow-x-auto px-6 pb-4">
                <div class="w-64 shrink-0 snap-start"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="mx-auto mt-4 h-24 w-40 -rotate-6 rounded-xl" style="background:linear-gradient(135deg, var(--primary), oklch(0.75 0.15 150))"></div><p class="mt-6 text-center text-lg font-bold uppercase">"Your first card"</p><p class="text-center text-[10px] text-muted-foreground">"Make your first card in a minute"</p><span class="mx-auto mt-3 block w-fit rounded-full bg-primary px-4 py-1.5 text-xs font-medium text-primary-foreground">"Create a card"</span>
                </div>
            </div><h3 class="mt-4 font-semibold">"Cards at no cost"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Virtual cards at no cost for anyone who spends $500 a month."</p></div>
                <div class="w-64 shrink-0 snap-start"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-xs font-semibold">"Cashback"</p><p class="mt-6 text-center text-4xl font-bold">"5%"</p><p class="text-center text-[10px] text-muted-foreground">"on every card purchase"</p><div class="mx-auto mt-6 h-24 w-40 rotate-6 rounded-xl" style="background:linear-gradient(135deg, oklch(0.55 0.18 350), oklch(0.45 0.15 320))"></div>
                </div>
            </div><h3 class="mt-4 font-semibold">"Money back on cards"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Money back on every card purchase, paid each Friday."</p></div>
                <div class="w-64 shrink-0 snap-start"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="flex items-center justify-between text-xs"><span class="font-medium">"Wallet"</span><span class="rounded-full bg-primary px-2 py-0.5 font-medium text-primary-foreground">"+$20 bonus"</span></div>
                    <p class="mt-3 text-2xl font-semibold tabular-nums">"$1,240.50"</p>
                    <p class="text-[10px] text-muted-foreground">"Main balance"</p>
                    <div class="mt-3 flex justify-between text-[10px]"><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=PLUS /></span>"Add"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SEND /></span>"Send"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>"Withdraw"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ELLIPSIS /></span>"More"</span></div>
                    <p class="mt-4 text-xs font-semibold">"Transactions"</p>
                    <ul class="mt-2 grid gap-2 text-[10px]"><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=SHOPPING_BAG /></span><span class="flex-1"><span class="block font-medium">"Corner Market"</span><span class="block text-muted-foreground">"Today, 09:12"</span></span><span class="font-medium">"−$18.40"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=USER /></span><span class="flex-1"><span class="block font-medium">"From Ana"</span><span class="block text-muted-foreground">"Yesterday"</span></span><span class="font-medium">"+$60.00"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=PHONE /></span><span class="flex-1"><span class="block font-medium">"Phone top-up"</span><span class="block text-muted-foreground">"Mon"</span></span><span class="font-medium">"−$10.00"</span></li></ul>
                </div>
            </div><h3 class="mt-4 font-semibold">"Every payment, live"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Every payment, the moment it happens."</p></div>
                <div class="w-64 shrink-0 snap-start"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-lg font-bold uppercase leading-tight">"Pay anyone, anywhere"</p><p class="text-[10px] text-muted-foreground">"From your phone number, to any card"</p><div class="relative mx-auto mt-6 size-28 rounded-full" style="background:radial-gradient(circle at 35% 35%, oklch(0.75 0.12 200), oklch(0.5 0.12 160))"><div class="absolute -right-6 top-6 h-16 w-28 rounded-lg bg-primary shadow-lg"></div></div><span class="mt-auto block rounded-full bg-primary py-2 text-center text-xs font-medium text-primary-foreground">"Get started"</span>
                </div>
            </div><h3 class="mt-4 font-semibold">"Works when you travel"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"The same app in thirty countries, at the real exchange rate."</p></div>
                <div class="w-64 shrink-0 snap-start"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-xs font-semibold">"Notifications"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Payment received"</span>"Ana sent you $60.00"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Card used"</span>"$18.40 at Corner Market"</p><p class="mt-2 rounded-xl bg-muted p-2 text-[10px]"><span class="block font-medium">"Goal reached"</span>"Holiday fund: $500 saved"</p>
                </div>
            </div><h3 class="mt-4 font-semibold">"Members-only offers"</h3><p class="mt-1 text-pretty text-sm text-muted-foreground">"Discounts from partner shops, picked for how you spend."</p></div>
            </div>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-3xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Questions about launch"</h2>
                </div>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"When does Galileo launch?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"When the countdown above reaches zero. Everyone on the waitlist gets in that day."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"Is my money safe?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Your balance is held by a licensed partner bank and protected up to the legal limit."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"What does it cost?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"The app and the first card are free. Card purchases abroad carry a small fee, always shown first."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"Which phones does it work on?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Any iPhone or Android phone from the last six years."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"Can I use it for my business?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Not at launch. Business accounts are planned for later in the year."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"How do I leave the waitlist?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Use the link in your confirmation email, and we forget your address."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn closing() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground relative overflow-hidden pt-16">
            <div class="pointer-events-none absolute inset-x-0 bottom-0 h-2/3" style="background:radial-gradient(60% 70% at 50% 100%, color-mix(in oklab, var(--primary) 45%, transparent), transparent 70%)" aria-hidden="true"></div>
            <div class="relative flex h-64 items-start justify-center overflow-hidden">
                <div class="-mr-10 mt-10 hidden -rotate-12 @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="mx-auto mt-4 h-24 w-40 -rotate-6 rounded-xl" style="background:linear-gradient(135deg, var(--primary), oklch(0.75 0.15 150))"></div><p class="mt-6 text-center text-lg font-bold uppercase">"Your first card"</p><p class="text-center text-[10px] text-muted-foreground">"Make your first card in a minute"</p><span class="mx-auto mt-3 block w-fit rounded-full bg-primary px-4 py-1.5 text-xs font-medium text-primary-foreground">"Create a card"</span>
                </div>
            </div></div>
                <div class="relative z-10"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <div class="flex items-center justify-between text-xs"><span class="font-medium">"Wallet"</span><span class="rounded-full bg-primary px-2 py-0.5 font-medium text-primary-foreground">"+$20 bonus"</span></div>
                    <p class="mt-3 text-2xl font-semibold tabular-nums">"$1,240.50"</p>
                    <p class="text-[10px] text-muted-foreground">"Main balance"</p>
                    <div class="mt-3 flex justify-between text-[10px]"><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=PLUS /></span>"Add"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=SEND /></span>"Send"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ARROW_DOWN /></span>"Withdraw"</span><span class="flex flex-col items-center gap-1"><span class="flex size-9 items-center justify-center rounded-full bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=ELLIPSIS /></span>"More"</span></div>
                    <p class="mt-4 text-xs font-semibold">"Transactions"</p>
                    <ul class="mt-2 grid gap-2 text-[10px]"><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=SHOPPING_BAG /></span><span class="flex-1"><span class="block font-medium">"Corner Market"</span><span class="block text-muted-foreground">"Today, 09:12"</span></span><span class="font-medium">"−$18.40"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=USER /></span><span class="flex-1"><span class="block font-medium">"From Ana"</span><span class="block text-muted-foreground">"Yesterday"</span></span><span class="font-medium">"+$60.00"</span></li><li class="flex items-center gap-2"><span class="flex size-7 items-center justify-center rounded-full bg-muted [&_svg]:size-3.5"><Icon d=PHONE /></span><span class="flex-1"><span class="block font-medium">"Phone top-up"</span><span class="block text-muted-foreground">"Mon"</span></span><span class="font-medium">"−$10.00"</span></li></ul>
                </div>
            </div></div>
                <div class="-ml-10 mt-10 hidden rotate-12 @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-xs font-semibold">"Cashback"</p><p class="mt-6 text-center text-4xl font-bold">"5%"</p><p class="text-center text-[10px] text-muted-foreground">"on every card purchase"</p><div class="mx-auto mt-6 h-24 w-40 rotate-6 rounded-xl" style="background:linear-gradient(135deg, oklch(0.55 0.18 350), oklch(0.45 0.15 320))"></div>
                </div>
            </div></div>
            </div>
            <div class="relative mx-auto flex max-w-2xl flex-col items-center px-6 pb-20 text-center">
                <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Your wallet, upgraded"</h2>
                <p class="mt-3 text-pretty text-muted-foreground">"Join the waitlist and be first in line when the app opens on iPhone and Android."</p>
                <div class="mt-6 flex flex-wrap justify-center gap-3"><Button variant=Variant::Outline class="rounded-full"><Icon d=APPLE />"App Store, soon"</Button><Button variant=Variant::Outline class="rounded-full"><Icon d=PLAY />"Google Play, soon"</Button></div>
                <p class="mt-10 text-xs text-muted-foreground">"© 2026 Galileo. All rights reserved."</p>
            </div>
        </section>
    }
    .into_any()
}
// </galileo>
