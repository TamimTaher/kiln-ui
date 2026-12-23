//! Stepper blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "stepper",
    title: "Stepper",
    summary: "A task in steps, with where you are in it: across the top, opening downward, and with who owns each step.",
    examples: &[
        ("stepper-account-setup", "Account Setup Stepper", "Domain wizards", "Setting up an account in four steps across the top. Next and Back move through them, and finished steps get a tick."),
        ("stepper-accordion-expand", "Accordion Expand Stepper", "Forms in steps", "Steps down the page, with only the current one open to show its fields. Continue closes it and opens the next."),
        ("stepper-assignee-avatars", "Assignee Avatars Stepper", "Step metadata", "A process in steps down the page, each with the person who owns it, when it is due and how it stands."),
    ],
    source: include_str!("stepper.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "stepper-account-setup" => stepper_account_setup().into_any(),
        "stepper-accordion-expand" => stepper_accordion_expand().into_any(),
        "stepper-assignee-avatars" => stepper_assignee_avatars().into_any(),
        _ => ().into_any(),
    }
}

// <stepper-account-setup>
fn stepper_account_setup() -> impl IntoView {
    let steps = [
        ("Account", "Your name and a password. Two minutes."),
        ("Workspace", "A name for the place your team works in."),
        ("Team", "Invite the people you ship with, or skip this."),
        ("Done", "Everything is set. Your first project is waiting."),
    ];
    let at = RwSignal::new(1usize);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <ol class="flex items-center" aria-label="Progress">
                        {steps
                            .into_iter()
                            .enumerate()
                            .map(|(i, (name, _))| view! {
                                <li class="flex flex-1 items-center gap-2 last:flex-none" aria-current={move || (at.get() == i).then_some("step")}>
                                    <span class="flex size-7 shrink-0 items-center justify-center rounded-full border text-xs font-medium [&_svg]:size-3.5" class:border-primary={move || at.get() >= i} class:bg-primary={move || at.get() > i} class:text-primary-foreground={move || at.get() > i} class:border-border={move || at.get() < i} class:text-muted-foreground={move || at.get() < i}>
                                        {move || if at.get() > i { view! { <Icon d=CHECK /> }.into_any() } else { (i + 1).to_string().into_any() }}
                                    </span>
                                    <span class="hidden text-sm @lg:inline" class:font-medium={move || at.get() == i} class:text-muted-foreground={move || at.get() != i}>{name}</span>
                                    {(i < 3).then(|| view! { <span class="mx-2 h-px flex-1 bg-border" class:bg-primary={move || at.get() > i}></span> })}
                                </li>
                            })
                            .collect_view()}
                    </ol>
                    <div class="mt-6 rounded-lg border border-border p-5">
                        <h2 class="font-semibold">{move || steps[at.get()].0}</h2>
                        <p class="mt-1 text-sm text-muted-foreground">{move || steps[at.get()].1}</p>
                    </div>
                    <div class="mt-5 flex justify-between">
                        <Button variant=Variant::Ghost disabled=Signal::derive(move || at.get() == 0) on:click=move |_| at.update(|at| *at -= 1)>"Back"</Button>
                        <Button disabled=Signal::derive(move || at.get() == 3) on:click=move |_| at.update(|at| *at += 1)>{move || if at.get() >= 2 { "Finish" } else { "Next" }}</Button>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </stepper-account-setup>

// <stepper-accordion-expand>
fn stepper_accordion_expand() -> impl IntoView {
    let steps = [
        ("Name the release", "A version people will recognize.", "v2.8.1"),
        ("Write the notes", "One line on what changed.", "Rollbacks keep environment variables"),
        ("Choose who gets it", "A share of traffic, to start with.", "5% of traffic"),
    ];
    let at = RwSignal::new(0usize);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Publish a release"</h2>
                    <ol class="mt-5 grid gap-3">
                        {steps
                            .into_iter()
                            .enumerate()
                            .map(|(i, (name, about, field))| view! {
                                <li class="rounded-lg border border-border" class:bg-muted={move || at.get() > i}>
                                    <button type="button" class="flex w-full cursor-pointer items-center gap-3 p-4 text-left" aria-expanded=move || (at.get() == i).to_string() on:click=move |_| at.set(i)>
                                        <span class="flex size-6 shrink-0 items-center justify-center rounded-full bg-primary text-xs font-medium text-primary-foreground [&_svg]:size-3.5">
                                            {move || if at.get() > i { view! { <Icon d=CHECK /> }.into_any() } else { (i + 1).to_string().into_any() }}
                                        </span>
                                        <span class="flex-1 font-medium">{name}</span>
                                        <span class="text-xs text-muted-foreground">{move || if at.get() > i { "Done" } else if at.get() == i { "Now" } else { "Later" }}</span>
                                    </button>
                                    <div class="grid gap-3 px-4 pb-4 pl-13" class:hidden=move || at.get() != i>
                                        <p class="text-sm text-muted-foreground">{about}</p>
                                        <Input attr:aria-label=field attr:placeholder=field />
                                        <Button size=Size::Sm class="justify-self-start" on:click=move |_| at.set(i + 1)>{if i == 2 { "Publish" } else { "Continue" }}</Button>
                                    </div>
                                </li>
                            })
                            .collect_view()}
                    </ol>
                    <p class="mt-4 text-sm text-emerald-600" role="status" class:hidden={move || at.get() < 3}>"Published. Everyone on the team has been told."</p>
                </div>
            </div>
        </section>
    }
}
// </stepper-accordion-expand>

