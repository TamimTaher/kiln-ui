//! Todo List blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK, PLUS, TRASH};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "todo-list",
    title: "Todo List",
    summary: "Lists of things to do: one you can add to and tick off, one with owners and dates, and one you can act on in bulk.",
    examples: &[
        ("todo-list-basic", "Basic Task List", "List basics", "A task list: type a task to add it, tick it to finish it, and a line keeps count of what is left."),
        ("todo-list-assignee", "Assignee Task List", "Task fields", "Tasks with who owns each, when it is due and how urgent it is. Overdue dates are marked."),
        ("todo-list-bulk-actions", "Bulk Actions Task List", "Row depth", "A task list where ticking tasks brings up a bar: finish the chosen ones, or delete them."),
    ],
    source: include_str!("todo_list.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "todo-list-basic" => todo_list_basic().into_any(),
        "todo-list-assignee" => todo_list_assignee().into_any(),
        "todo-list-bulk-actions" => todo_list_bulk_actions().into_any(),
        _ => ().into_any(),
    }
}

// <todo-list-basic>
fn todo_list_basic() -> impl IntoView {
    let tasks = RwSignal::new(vec![
        ("Review Jonas's pull request".to_string(), true),
        ("Write the v2.8 changelog".to_string(), false),
        ("Book the retro room".to_string(), false),
    ]);
    let draft = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex items-baseline justify-between"><h2 class="font-semibold">"Today"</h2><p class="text-sm text-muted-foreground" role="status">{move || format!("{} left", tasks.with(|all| all.iter().filter(|task| !task.1).count()))}</p></div>
                    <form class="mt-4 flex gap-2" on:submit=move |ev| {
                        ev.prevent_default();
                        let text = draft.get_untracked().trim().to_string();
                        if !text.is_empty() {
                            tasks.update(|all| all.push((text, false)));
                            draft.set(String::new());
                        }
                    }>
                        <Input attr:aria-label="New task" attr:placeholder="Add a task" prop:value=move || draft.get() on:input=move |ev| draft.set(event_target_value(&ev)) />
                        <Button attr:r#type="submit">"Add"</Button>
                    </form>
                    <ul class="mt-4 grid gap-1">
                        {move || tasks.get()
                            .into_iter()
                            .enumerate()
                            .map(|(i, (text, done))| {
                                let id = format!("todo-basic-{i}");
                                view! {
                                    <li class="flex items-center gap-3 rounded-lg px-2 py-2 hover:bg-muted">
                                        <Checkbox id=id.clone() checked=Signal::derive(move || tasks.with(|all| all.get(i).is_some_and(|task| task.1))) on_checked_change=Callback::new(move |on| tasks.update(|all| all[i].1 = on)) />
                                        <label for=id class="flex-1 cursor-pointer text-sm" class:line-through=done class:text-muted-foreground=done>{text}</label>
                                    </li>
                                }
                            })
                            .collect_view()}
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </todo-list-basic>

// <todo-list-assignee>
fn todo_list_assignee() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Launch tasks"</h2>
                            <p class="text-sm text-muted-foreground">"Five tasks, one overdue."</p>
                        </div>
                        <Button size=Size::Sm><Icon d=PLUS />"Add task"</Button>
                    </div>
                    <ul class="mt-5 divide-y divide-border">
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <Checkbox label="Done: Write the copy" default_checked=true />
                            <span class="min-w-0 flex-1 text-sm text-muted-foreground line-through">"Write the copy"</span>
                            <Badge variant=BadgeVariant::Warning>"High"</Badge>
                            <span class="w-20 text-xs tabular-nums text-muted-foreground">"Jun 10"</span>
                            <Avatar class="size-6"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <Checkbox label="Done: Legal review" />
                            <span class="min-w-0 flex-1 text-sm font-medium">"Legal review"</span>
                            <Badge variant=BadgeVariant::Warning>"High"</Badge>
                            <span class="w-20 text-xs tabular-nums font-medium text-destructive">"Jun 12"</span>
                            <Avatar class="size-6"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <Checkbox label="Done: Build the page" />
                            <span class="min-w-0 flex-1 text-sm font-medium">"Build the page"</span>
                            <Badge variant=BadgeVariant::Info>"Medium"</Badge>
                            <span class="w-20 text-xs tabular-nums text-muted-foreground">"Jun 16"</span>
                            <Avatar class="size-6"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <Checkbox label="Done: Translate" />
                            <span class="min-w-0 flex-1 text-sm font-medium">"Translate"</span>
                            <Badge variant=BadgeVariant::Secondary>"Low"</Badge>
                            <span class="w-20 text-xs tabular-nums text-muted-foreground">"Jun 17"</span>
                            <Avatar class="size-6"><AvatarFallback>"PS"</AvatarFallback></Avatar>
                        </li>
                        <li class="flex flex-wrap items-center gap-3 py-3">
                            <Checkbox label="Done: Ship" />
                            <span class="min-w-0 flex-1 text-sm font-medium">"Ship"</span>
                            <Badge variant=BadgeVariant::Warning>"High"</Badge>
                            <span class="w-20 text-xs tabular-nums text-muted-foreground">"Jun 19"</span>
                            <Avatar class="size-6"><AvatarFallback>"AO"</AvatarFallback></Avatar>
                        </li>
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </todo-list-assignee>

// <todo-list-bulk-actions>
fn todo_list_bulk_actions() -> impl IntoView {
    // A task, whether it is done, and whether it is chosen.
    let tasks = RwSignal::new(vec![
        ("Paginate the audit API".to_string(), false, false),
        ("Empty state for projects".to_string(), false, true),
        ("Fix the time zone slip".to_string(), true, false),
        ("Weekly digest email".to_string(), false, true),
        ("Faster cache keys".to_string(), false, false),
    ]);
    let chosen = move || tasks.with(|all| all.iter().filter(|task| task.2).cloned().collect::<Vec<_>>());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex min-h-9 flex-wrap items-center justify-between gap-3">
                        <h2 class="font-semibold">"Backlog"</h2>
                        <div class="flex items-center gap-2" role="toolbar" aria-label="Actions for the chosen tasks" class:hidden=move || chosen().is_empty()>
                            <span class="text-sm text-muted-foreground">{move || format!("{} chosen", chosen().len())}</span>
                            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| tasks.update(|all| all.iter_mut().filter(|task| task.2).for_each(|task| { task.1 = true; task.2 = false; }))><Icon d=CHECK />"Finish"</Button>
                            <Button variant=Variant::Outline size=Size::Sm class="text-destructive" on:click=move |_| tasks.update(|all| all.retain(|task| !task.2))><Icon d=TRASH />"Delete"</Button>
                        </div>
                    </div>
                    <ul class="mt-4 divide-y divide-border rounded-lg border border-border">
                        {move || {
                            let all = tasks.get();
                            if all.is_empty() {
                                return view! { <li class="p-6 text-center text-sm text-muted-foreground">"Nothing left. Enjoy it."</li> }.into_any();
                            }
                            all.into_iter()
                                .enumerate()
                                .map(|(i, (text, done, _))| view! {
                                    <li class="flex items-center gap-3 px-3 py-2.5">
                                        <Checkbox label=format!("Choose: {text}") checked=Signal::derive(move || tasks.with(|all| all.get(i).is_some_and(|task| task.2))) on_checked_change=Callback::new(move |on| tasks.update(|all| all[i].2 = on)) />
                                        <span class="flex-1 text-sm" class:line-through=done class:text-muted-foreground=done>{text}</span>
                                        {done.then(|| view! { <span class="text-xs text-emerald-600">"Done"</span> })}
                                    </li>
                                })
                                .collect_view()
                                .into_any()
                        }}
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </todo-list-bulk-actions>
