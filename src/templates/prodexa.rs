//! Prodexa — Productivity SaaS: a template, one long page. The page is `prodexa()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_RIGHT, CALENDAR, CHART_COLUMN, CHECK, CIRCLE_CHECK, CIRCLE_X, CLOCK, CLOUD, CREDIT_CARD, FILE_TEXT, FLAG, FOLDER, FOLDER_GIT, HARD_DRIVE, HOUSE, INBOX, LAYOUT_DASHBOARD, LIST, LOCK, MAIL, MENU, MESSAGE_SQUARE, MOUSE_POINTER_2, PALETTE, PAUSE, PIE_CHART, PLAY, ROTATE_CCW, STAR, USERS, USER_PLUS, VIDEO, X, ZAP};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "prodexa",
    title: "Prodexa",
    summary: "A landing page for a task and planning tool: a hero with teammates' cursors, a working dashboard with a to-do list and a time tracker, the features in a bento, integrations, what people say, plans, questions and a closing call.",
    examples: &[("prodexa", "Prodexa — Productivity SaaS", "Productivity SaaS", "A productivity SaaS page: a dotted hero with named cursors, three problems it solves above a dashboard you can use (tick tasks, start and stop the timer), four feature cards, fourteen integrations, a wall of quotes, three plans with a yearly switch, questions, a call to try it and a footer.")],
    source: include_str!("prodexa.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "prodexa" => prodexa().into_any(),
        _ => ().into_any(),
    }
}

