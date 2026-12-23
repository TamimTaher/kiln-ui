//! Chatly — AI Messaging App: a template, one long page. The page is `chatly()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, APPLE, CAMERA, FILE, LOCK, MAIL, MENU, MESSAGE_CIRCLE, MONITOR, PHONE, PLAY, TABLET, VIDEO, X};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::marquee::{Marquee, MarqueeContent, MarqueeItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "chatly",
    title: "Chatly",
    summary: "A landing page for a consumer messaging app with AI help: a gradient headline over a wall of phones, one of which you can tap replies on, the features in a grid, what people say, questions and the app stores.",
    examples: &[("chatly", "Chatly — AI Messaging App", "AI Messaging App", "A mobile app's landing page: an app icon and gradient headline over five phones (tap a suggested reply on the middle one), four feature cards, scrolling reviews, questions with more on request, a download panel and a footer.")],
    source: include_str!("chatly.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "chatly" => chatly().into_any(),
        _ => ().into_any(),
    }
}

// <chatly>
/// Chatly — AI Messaging App.
pub fn chatly() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.6 0.2 285);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.6 0.2 285)">
            {header()}
            {hero()}
            {features()}
            {reviews()}
            {faq()}
            {download()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="text-xl font-bold tracking-tight text-primary">"chatly"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Reviews"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Download"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Features"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Reviews"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"FAQ"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Contact"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Download"</button>
                <div class="mt-2 flex gap-2"></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    let sent = RwSignal::new(Vec::<String>::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden pb-8 pt-16">
            <div class="mx-auto flex max-w-3xl flex-col items-center px-6 text-center">
                <span class="flex size-20 items-center justify-center rounded-3xl bg-primary text-primary-foreground shadow-lg [&_svg]:size-10"><Icon d=MESSAGE_CIRCLE /></span>
                <h1 class="mt-8 text-balance text-5xl font-semibold tracking-tight @3xl:text-6xl"><span class="bg-gradient-to-r from-primary via-fuchsia-500 to-orange-400 bg-clip-text text-transparent">"Say it better, faster."</span></h1>
                <p class="mt-5 max-w-xl text-pretty text-lg text-muted-foreground">"Messages with a little help: replies drafted in your voice, and nothing anyone else can read."</p>
                <div class="mt-8 flex flex-wrap justify-center gap-3"><Button size=Size::Lg><Icon d=APPLE />"App Store"</Button><Button variant=Variant::Outline size=Size::Lg><Icon d=PLAY />"Google Play"</Button></div>
            </div>
            <div class="relative mt-16 flex items-start justify-center gap-5 px-6">
                <div class="mt-24 hidden @4xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-sm font-semibold">"Album · Lisbon"</p><div class="grid grid-cols-3 gap-1"><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))"></div><div class="aspect-square rounded-md" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div></div>
                </div>
            </div></div>
                <div class="mt-10 hidden @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-sm font-semibold">"Shared · 7"</p><div class="grid grid-cols-2 gap-2"><div class="aspect-square rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))"></div><div class="aspect-square rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))"></div><div class="aspect-square rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))"></div><div class="aspect-square rounded-xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))"></div></div><p class="text-xs font-medium">"Files"</p><p class="flex items-center gap-2 rounded-lg bg-muted px-2 py-1.5 text-[10px]"><span class="flex text-primary [&_svg]:size-3"><Icon d=FILE /></span>"trip-plan.pdf"</p><p class="flex items-center gap-2 rounded-lg bg-muted px-2 py-1.5 text-[10px]"><span class="flex text-primary [&_svg]:size-3"><Icon d=FILE /></span>"tickets.png"</p><p class="flex items-center gap-2 rounded-lg bg-muted px-2 py-1.5 text-[10px]"><span class="flex text-primary [&_svg]:size-3"><Icon d=FILE /></span>"menu.jpg"</p>
                </div>
            </div></div>
                <div class="relative z-10">
                    <div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                        <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                        <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                            <p class="text-center text-xs font-medium">"Sam"</p>
                            <p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-3 py-2 text-xs">"are we still on for dinner friday?"</p>
                            <p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-3 py-2 text-xs">"I can book the place by the river"</p>
                            {move || sent.get().into_iter().map(|reply| view! { <p class="ml-auto max-w-[80%] rounded-2xl rounded-br-md bg-primary px-3 py-2 text-xs text-primary-foreground">{reply}</p> }).collect_view()}
                            <div class="mt-auto grid gap-1.5" role="group" aria-label="Suggested replies">
                                <p class="text-[10px] uppercase tracking-wider text-muted-foreground">"Suggested"</p>
                                {["Yes! Book it 🙌", "Friday works, 8pm?", "Can we do Saturday?"]
                                    .into_iter()
                                    .map(|reply| view! { <button type="button" class="cursor-pointer rounded-full border border-primary/40 px-3 py-1.5 text-left text-xs hover:bg-primary/10" on:click=move |_| sent.update(|all| all.push(reply.to_string()))>{reply}</button> })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>
                </div>
                <div class="mt-10 hidden @3xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-center text-sm font-semibold">"How are you feeling today?"</p><div class="mx-auto mt-4 size-40 rounded-full p-4" style="background:conic-gradient(oklch(0.7 0.18 30), oklch(0.8 0.16 90), oklch(0.7 0.16 150), oklch(0.65 0.18 260), oklch(0.65 0.2 320), oklch(0.7 0.18 30))"><div class="flex size-full items-center justify-center rounded-full bg-card text-xs font-medium">"Calm"</div></div><p class="mt-4 text-center text-[10px] text-muted-foreground">"Share your mood with close friends"</p>
                </div>
            </div></div>
                <div class="mt-24 hidden @4xl:block"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                    <p class="text-sm font-semibold">"Catch up"</p><p class="text-[10px] text-muted-foreground">"Family · 214 new messages"</p><ul class="mt-2 grid gap-2 text-xs"><li class="rounded-xl bg-muted p-2">"Dinner moved to Sunday at 7."</li><li class="rounded-xl bg-muted p-2">"Mum is bringing the cake."</li><li class="rounded-xl bg-muted p-2">"Leo needs a lift from the station."</li></ul>
                </div>
            </div></div>
                <div class="pointer-events-none absolute inset-x-0 bottom-0 h-40" style="background:linear-gradient(to top, var(--background), transparent)" aria-hidden="true"></div>
            </div>
        </section>
    }
    .into_any()
}

