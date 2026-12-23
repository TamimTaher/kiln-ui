//! MeetingIQ — AI Sales Meeting Assistant: a template, one long page. The page is `meeting_iq()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, BELL, BLOCKS, CALENDAR, CAMERA, CIRCLE_CHECK, CLOCK, FILE_TEXT, MENU, MESSAGE_CIRCLE, MESSAGE_SQUARE, SEARCH, TRENDING_UP, USERS, X, ZAP};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::Badge;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "meeting-iq",
    title: "MeetingIQ",
    summary: "A landing page for an AI assistant that prepares salespeople for meetings: a beta sign-up, the tools it works with, three steps, four benefits, what reps say, questions and a look at it in a calendar.",
    examples: &[("meeting-iq", "MeetingIQ — AI Sales Meeting Assistant", "AI Sales Meeting Assistant", "A SaaS landing page: a bordered floating menu, a beta sign-up with three promises, a strip of tools, three steps you can switch between, four benefits, reviews with more on request, questions, a calendar preview and a coloured footer with a second sign-up.")],
    source: include_str!("meeting_iq.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "meeting-iq" => meeting_iq().into_any(),
        _ => ().into_any(),
    }
}

// <meeting-iq>
/// MeetingIQ — AI Sales Meeting Assistant.
pub fn meeting_iq() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.62 0.17 240);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.62 0.17 240)">
            {header()}
            {hero()}
            {tools()}
            {process()}
            {benefits()}
            {reviews()}
            {faq()}
            {preview()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="bg-background px-4 pt-4">
            <nav aria-label="Main" class="mx-auto flex h-14 max-w-5xl items-center gap-6 rounded-full border-2 border-foreground bg-card px-3 pl-5">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-full bg-foreground text-background [&_svg]:size-4"><Icon d=ZAP /></span>"MeetingIQ"</span>
                <div class="hidden flex-1 items-center justify-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Process"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Benefits"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Reviews"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"FAQ"</button></div>
                <span class="ml-auto hidden @3xl:ml-0 @3xl:block"><Button size=Size::Sm class="rounded-full">"Start now"</Button></span>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto rounded-full @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto mt-2 grid max-w-5xl gap-1 rounded-2xl border-2 border-foreground bg-card p-2 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Process"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Benefits"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Reviews"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"FAQ"</button>
                <div class="mt-2"><Button size=Size::Sm class="rounded-full">"Start now"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    let (email, place) = (RwSignal::new(String::new()), RwSignal::new(None::<u32>));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 pb-16 pt-20">
            <div class="mx-auto flex max-w-3xl flex-col items-center text-center">
                <span class="flex items-center gap-2 rounded-full border border-border bg-card py-1 pl-1 pr-3 text-sm"><Badge class="rounded-full">"Beta"</Badge>"Get early access"<span class="flex shrink-0  [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /></span></span>
                <h1 class="mt-6 text-balance text-5xl font-semibold tracking-tight @3xl:text-7xl">"Walk into every sales call prepared"</h1>
                <p class="mt-5 max-w-xl text-pretty text-lg text-muted-foreground">"An AI assistant that researches each prospect and hands you the brief before the meeting starts."</p>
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
                                        place.set(Some(412));
                                    }
                                }>

                                    <Input attr:id="meetingiq-email" attr:r#type="email" attr:required=true attr:aria-label="Email" attr:placeholder="you@company.com" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                                    <Button attr:r#type="submit">"Get beta access"</Button>
                                </form>
                                <p class="mt-2 text-xs text-muted-foreground">"Free during the beta. No card."</p>
                            }.into_any(),
                        }}
                    </div>
                </div>
                <ul class="mt-10 flex flex-wrap justify-center gap-x-8 gap-y-3 text-sm text-muted-foreground"><li class="flex items-center gap-2"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=ZAP /></span>"Finds the calls that matter"</li><li class="flex items-center gap-2"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=ZAP /></span>"Knows what your CRM knows"</li><li class="flex items-center gap-2"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=ZAP /></span>"Briefs you where you already chat"</li></ul>
            </div>
        </section>
    }
    .into_any()
}