// <prodexa>
/// Prodexa — Productivity SaaS.
pub fn prodexa() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.66 0.15 232);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.66 0.15 232)">
            {header()}
            {hero()}
            {dashboard()}
            {features()}
            {integrations()}
            {quotes()}
            {pricing()}
            {faq()}
            {closing()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=LAYOUT_DASHBOARD /></span>"Prodexa"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Solutions"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Integrations"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Changelog"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button variant=Variant::Ghost size=Size::Sm>"Sign in"</Button><Button size=Size::Sm>"Get a free demo"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Features"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Solutions"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Integrations"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Changelog"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button>
                <div class="mt-2 flex gap-2"><Button variant=Variant::Ghost size=Size::Sm>"Sign in"</Button><Button size=Size::Sm>"Get a free demo"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn hero() -> AnyView {
    view! {
        <section data-block="" class="@container relative w-full overflow-hidden bg-background px-6 py-28 text-foreground" style="background-image:radial-gradient(var(--border) 1px, transparent 1px);background-size:20px 20px">
            <span class="absolute left-[12%] top-24 hidden items-start gap-1 @3xl:flex" aria-hidden="true"><span class="flex [&_svg]:size-4" style="color:var(--chart-1)"><Icon d=MOUSE_POINTER_2 /></span><span class="mt-3 rounded-md px-2 py-0.5 text-xs font-medium text-white" style="background:var(--chart-1)">"Amara"</span></span>
            <span class="absolute right-[14%] top-36 hidden items-start gap-1 @3xl:flex" aria-hidden="true"><span class="flex [&_svg]:size-4" style="color:var(--chart-2)"><Icon d=MOUSE_POINTER_2 /></span><span class="mt-3 rounded-md px-2 py-0.5 text-xs font-medium text-white" style="background:var(--chart-2)">"Duke"</span></span>
            <span class="absolute right-[10%] bottom-28 hidden items-start gap-1 @3xl:flex" aria-hidden="true"><span class="flex [&_svg]:size-4" style="color:var(--chart-4)"><Icon d=MOUSE_POINTER_2 /></span><span class="mt-3 rounded-md px-2 py-0.5 text-xs font-medium text-white" style="background:var(--chart-4)">"Alan"</span></span>
            <span class="absolute left-[18%] bottom-16 hidden items-start gap-1 @3xl:flex" aria-hidden="true"><span class="flex [&_svg]:size-4" style="color:var(--chart-3)"><Icon d=MOUSE_POINTER_2 /></span><span class="mt-3 rounded-md px-2 py-0.5 text-xs font-medium text-white" style="background:var(--chart-3)">"Derek"</span></span>
            <div class="relative mx-auto flex max-w-3xl flex-col items-center text-center">
                <span class="flex size-14 items-center justify-center rounded-2xl border border-border bg-card text-primary shadow-sm [&_svg]:size-7"><Icon d=LAYOUT_DASHBOARD /></span>
                <h1 class="mt-8 text-balance text-5xl font-semibold tracking-tight @3xl:text-7xl">"Every task and plan"<span class="block text-muted-foreground">"on one calm screen"</span></h1>
                <p class="mt-5 max-w-xl text-pretty text-lg text-muted-foreground">"Run your tasks and your team's week from one calm screen."</p>
                <div class="mt-8"><Button size=Size::Lg>"Get a free demo"</Button></div>
            </div>
        </section>
    }
    .into_any()
}

fn dashboard() -> AnyView {
    let tasks = [("Send the brand deck to Halcyon", "Sales", "10:00"), ("Review the Q3 roadmap", "Planning", "11:30"), ("Ship the onboarding fix", "Product", "14:00"), ("Prepare Thursday's demo", "Sales", "16:00")];
    let done = RwSignal::new(vec![true, false, false, false]);
    // The time tracker counts up while it runs.
    let (seconds, running) = (RwSignal::new(4 * 3_600 + 21 * 60 + 58u64), RwSignal::new(true));
    let handle = set_interval_with_handle(
        move || {
            if running.try_get_untracked().unwrap_or(false) {
                let _ = seconds.try_update(|s| *s += 1);
            }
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
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <h2 class="mx-auto max-w-2xl text-balance text-center text-4xl font-semibold tracking-tight @3xl:text-5xl">"Fix the things that slow your team down"</h2>
                <div class="mt-12 grid gap-8 @3xl:grid-cols-3">
                    <div class="border-t border-border pt-6"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=USERS /></span><p class="mt-4 text-pretty">"Everyone sees the same plan, with shared tasks and updates as they happen."</p></div>
                    <div class="border-t border-border pt-6"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=CLOCK /></span><p class="mt-4 text-pretty">"Time tracked against each task, so estimates get better every week."</p></div>
                    <div class="border-t border-border pt-6"><span class="flex shrink-0 text-primary [&_svg]:size-6"><Icon d=ZAP /></span><p class="mt-4 text-pretty">"Reminders and handoffs happen on their own, so nothing waits on a message."</p></div>
                </div>
                <div class="mt-14 rounded-3xl bg-primary p-2 @3xl:p-4">
                    <div class="grid overflow-hidden rounded-2xl bg-background text-left @3xl:grid-cols-[12rem_1fr]">
                        <aside class="hidden border-r border-border p-4 @3xl:block">
                            <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=LAYOUT_DASHBOARD /></span>"Prodexa"</span>
                            <ul class="mt-6 grid gap-0.5 text-sm"><li class="flex items-center gap-2 rounded-md px-2 py-1.5 bg-muted font-medium"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=HOUSE /></span>"Home"</li><li class="flex items-center gap-2 rounded-md px-2 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span>"My tasks"</li><li class="flex items-center gap-2 rounded-md px-2 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=INBOX /></span>"Inbox"</li><li class="flex items-center gap-2 rounded-md px-2 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHART_COLUMN /></span>"Reporting"</li><li class="flex items-center gap-2 rounded-md px-2 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=FOLDER /></span>"Portfolios"</li><li class="flex items-center gap-2 rounded-md px-2 py-1.5 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=FLAG /></span>"Goals"</li></ul>
                            <p class="mt-6 text-xs font-medium uppercase tracking-wider text-muted-foreground">"Workspace"</p>
                            <ul class="mt-2 grid gap-0.5 text-sm text-muted-foreground"><li class="flex items-center gap-2 px-2 py-1.5"><span class="size-2 rounded-sm" style="background:var(--chart-1)"></span>"Brand refresh"</li><li class="flex items-center gap-2 px-2 py-1.5"><span class="size-2 rounded-sm" style="background:var(--chart-2)"></span>"Marketing"</li><li class="flex items-center gap-2 px-2 py-1.5"><span class="size-2 rounded-sm" style="background:var(--chart-3)"></span>"Product launch"</li><li class="flex items-center gap-2 px-2 py-1.5"><span class="size-2 rounded-sm" style="background:var(--chart-4)"></span>"Hiring"</li></ul>
                        </aside>
                        <div class="min-w-0 p-4 @3xl:p-6">
                            <div class="flex flex-wrap items-center justify-between gap-3">
                                <p class="text-2xl font-semibold tracking-tight">"Morning, Leo"</p>
                                <Button variant=Variant::Outline size=Size::Sm>"Customize"</Button>
                            </div>
                            <div class="mt-4 grid gap-4 @4xl:grid-cols-4">
                                <div class="rounded-2xl border border-border bg-card p-4 @4xl:col-span-2">
                                    <div class="flex items-center justify-between">
                                        <p class="font-semibold">"To-do list"</p>
                                        <p class="text-xs tabular-nums text-muted-foreground" role="status">{move || format!("{} of {} done", done.with(|all| all.iter().filter(|on| **on).count()), tasks.len())}</p>
                                    </div>
                                    <ul class="mt-3 grid gap-1">
                                        {tasks
                                            .into_iter()
                                            .enumerate()
                                            .map(|(i, (task, tag, due))| {
                                                let id = format!("prodexa-task-{i}");
                                                view! {
                                                    <li class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-muted">
                                                        <Checkbox id=id.clone() checked=Signal::derive(move || done.with(|all| all[i])) on_checked_change=Callback::new(move |on| done.update(|all| all[i] = on)) />
                                                        <label for=id class="flex-1 cursor-pointer text-sm" class:line-through=move || done.with(|all| all[i]) class:text-muted-foreground=move || done.with(|all| all[i])>{task}</label>
                                                        <Badge variant=BadgeVariant::Secondary class="hidden @md:inline-flex">{tag}</Badge>
                                                        <span class="w-12 text-right text-xs text-muted-foreground">{due}</span>
                                                    </li>
                                                }
                                            })
                                            .collect_view()}
                                    </ul>
                                </div>
                                <div class="flex flex-col rounded-2xl border border-border bg-card p-4">
                                    <p class="font-semibold">"Time tracker"</p>
                                    <p class="mt-4 text-center font-mono text-4xl font-semibold tabular-nums" role="timer" aria-live="off">{move || { let s = seconds.get(); format!("{:02}:{:02}:{:02}", s / 3_600, s / 60 % 60, s % 60) }}</p>
                                    <div class="mt-4 flex justify-center gap-2">
                                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full bg-muted [&_svg]:size-4" aria-label={move || if running.get() { "Pause" } else { "Start" }} on:click=move |_| running.update(|on| *on = !*on)>{move || if running.get() { view! { <Icon d=PAUSE /> }.into_any() } else { view! { <Icon d=PLAY /> }.into_any() }}</button>
                                        <button type="button" class="flex size-10 cursor-pointer items-center justify-center rounded-full bg-muted [&_svg]:size-4" aria-label="Stop and reset" on:click=move |_| { running.set(false); seconds.set(0); }><Icon d=ROTATE_CCW /></button>
                                    </div>
                                </div>
                                <div class="flex items-center gap-4 rounded-2xl border border-border bg-card p-4">
                                    <svg viewBox="0 0 120 120" class="size-28 shrink-0 -rotate-90" role="img" aria-label="Activity: 29 of 40, 8 of 12 and 4 of 7 done"><circle cx="60" cy="60" r="50" fill="none" class="stroke-muted" stroke-width="9" /><circle cx="60" cy="60" r="50" fill="none" class="stroke-primary" stroke-width="9" stroke-linecap="round" stroke-dasharray="227.8 314.2" /><circle cx="60" cy="60" r="37" fill="none" class="stroke-muted" stroke-width="9" /><circle cx="60" cy="60" r="37" fill="none" class="stroke-primary" stroke-width="9" stroke-linecap="round" stroke-dasharray="155.0 232.5" /><circle cx="60" cy="60" r="24" fill="none" class="stroke-muted" stroke-width="9" /><circle cx="60" cy="60" r="24" fill="none" class="stroke-primary" stroke-width="9" stroke-linecap="round" stroke-dasharray="86.2 150.8" /></svg>
                                    <ul class="grid gap-1 text-xs"><li><span class="block text-muted-foreground">"Tasks done"</span><span class="font-semibold tabular-nums">"29/40"</span></li><li><span class="block text-muted-foreground">"Goals hit"</span><span class="font-semibold tabular-nums">"8/12"</span></li><li><span class="block text-muted-foreground">"Reviews"</span><span class="font-semibold tabular-nums">"4/7"</span></li></ul>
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

fn features() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-col items-center text-center">
                    <Badge variant=BadgeVariant::Outline>"Features"</Badge>
                    <h2 class="mt-4 text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"One tool instead of five"</h2>
                    <p class="mt-3 text-muted-foreground">"Tasks, time and files together."</p>
                </div>
                <div class="mt-12 grid gap-4 @3xl:grid-cols-5">
                    <div class="rounded-3xl border border-border bg-card p-6 @3xl:col-span-2">
                        <div class="rounded-2xl border border-border bg-background p-4 text-sm">
                            <p class="text-xs font-medium text-muted-foreground">"Brand refresh · members"</p>
                            <p class="mt-3 flex items-center gap-2 text-primary [&_svg]:size-4"><Icon d=USER_PLUS />"Invite members"</p>
                            <p class="mt-3 flex items-center gap-2"><Avatar class="size-7"><AvatarFallback>"AR"</AvatarFallback></Avatar>"Ana Ruiz"</p><p class="mt-3 flex items-center gap-2"><Avatar class="size-7"><AvatarFallback>"JO"</AvatarFallback></Avatar>"Jon Ode"</p>
                        </div>
                        <h3 class="mt-6 text-lg font-semibold">"Work together without the noise"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Share tasks, comment in place and see progress as it happens."</p>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6 @3xl:col-span-3">
                        <div class="grid gap-2 rounded-2xl border border-border bg-background p-4 text-sm">
                            <p class="text-xs font-medium text-muted-foreground">"This week's meetings"</p>
                            <p class="flex items-center gap-3 rounded-lg bg-muted px-3 py-2"><span class="w-10 text-center"><span class="block text-xs text-muted-foreground">"Tue"</span><span class="block font-semibold">"17"</span></span><span class="flex-1">"Campaign kick-off"</span><span class="rounded-md bg-primary px-2 py-0.5 text-xs text-primary-foreground">"10:00"</span></p><p class="flex items-center gap-3 rounded-lg bg-muted px-3 py-2"><span class="w-10 text-center"><span class="block text-xs text-muted-foreground">"Wed"</span><span class="block font-semibold">"18"</span></span><span class="flex-1">"Client check-in"</span><span class="rounded-md bg-primary px-2 py-0.5 text-xs text-primary-foreground">"13:00"</span></p><p class="flex items-center gap-3 rounded-lg bg-muted px-3 py-2"><span class="w-10 text-center"><span class="block text-xs text-muted-foreground">"Thu"</span><span class="block font-semibold">"19"</span></span><span class="flex-1">"Team retro"</span><span class="rounded-md bg-primary px-2 py-0.5 text-xs text-primary-foreground">"16:30"</span></p>
                        </div>
                        <h3 class="mt-6 text-lg font-semibold">"Time, planned"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Timers, reminders and a schedule that knows what each task needs."</p>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6 @3xl:col-span-3">
                        <div class="grid grid-cols-3 gap-2 rounded-2xl border border-border bg-background p-4 text-xs">
                            <div class="grid content-start gap-2"><p class="font-medium text-muted-foreground">"To do"</p><p class="rounded-lg border border-border bg-card p-2">"Campaign ideas"</p><p class="rounded-lg border border-border bg-card p-2">"Hero copy"</p></div><div class="grid content-start gap-2"><p class="font-medium text-muted-foreground">"In progress"</p><p class="rounded-lg border border-border bg-card p-2">"New logo"</p><p class="rounded-lg border border-border bg-card p-2">"Pricing page"</p></div><div class="grid content-start gap-2"><p class="font-medium text-muted-foreground">"Done"</p><p class="rounded-lg border border-border bg-card p-2">"Brand audit"</p></div>
                        </div>
                        <h3 class="mt-6 text-lg font-semibold">"Tasks you can follow"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"A board, a list or a timeline: the same tasks, seen the way you need."</p>
                    </div>
                    <div class="rounded-3xl border border-border bg-card p-6 @3xl:col-span-2">
                        <div class="grid grid-cols-2 gap-2 rounded-2xl border border-border bg-background p-4 text-xs"><div class="flex h-16 flex-col items-center justify-center gap-1 rounded-lg bg-muted"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CLOCK /></span>"Timer"</div><div class="flex h-16 flex-col items-center justify-center gap-1 rounded-lg bg-muted"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CALENDAR /></span>"Calendar"</div><div class="flex h-16 flex-col items-center justify-center gap-1 rounded-lg bg-muted"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=LIST /></span>"Tasks"</div><div class="flex h-16 flex-col items-center justify-center gap-1 rounded-lg bg-muted"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=PIE_CHART /></span>"Goals"</div></div>
                        <h3 class="mt-6 text-lg font-semibold">"Workspaces your way"</h3>
                        <p class="mt-1 text-pretty text-sm text-muted-foreground">"Pick the widgets, the views and the colours for every team."</p>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn integrations() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Plays well with your other apps"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Tasks come in from fourteen kinds of app, and updates go back out."</p>
                </div>
                <div class="mt-12 grid grid-cols-3 gap-3 @2xl:grid-cols-5 @4xl:grid-cols-7">
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=CALENDAR /></span><span class="text-xs text-muted-foreground">"Calendar"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=MAIL /></span><span class="text-xs text-muted-foreground">"Mail"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=MESSAGE_SQUARE /></span><span class="text-xs text-muted-foreground">"Chat"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=FILE_TEXT /></span><span class="text-xs text-muted-foreground">"Docs"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=FOLDER_GIT /></span><span class="text-xs text-muted-foreground">"Code hosting"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=PALETTE /></span><span class="text-xs text-muted-foreground">"Design files"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=VIDEO /></span><span class="text-xs text-muted-foreground">"Video calls"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=USERS /></span><span class="text-xs text-muted-foreground">"CRM"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=HARD_DRIVE /></span><span class="text-xs text-muted-foreground">"Storage"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=LIST /></span><span class="text-xs text-muted-foreground">"Forms"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=CHART_COLUMN /></span><span class="text-xs text-muted-foreground">"Analytics"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=CREDIT_CARD /></span><span class="text-xs text-muted-foreground">"Billing"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=INBOX /></span><span class="text-xs text-muted-foreground">"Help desk"</span></div>
                    <div class="flex aspect-square flex-col items-center justify-center gap-2 rounded-2xl border border-border bg-card p-3 text-center shadow-sm"><span class="flex text-primary [&_svg]:size-7"><Icon d=CLOUD /></span><span class="text-xs text-muted-foreground">"Cloud drive"</span></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn quotes() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Teams that switched, in their words"</h2>
                </div>
                <div class="mt-12 gap-4 [column-fill:balance] @3xl:columns-3">
                    <figure class="mb-4 break-inside-avoid rounded-2xl border border-border bg-card p-6">
                        <blockquote class="text-pretty">"“Prodexa changed how our team works together. Assigning and tracking work is simple, and the live updates mean everyone knows where things stand without asking. Our status meeting went from an hour to ten minutes.”"</blockquote>
                        <figcaption class="mt-5 flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"DW"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Dana Whitfield"</span><span class="block text-muted-foreground">"Operations Lead"</span></span></figcaption>
                    </figure>
                    <figure class="mb-4 break-inside-avoid rounded-2xl border border-border bg-card p-6">
                        <blockquote class="text-pretty">"“Not just for business: I run my studies, my side projects and my family's chores in it.”"</blockquote>
                        <figcaption class="mt-5 flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"LM"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Leo Martins"</span><span class="block text-muted-foreground">"Student"</span></span></figcaption>
                    </figure>
                    <figure class="mb-4 break-inside-avoid rounded-2xl border border-border bg-card p-6">
                        <blockquote class="text-pretty">"“Onboarding new hires got easy. The templates do half the work.”"</blockquote>
                        <figcaption class="mt-5 flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"PN"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Priya Nair"</span><span class="block text-muted-foreground">"People Lead"</span></span></figcaption>
                    </figure>
                    <figure class="mb-4 break-inside-avoid rounded-2xl border border-border bg-card p-6">
                        <blockquote class="text-pretty">"“The calendar sync is the first one that has never double-booked me.”"</blockquote>
                        <figcaption class="mt-5 flex items-center gap-3"><Avatar class="size-9"><AvatarFallback>"SO"</AvatarFallback></Avatar><span class="text-sm"><span class="block font-medium">"Sam Okafor"</span><span class="block text-muted-foreground">"Founder"</span></span></figcaption>
                    </figure>
                    <div class="mb-4 aspect-[3/4] break-inside-avoid rounded-2xl" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 55%, transparent), color-mix(in oklab, var(--chart-4) 45%, transparent))" role="img" aria-label="A Prodexa customer at work"></div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn pricing() -> AnyView {
    let yearly = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-20">
            <div class="mx-auto w-full max-w-6xl">
                <div class="mx-auto text-center max-w-2xl">
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Simple pricing"</h2>
                    <p class="mt-3 text-pretty text-muted-foreground">"Start free for 14 days on any plan."</p>
                </div>
                <div class="mt-8 flex items-center justify-center gap-3">
                    <div class="flex gap-1 rounded-full border border-border bg-card p-1 text-sm" role="group" aria-label="Billing period">
                        <button type="button" class="cursor-pointer rounded-full px-4 py-1.5 aria-pressed:bg-primary aria-pressed:text-primary-foreground" aria-pressed={move || (!yearly.get()).to_string()} on:click=move |_| yearly.set(false)>"Monthly"</button>
                        <button type="button" class="cursor-pointer rounded-full px-4 py-1.5 aria-pressed:bg-primary aria-pressed:text-primary-foreground" aria-pressed={move || yearly.get().to_string()} on:click=move |_| yearly.set(true)>"Yearly"</button>
                    </div>
                    <Badge variant=BadgeVariant::Success>"Save 20%"</Badge>
                </div>
                <div class="mx-auto mt-10 grid max-w-5xl items-start gap-4 @3xl:grid-cols-3">
                    <div class="flex flex-col rounded-2xl p-6 border border-border bg-card">
                        <h3 class="text-lg font-semibold">"Basic plan"</h3>
                        <p class="text-sm text-muted-foreground">"For one person getting organised."</p>
                        <p class="mt-5 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$4" } else { "$5" }}</span><span class="text-sm text-muted-foreground">"/month"</span></p>
                        <div class="mt-5"><Button class="w-full">"Get started"</Button></div>
                        <ul class="mt-6 grid gap-2 text-sm"><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"1 workspace"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited tasks"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Calendar sync"</span></li><li class="flex items-center gap-2 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=X /></span><span>"Time tracking"</span></li><li class="flex items-center gap-2 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=X /></span><span>"Shared projects"</span></li><li class="flex items-center gap-2 text-muted-foreground"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=X /></span><span>"Admin controls"</span></li></ul>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 bg-primary text-primary-foreground shadow-xl">
                        <h3 class="text-lg font-semibold">"Pro plan"</h3>
                        <p class="text-sm opacity-80">"For small teams."</p>
                        <p class="mt-5 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$7" } else { "$9" }}</span><span class="text-sm opacity-80">"/month"</span></p>
                        <div class="mt-5"><Button variant=Variant::Secondary class="w-full">"Get started"</Button></div>
                        <ul class="mt-6 grid gap-2 text-sm"><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"3 workspaces"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited tasks"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Calendar sync"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Time tracking"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Shared projects"</span></li><li class="flex items-center gap-2 opacity-80"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=X /></span><span>"Admin controls"</span></li></ul>
                    </div>
                    <div class="flex flex-col rounded-2xl p-6 border border-border bg-card">
                        <h3 class="text-lg font-semibold">"Business plan"</h3>
                        <p class="text-sm text-muted-foreground">"For companies with many teams."</p>
                        <p class="mt-5 flex items-baseline gap-1"><span class="text-4xl font-semibold tabular-nums tracking-tight">{move || if yearly.get() { "$12" } else { "$15" }}</span><span class="text-sm text-muted-foreground">"/month"</span></p>
                        <div class="mt-5"><Button class="w-full">"Get started"</Button></div>
                        <ul class="mt-6 grid gap-2 text-sm"><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited workspaces"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Unlimited tasks"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Calendar sync"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Time tracking"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Shared projects"</span></li><li class="flex items-center gap-2 "><span class="flex shrink-0  [&_svg]:size-4"><Icon d=CHECK /></span><span>"Admin controls"</span></li></ul>
                    </div>
                </div>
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
                    <h2 class="text-balance text-3xl @2xl:text-5xl font-semibold tracking-tight">"Questions before you start?"</h2>
                </div>
                <div class="mt-10">
                    <Accordion default_value=vec!["q0".to_string()]>
                        <AccordionItem value="q0">
                            <AccordionTrigger>"How long does setup take?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"About ten minutes: connect your calendar, invite your team and import tasks from a file or another app."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q1">
                            <AccordionTrigger>"Can I use it on my own?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes. The Basic plan is made for one person, and you can invite others later."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q2">
                            <AccordionTrigger>"Do you sell or share our data?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"No. Your workspace is yours, and you can export or delete it at any time."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q3">
                            <AccordionTrigger>"How does billing work?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Monthly or yearly by card or invoice. Change or cancel whenever you like."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q4">
                            <AccordionTrigger>"Is there a discount for non-profits?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"Yes, half price on any plan. Write to us with your registration."</p></AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="q5">
                            <AccordionTrigger>"Why not use a spreadsheet?"</AccordionTrigger>
                            <AccordionContent><p class="text-pretty text-muted-foreground">"You can, until two people edit it at once. Prodexa keeps the history, the owners and the deadlines straight."</p></AccordionContent>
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
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-center gap-8 overflow-hidden rounded-3xl bg-primary p-8 text-primary-foreground @3xl:grid-cols-2 @3xl:p-12">
                    <div>
                        <h2 class="text-balance text-4xl font-semibold tracking-tight @3xl:text-5xl">"Get more done, and go home on time"</h2>
                        <p class="mt-3 opacity-80">"Try it free for 14 days. No card needed."</p>
                        <div class="mt-8"><Button variant=Variant::Secondary size=Size::Lg>"Start free"</Button></div>
                    </div>
                    <div class="rounded-2xl bg-background p-4 text-foreground shadow-xl">
                        <p class="font-semibold">"To-do list"</p>
                        <p class="mt-2 flex items-center gap-2 rounded-lg bg-muted px-3 py-2 text-sm"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Plan the sprint"</p><p class="mt-2 flex items-center gap-2 rounded-lg bg-muted px-3 py-2 text-sm"><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CIRCLE_X /></span>"Review the designs"</p><p class="mt-2 flex items-center gap-2 rounded-lg bg-muted px-3 py-2 text-sm"><span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CIRCLE_X /></span>"Send the update"</p>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <footer data-block="" class="@container relative w-full overflow-hidden border-t border-border bg-background px-6 pb-8 pt-16 text-foreground" style="background-image:radial-gradient(var(--border) 1px, transparent 1px);background-size:20px 20px">
            <div class="relative mx-auto max-w-6xl">
                <div class="grid gap-10 @3xl:grid-cols-[1.4fr_1fr]">
                    <div>
                        <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-md bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=LAYOUT_DASHBOARD /></span>"Prodexa"</span>
                        <h2 class="mt-4 max-w-md text-balance text-3xl font-semibold tracking-tight">"Your week, finally in order"</h2>
                    </div>
                    <div class="grid grid-cols-2 gap-4"><ul class="grid content-start gap-2"><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Contact"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"What's new"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Legal"</button></li></ul><ul class="grid content-start gap-2"><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Features"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Solutions"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Integrations"</button></li><li class="flex items-center gap-2 text-sm [&_svg]:size-3.5"><Icon d=ARROW_RIGHT /><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button></li></ul></div>
                </div>
                <div class="relative mt-12 hidden h-32 @3xl:block" aria-hidden="true"><span class="absolute flex size-14 items-center justify-center rounded-2xl border border-border bg-card shadow-md [&_svg]:size-6" style="left:8%;top:2rem;transform:rotate(-12deg);color:var(--chart-1)"><Icon d=STAR /></span><span class="absolute flex size-14 items-center justify-center rounded-2xl border border-border bg-card shadow-md [&_svg]:size-6" style="left:30%;top:3.5rem;transform:rotate(8deg);color:var(--chart-2)"><Icon d=CALENDAR /></span><span class="absolute flex size-14 items-center justify-center rounded-2xl border border-border bg-card shadow-md [&_svg]:size-6" style="left:46%;top:0.5rem;transform:rotate(-6deg);color:var(--chart-3)"><Icon d=CLOCK /></span><span class="absolute flex size-14 items-center justify-center rounded-2xl border border-border bg-card shadow-md [&_svg]:size-6" style="left:62%;top:4rem;transform:rotate(10deg);color:var(--chart-4)"><Icon d=LOCK /></span><span class="absolute flex size-14 items-center justify-center rounded-2xl border border-border bg-card shadow-md [&_svg]:size-6" style="left:80%;top:1rem;transform:rotate(-10deg);color:var(--chart-5)"><Icon d=CHART_COLUMN /></span></div>
                <div class="mt-10 flex flex-wrap justify-between gap-3 border-t border-border pt-6 text-sm text-muted-foreground"><p>"© 2026 Prodexa"</p><div class="flex gap-4"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Privacy"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Terms"</button></div></div>
            </div>
        </footer>
    }
    .into_any()
}
// </prodexa>