fn features() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="mx-auto max-w-3xl text-balance text-center text-4xl font-semibold tracking-tight @3xl:text-5xl"><span class="bg-gradient-to-r from-primary via-fuchsia-500 to-orange-400 bg-clip-text text-transparent">"Small helps for every chat"</span></h2>
                <div class="mt-14 grid gap-4 @3xl:grid-cols-3">
                    <div class="overflow-hidden rounded-3xl border border-border bg-card p-6 @3xl:col-span-2">
                        <h3 class="text-lg font-semibold">"Smart replies"</h3>
                        <p class="mt-1 max-w-md text-pretty text-sm text-muted-foreground">"Three replies ready before you start typing, written the way you write."</p>
                        <div class="mt-6 grid grid-cols-3 gap-3"><p class="rounded-2xl border border-primary/40 px-3 py-2 text-center text-sm">"On my way!"</p><p class="rounded-2xl border border-primary/40 px-3 py-2 text-center text-sm">"Sounds perfect"</p><p class="rounded-2xl border border-primary/40 px-3 py-2 text-center text-sm">"Can we move it?"</p></div>
                        <div class="mt-4 grid gap-2"><p class="max-w-[80%] rounded-2xl rounded-bl-md bg-muted px-3 py-2 text-sm">"how was the interview??"</p><p class="ml-auto max-w-[80%] rounded-2xl rounded-br-md bg-primary px-3 py-2 text-sm text-primary-foreground">"Really good, they want a second chat on Monday"</p></div>
                    </div>
                    <div class="flex flex-col justify-between rounded-3xl border border-border bg-card p-6">
                        <div>
                            <h3 class="text-lg font-semibold">"Private by design"</h3>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"Encrypted end to end, with suggestions worked out on your own phone."</p>
                        </div>
                        <span class="mt-10 flex size-20 items-center justify-center rounded-3xl bg-primary/15 text-primary [&_svg]:size-10"><Icon d=LOCK /></span>
                        <p class="mt-6 text-2xl font-bold tracking-tight text-primary">"private by default"</p>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6">
                        <h3 class="text-lg font-semibold">"With you everywhere"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Pick up any chat on any device, right where you left off."</p>
                        <div class="mt-8 flex gap-3 text-primary"><span class="flex size-12 items-center justify-center rounded-2xl bg-primary/15 [&_svg]:size-6"><Icon d=PHONE /></span><span class="flex size-12 items-center justify-center rounded-2xl bg-primary/15 [&_svg]:size-6"><Icon d=TABLET /></span><span class="flex size-12 items-center justify-center rounded-2xl bg-primary/15 [&_svg]:size-6"><Icon d=MONITOR /></span></div>
                    </div>
                    <div class="grid gap-6 overflow-hidden rounded-3xl border border-border bg-card p-6 @3xl:col-span-2 @3xl:grid-cols-2">
                        <div>
                            <h3 class="text-lg font-semibold">"Photos, voice and files"</h3>
                            <p class="mt-1 text-pretty text-sm text-muted-foreground">"Albums, voice notes and files, sorted for you in each chat."</p>
                        </div>
                        <div class="grid grid-cols-2 gap-2"><div class="flex aspect-[4/3] items-end rounded-2xl p-2 text-[10px] font-medium" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))">"Photos"</div><div class="flex aspect-[4/3] items-end rounded-2xl p-2 text-[10px] font-medium" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))">"Voice notes"</div><div class="flex aspect-[4/3] items-end rounded-2xl p-2 text-[10px] font-medium" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))">"Documents"</div><div class="flex aspect-[4/3] items-end rounded-2xl p-2 text-[10px] font-medium" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))">"Polls"</div></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn reviews() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground overflow-hidden py-20">
            <h2 class="mx-auto max-w-6xl px-6 text-4xl font-semibold tracking-tight"><span class="bg-gradient-to-r from-primary via-fuchsia-500 to-orange-400 bg-clip-text text-transparent">"What people say"</span></h2>
            <Marquee label="Reviews" speed=35.0 class="mt-10">
                <MarqueeContent>
                    <MarqueeItem><p class="w-80 rounded-3xl border border-border bg-card p-6 text-pretty">"No ads, no strangers, no feed."<span class="text-primary">" Just the people I actually talk to."</span></p></MarqueeItem><MarqueeItem><p class="w-80 rounded-3xl border border-border bg-card p-6 text-pretty">"I answer my group chats in half the time."<span class="text-primary">" The suggestions are usually what I was about to say."</span></p></MarqueeItem><MarqueeItem><p class="w-80 rounded-3xl border border-border bg-card p-6 text-pretty">"The group summaries are magic."<span class="text-primary">" I catch up on 200 messages in ten seconds."</span></p></MarqueeItem><MarqueeItem><p class="w-80 rounded-3xl border border-border bg-card p-6 text-pretty">"Tone check has saved me twice this week."<span class="text-primary">" It is like a friend reading over your shoulder, kindly."</span></p></MarqueeItem><MarqueeItem><p class="w-80 rounded-3xl border border-border bg-card p-6 text-pretty">"Beautiful and calm."<span class="text-primary">" No ads, no clutter, just my people."</span></p></MarqueeItem>
                </MarqueeContent>
            </Marquee>
        </section>
    }
    .into_any()
}