fn tools() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-10">
            <div class="mx-auto w-full max-w-5xl">
                <p class="text-center text-sm text-muted-foreground">"Works with the tools you already use, no setup headaches"</p>
                <div class="mt-6 flex flex-wrap items-center justify-center gap-x-10 gap-y-4"><span class="flex items-center gap-2 text-lg font-semibold tracking-tight"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=MESSAGE_SQUARE /></span>"Team chat"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=USERS /></span>"CRM"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=SEARCH /></span>"Lead data"</span><span class="flex items-center gap-2 text-lg font-semibold tracking-tight"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=CALENDAR /></span>"Calendar"</span></div>
            </div>
        </section>
    }
    .into_any()
}

fn process() -> AnyView {
    let step = RwSignal::new(0usize);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Three steps, none of them yours"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Plug it in once and the prep happens on its own."</p>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-3">
                    <button type="button" class="flex cursor-pointer flex-col rounded-3xl border border-border p-6 text-left transition-colors" class:bg-primary={move || step.get() == 0} class:text-primary-foreground={move || step.get() == 0} class:bg-card={move || step.get() != 0} aria-pressed={move || (step.get() == 0).to_string()} on:click=move |_| step.set(0)>
                        <span class="flex [&_svg]:size-6"><Icon d=CALENDAR /></span>
                        <span class="mt-4 text-xl font-semibold">"Plug in your calendar"</span>
                        <span class="mt-2 max-w-sm text-pretty text-sm opacity-80">"Link your work calendar and MeetingIQ finds every sales call coming up. Nothing to tag, nothing to type."</span>
                    </button>
                    <button type="button" class="flex cursor-pointer flex-col rounded-3xl border border-border p-6 text-left transition-colors" class:bg-primary={move || step.get() == 1} class:text-primary-foreground={move || step.get() == 1} class:bg-card={move || step.get() != 1} aria-pressed={move || (step.get() == 1).to_string()} on:click=move |_| step.set(1)>
                        <span class="flex [&_svg]:size-6"><Icon d=SEARCH /></span>
                        <span class="mt-4 text-xl font-semibold">"We do the homework"</span>
                        <span class="mt-2 max-w-sm text-pretty text-sm opacity-80">"Your CRM, their website, recent news and past emails, pulled together into what matters for this call."</span>
                    </button>
                    <button type="button" class="flex cursor-pointer flex-col rounded-3xl border border-border p-6 text-left transition-colors" class:bg-primary={move || step.get() == 2} class:text-primary-foreground={move || step.get() == 2} class:bg-card={move || step.get() != 2} aria-pressed={move || (step.get() == 2).to_string()} on:click=move |_| step.set(2)>
                        <span class="flex [&_svg]:size-6"><Icon d=BELL /></span>
                        <span class="mt-4 text-xl font-semibold">"Read one page"</span>
                        <span class="mt-2 max-w-sm text-pretty text-sm opacity-80">"Thirty minutes before the call, a one-page brief lands in your team chat: who, why now, and what to ask."</span>
                    </button>
                </div>
                <div class="mt-4 overflow-hidden rounded-3xl border border-border bg-card">
                    {move || match step.get() {
                        0 => view! { <div class="grid text-xs @3xl:grid-cols-[11rem_1fr]">
                    <aside class="hidden border-r border-border p-3 @3xl:block">
                        <span class="inline-flex rounded-full bg-muted px-3 py-1.5 font-medium">"+ Create"</span>
                        <p class="mt-4 font-medium">"June 2026"</p>
                        <div class="mt-2 grid grid-cols-7 gap-1 text-center text-muted-foreground"><span class="">"1"</span><span class="">"2"</span><span class="">"3"</span><span class="">"4"</span><span class="">"5"</span><span class="">"6"</span><span class="">"7"</span><span class="">"8"</span><span class="">"9"</span><span class="">"10"</span><span class="">"11"</span><span class="">"12"</span><span class="">"13"</span><span class="">"14"</span><span class="">"15"</span><span class="">"16"</span><span class="">"17"</span><span class="rounded-full bg-primary text-primary-foreground">"18"</span><span class="">"19"</span><span class="">"20"</span><span class="">"21"</span><span class="">"22"</span><span class="">"23"</span><span class="">"24"</span><span class="">"25"</span><span class="">"26"</span><span class="">"27"</span><span class="">"28"</span></div>
                    </aside>
                    <div class="grid grid-cols-5">
                        <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Mon"</p><p class="text-center text-lg font-semibold">"15"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"Pipeline review"</p></div>
                        <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Tue"</p><p class="text-center text-lg font-semibold">"16"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Call: Northline"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"Team lunch"</p></div>
                        <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Wed"</p><p class="text-center text-lg font-semibold">"17"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Demo: Quanta"</p></div>
                        <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Thu"</p><p class="text-center text-lg font-semibold">"18"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Call: Halcyon"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"1:1 with Ana"</p></div>
                        <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Fri"</p><p class="text-center text-lg font-semibold">"19"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Renewal: Kestrel"</p></div>
                    </div>
                </div> }.into_any(),
                        1 => view! {
                            <div class="grid gap-4 p-6 @3xl:grid-cols-[auto_1fr]">
                                <Avatar class="size-16"><AvatarFallback>"JR"</AvatarFallback></Avatar>
                                <div>
                                    <p class="text-lg font-semibold">"Jamie Reyes · Head of Ops, Northline"</p>
                                    <div class="mt-3 grid gap-2 text-sm @2xl:grid-cols-3">
                                        <p class="rounded-xl bg-muted p-3"><span class="block text-xs text-muted-foreground">"Company"</span>"240 people, raised a Series B in May"</p>
                                        <p class="rounded-xl bg-muted p-3"><span class="block text-xs text-muted-foreground">"Last contact"</span>"Asked about pricing for 50 seats"</p>
                                        <p class="rounded-xl bg-muted p-3"><span class="block text-xs text-muted-foreground">"In the news"</span>"Opening a Lisbon office"</p>
                                    </div>
                                </div>
                            </div>
                        }.into_any(),
                        _ => view! {
                            <div class="p-6">
                                <div class="max-w-lg rounded-2xl border border-border bg-background p-4 text-sm">
                                    <p class="flex items-center gap-2 font-semibold"><span class="flex size-6 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-3.5"><Icon d=ZAP /></span>"MeetingIQ · in 30 minutes: Northline"</p>
                                    <ul class="mt-3 grid gap-1.5 text-muted-foreground">
                                        <li>"Why now: Series B in May, hiring 40 people."</li>
                                        <li>"Watch for: they asked about 50 seats in March."</li>
                                        <li>"Ask: who owns onboarding for the new office?"</li>
                                    </ul>
                                </div>
                            </div>
                        }.into_any(),
                    }}
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn benefits() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-5xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Built for people who sell"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Ahead of every call, with research done before you think of it."</p>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-2">
                    <div class="rounded-3xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=FILE_TEXT /></span>
                        <h3 class="mt-4 text-lg font-semibold">"No more pre-call digging"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"No more digging for details before a call. The brief has the facts that matter, and nothing else."</p>
                        <div class="mt-5"><Button size=Size::Sm class="rounded-full">"Try it"</Button></div>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=CLOCK /></span>
                        <h3 class="mt-4 text-lg font-semibold">"On time, every time"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"The brief arrives half an hour before each meeting, where you already read messages."</p>
                        <div class="mt-5"><Button size=Size::Sm class="rounded-full">"Try it"</Button></div>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=BLOCKS /></span>
                        <h3 class="mt-4 text-lg font-semibold">"Fits what you use"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Your calendar, your CRM and your team chat, connected in five minutes."</p>
                        <div class="mt-5"><Button size=Size::Sm class="rounded-full">"Try it"</Button></div>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6">
                        <span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=TRENDING_UP /></span>
                        <h3 class="mt-4 text-lg font-semibold">"Made for teams that sell"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Managers see what each rep walks in with, and new reps ramp up in weeks."</p>
                        <div class="mt-5"><Button size=Size::Sm class="rounded-full">"Try it"</Button></div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn reviews() -> AnyView {
    let more = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"From the sales floor"</h2>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-3">
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"JH"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Jo Hansen"</span><span class="block text-muted-foreground">"@johansen"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"I used to spend twenty minutes googling before each call. Now I read one page and walk in ready."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#salesprep #meetingprep"</p>
                    </figure>
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"SM"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Steve Mensah"</span><span class="block text-muted-foreground">"@stevesells"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"The 'what to ask' section is the best part. Two of my last three deals started with one of its questions."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#closing #meetingprep"</p>
                    </figure>
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"RK"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Ruth Klein"</span><span class="block text-muted-foreground">"@ruthk"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"Our new reps sound like they have been here a year. That is the whole review."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#onboarding #meetingprep"</p>
                    </figure>
                </div>
                <div class="mt-4 grid gap-4 @3xl:grid-cols-3" class:hidden=move || !more.get()>
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"DO"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Dan Ortiz"</span><span class="block text-muted-foreground">"@danortiz"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"It noticed a prospect had just raised money and told me to pitch the bigger plan. It worked."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#upsell #meetingprep"</p>
                    </figure>
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"PL"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Peter Lowe"</span><span class="block text-muted-foreground">"@plowe"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"Set up in five minutes and it has not missed a meeting since."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#easy #meetingprep"</p>
                    </figure>
                    <figure class="rounded-2xl border border-border bg-card p-5">
                        <figcaption class="flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"JA"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Jane Abara"</span><span class="block text-muted-foreground">"@janeab"</span></span></figcaption>
                        <blockquote class="mt-3 text-pretty text-sm">"I forward the brief to my manager before big calls. Saves us both a meeting."</blockquote>
                        <p class="mt-3 text-sm text-primary">"#teamwork #meetingprep"</p>
                    </figure>
                </div>
                <div class="mt-8 flex justify-center"><Button class="rounded-full" on:click=move |_| more.update(|m| *m = !*m)>{move || if more.get() { "View fewer" } else { "View more" }}</Button></div>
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
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Before you sign up"</h2>
                </div>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"Where does the research come from?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Your CRM, your past emails with the prospect, their website and public news. Nothing you have not already got access to."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"What does it plug into?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"The common calendars, CRMs and team chats. If yours is missing, tell us and we will add it."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"Where do I read the brief?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"As a message in your team chat thirty minutes before the call, and by email if you prefer."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"How long is setup?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Connect your calendar and CRM. That is it."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"What does it cost during the beta?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Nothing, for the whole beta."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"Our CRM is home-made. Is that a problem?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Usually, yes. We will connect it with you during the beta."</p></AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn preview() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto max-w-2xl text-center">
                    <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-6xl">"Less homework."<br />"More closed deals."</h2>
                    <p class="mt-3 text-muted-foreground">"One page before every call, written for you."</p>
                    <div class="mt-8"><Button class="rounded-full">"Get your first brief"<Icon d=ARROW_RIGHT /></Button></div>
                </div>
                <div class="mt-12">
                    <div class="overflow-hidden rounded-xl border border-border bg-card shadow-lg ">
                        <div class="flex items-center gap-2 border-b border-border px-4 py-2.5">
                            <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                            <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                            <span class="size-2.5 rounded-full bg-muted-foreground/30"></span>
                            <span class="ml-3 flex-1 truncate rounded-md bg-muted px-3 py-1 text-center font-mono text-xs text-muted-foreground">"calendar.example.com"</span>
                        </div>
                        <div class="grid text-xs @3xl:grid-cols-[11rem_1fr]">
                            <aside class="hidden border-r border-border p-3 @3xl:block">
                                <span class="inline-flex rounded-full bg-muted px-3 py-1.5 font-medium">"+ Create"</span>
                                <p class="mt-4 font-medium">"June 2026"</p>
                                <div class="mt-2 grid grid-cols-7 gap-1 text-center text-muted-foreground"><span class="">"1"</span><span class="">"2"</span><span class="">"3"</span><span class="">"4"</span><span class="">"5"</span><span class="">"6"</span><span class="">"7"</span><span class="">"8"</span><span class="">"9"</span><span class="">"10"</span><span class="">"11"</span><span class="">"12"</span><span class="">"13"</span><span class="">"14"</span><span class="">"15"</span><span class="">"16"</span><span class="">"17"</span><span class="rounded-full bg-primary text-primary-foreground">"18"</span><span class="">"19"</span><span class="">"20"</span><span class="">"21"</span><span class="">"22"</span><span class="">"23"</span><span class="">"24"</span><span class="">"25"</span><span class="">"26"</span><span class="">"27"</span><span class="">"28"</span></div>
                            </aside>
                            <div class="grid grid-cols-5">
                                <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Mon"</p><p class="text-center text-lg font-semibold">"15"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"Pipeline review"</p></div>
                                <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Tue"</p><p class="text-center text-lg font-semibold">"16"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Call: Northline"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"Team lunch"</p></div>
                                <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Wed"</p><p class="text-center text-lg font-semibold">"17"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Demo: Quanta"</p></div>
                                <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Thu"</p><p class="text-center text-lg font-semibold">"18"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Call: Halcyon"</p><p class="mt-2 rounded-md px-2 py-1 bg-muted">"1:1 with Ana"</p></div>
                                <div class="min-h-64 border-r border-border p-2 last:border-r-0"><p class="text-center text-muted-foreground">"Fri"</p><p class="text-center text-lg font-semibold">"19"</p><p class="mt-2 rounded-md px-2 py-1 bg-primary text-primary-foreground">"Renewal: Kestrel"</p></div>
                            </div>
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
                <div class="flex flex-col gap-6 @3xl:flex-row @3xl:items-end @3xl:justify-between">
                    <div>
                        <h2 class="max-w-lg text-balance text-4xl font-semibold tracking-tight">"Every call, already researched"</h2>
                        <p class="mt-2 opacity-80">"You sell. It reads up."</p>
                    </div>
                    <Button variant=Variant::Secondary class="rounded-full">"Free beta access"</Button>
                </div>
                <div class="mt-12 flex flex-wrap items-center justify-between gap-6 border-t border-primary-foreground/20 pt-6">
                    <span class="flex items-center gap-2 font-semibold"><span class="flex size-7 items-center justify-center rounded-full bg-primary-foreground text-primary [&_svg]:size-4"><Icon d=ZAP /></span>"MeetingIQ"</span>
                    <div class="flex flex-wrap gap-6"><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Process"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Benefits"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"Reviews"</button><button type="button" class="cursor-pointer text-sm opacity-80 hover:opacity-100">"FAQ"</button></div>
                    <div class="flex gap-3"><button type="button" class="flex cursor-pointer opacity-80 hover:opacity-100 [&_svg]:size-4" aria-label="Community"><Icon d=MESSAGE_CIRCLE /></button><button type="button" class="flex cursor-pointer opacity-80 hover:opacity-100 [&_svg]:size-4" aria-label="Photos"><Icon d=CAMERA /></button></div>
                </div>
                <div class="mt-6 flex flex-wrap justify-between gap-3 text-sm opacity-80"><p>"© 2026 MeetingIQ"</p><div class="flex gap-4"><button type="button" class="cursor-pointer">"Privacy"</button><button type="button" class="cursor-pointer">"Terms"</button></div></div>
            </div>
        </footer>
    }
    .into_any()
}
// </meeting-iq>