// <stepper-assignee-avatars>
fn stepper_assignee_avatars() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Launch checklist"</h2>
                            <p class="text-sm text-muted-foreground">"Pricing page, due June 19."</p>
                        </div>

                    </div>
                    <ol class="mt-5">
                        <li class="relative flex gap-4 pb-6 last:pb-0">
                            <span class="absolute left-3.5 top-8 h-[calc(100%-2rem)] w-px bg-border" aria-hidden="true"></span>
                            <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-emerald-500 text-white text-xs font-medium [&_svg]:size-3.5"><Icon d=CHECK /></span>
                            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                                <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Write the copy"</span><span class="block text-muted-foreground">"Done June 10"</span></span>
                                <span class="flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"RS"</AvatarFallback></Avatar>"Rina"</span>
                                <Badge variant=BadgeVariant::Success>"Done"</Badge>
                            </div>
                        </li>
                        <li class="relative flex gap-4 pb-6 last:pb-0">
                            <span class="absolute left-3.5 top-8 h-[calc(100%-2rem)] w-px bg-border" aria-hidden="true"></span>
                            <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-emerald-500 text-white text-xs font-medium [&_svg]:size-3.5"><Icon d=CHECK /></span>
                            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                                <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Legal review"</span><span class="block text-muted-foreground">"Done June 12"</span></span>
                                <span class="flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"DN"</AvatarFallback></Avatar>"Dana"</span>
                                <Badge variant=BadgeVariant::Success>"Done"</Badge>
                            </div>
                        </li>
                        <li class="relative flex gap-4 pb-6 last:pb-0">
                            <span class="absolute left-3.5 top-8 h-[calc(100%-2rem)] w-px bg-border" aria-hidden="true"></span>
                            <span class="flex size-7 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground text-xs font-medium [&_svg]:size-3.5">"3"</span>
                            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                                <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Build the page"</span><span class="block text-muted-foreground">"Due June 16"</span></span>
                                <span class="flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"JK"</AvatarFallback></Avatar>"Jonas"</span>
                                <Badge variant=BadgeVariant::Info>"In progress"</Badge>
                            </div>
                        </li>
                        <li class="relative flex gap-4 pb-6 last:pb-0">
                            <span class="absolute left-3.5 top-8 h-[calc(100%-2rem)] w-px bg-border" aria-hidden="true"></span>
                            <span class="flex size-7 shrink-0 items-center justify-center rounded-full border border-border text-muted-foreground text-xs font-medium [&_svg]:size-3.5">"4"</span>
                            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                                <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Translate"</span><span class="block text-muted-foreground">"Due June 17"</span></span>
                                <span class="flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"PS"</AvatarFallback></Avatar>"Priya"</span>
                                <Badge variant=BadgeVariant::Secondary>"Waiting"</Badge>
                            </div>
                        </li>
                        <li class="relative flex gap-4 pb-6 last:pb-0">

                            <span class="flex size-7 shrink-0 items-center justify-center rounded-full border border-border text-muted-foreground text-xs font-medium [&_svg]:size-3.5">"5"</span>
                            <div class="flex min-w-0 flex-1 flex-wrap items-center gap-x-3 gap-y-1">
                                <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Ship"</span><span class="block text-muted-foreground">"Due June 19"</span></span>
                                <span class="flex items-center gap-2 text-sm text-muted-foreground"><Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>"Amara"</span>
                                <Badge variant=BadgeVariant::Secondary>"Waiting"</Badge>
                            </div>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </stepper-assignee-avatars>