fn faq() -> AnyView {
    let more = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-3xl">
                <h2 class="text-4xl font-semibold tracking-tight"><span class="bg-gradient-to-r from-primary via-fuchsia-500 to-orange-400 bg-clip-text text-transparent">"Questions, answered"</span></h2>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"Do I have to pay?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. Messaging, smart replies and encryption are free. Plus adds summaries, translation and themes for a few dollars a month."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"Who can read my messages?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Messages are encrypted end to end, and suggestions are made on your phone. We cannot read your chats."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"Does it sync between phone and laptop?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes: phone, tablet and laptop, all in sync."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"Why not just use my usual app?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"It helps you write, then gets out of the way. No ads, no feeds, no strangers."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                    <div class:hidden=move || !more.get()>
                        <Accordion default_value=vec!["q0".to_string()]>
                            <AccordionItem value="m0">
                                <AccordionTrigger>"Can I make chats look different?"</AccordionTrigger>
                                <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. Pick a theme, a chat colour and a text size for each conversation."</p></AccordionContent>
                            </AccordionItem>
                            <AccordionItem value="m1">
                                <AccordionTrigger>"What happens without signal?"</AccordionTrigger>
                                <AccordionContent><p class="text-pretty text-muted-foreground">"You can read and write offline. Messages send as soon as you are back online."</p></AccordionContent>
                            </AccordionItem>
                        </Accordion>
                    </div>
                </div>
                <div class="mt-8 flex justify-center"><Button variant=Variant::Outline on:click=move |_| more.update(|m| *m = !*m)>{move || if more.get() { "Show fewer" } else { "Show all questions" }}</Button></div>
            </div>
        </section>
    }
    .into_any()
}

fn download() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-10 overflow-hidden rounded-3xl border border-border bg-card px-8 pt-10 @3xl:grid-cols-2 @3xl:px-12">
                    <div class="pb-10">
                        <p class="text-xs font-medium uppercase tracking-wider text-muted-foreground">"Download the app"</p>
                        <h2 class="mt-3 text-balance text-4xl font-semibold tracking-tight">"Better conversations start with "<span class="bg-gradient-to-r from-primary via-fuchsia-500 to-orange-400 bg-clip-text text-transparent">"Chatly"</span></h2>
                        <div class="mt-8 flex flex-wrap gap-3"><Button size=Size::Lg><Icon d=APPLE />"App Store"</Button><Button variant=Variant::Outline size=Size::Lg><Icon d=PLAY />"Google Play"</Button></div>
                    </div>
                    <div class="mx-auto h-72 overflow-hidden"><div class="mx-auto w-64 shrink-0 rounded-[2.5rem] border-[10px] border-zinc-900 bg-card shadow-2xl dark:border-zinc-700 ">
                    <div class="mx-auto mt-2 h-1.5 w-16 rounded-full bg-muted"></div>
                    <div class="flex h-[30rem] flex-col gap-2 overflow-hidden p-3">
                        <p class="text-center text-sm font-semibold">"How are you feeling today?"</p><div class="mx-auto mt-4 size-40 rounded-full p-4" style="background:conic-gradient(oklch(0.7 0.18 30), oklch(0.8 0.16 90), oklch(0.7 0.16 150), oklch(0.65 0.18 260), oklch(0.65 0.2 320), oklch(0.7 0.18 30))"><div class="flex size-full items-center justify-center rounded-full bg-card text-xs font-medium">"Calm"</div></div><p class="mt-4 text-center text-[10px] text-muted-foreground">"Share your mood with close friends"</p>
                    </div>
                </div></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container w-full border-t border-border bg-background px-6 py-10 text-foreground">
            <div class="mx-auto grid max-w-6xl gap-6">
                <div class="flex flex-wrap items-center justify-between gap-4"><span class="text-xl font-bold tracking-tight text-primary">"chatly"</span><div class="flex flex-wrap gap-5"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Home"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></div></div>
                <div class="flex flex-wrap items-center justify-between gap-4 text-sm text-muted-foreground">
                    <p>"© 2026 Chatly Inc."</p>
                    <div class="flex items-center gap-3"><span>"Follow us"</span><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Photos"><Icon d=CAMERA /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Videos"><Icon d=VIDEO /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Community"><Icon d=MESSAGE_CIRCLE /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Email"><Icon d=MAIL /></button></div>
                </div>
            </div>
        </footer>
    }
    .into_any()
}
// </chatly>
