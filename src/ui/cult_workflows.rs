//! Workflow primitives for voting, prompt authoring, collaboration, and guided setup.

use super::avatar::{Avatar, AvatarBadge, AvatarFallback, AvatarImage};
use super::button::{Button, Size, Variant};
use super::checkbox::Checkbox;
use super::dialog::{Dialog, DialogContent, DialogTitle, DialogTrigger};
use super::drawer::{use_is_mobile, Drawer, DrawerContent, DrawerTitle, DrawerTrigger};
use super::icon::Icon;
use super::input::Input;
use super::list::{ListEntry, ListGroup, ListHeader, ListItem, ListItems, ListProvider};
use super::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use super::progress::Progress;
use super::select::Select;
use crate::icons::{ARROW_UP, CHECK, CHEVRON_RIGHT, CIRCLE_ALERT, PLUS, TRASH};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicUsize, Ordering};
use web_sys::js_sys::{Function, Reflect};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn unique_id() -> String {
    format!("workflow-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed))
}

fn toggle_id(chosen: RwSignal<BTreeSet<String>>, id: &str, enabled: bool, multiple: bool) {
    chosen.update(|ids| {
        if enabled {
            if !multiple {
                ids.clear();
            }
            ids.insert(id.to_owned());
        } else {
            ids.remove(id);
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct BallotOption {
    pub id: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
    /// Existing votes from other participants.
    pub votes: u32,
}

/// Uses native radios or checkboxes and accepts a caller-owned ballot.
#[component]
pub fn ChoicePoll(
    title: &'static str,
    options: &'static [BallotOption],
    selected: RwSignal<BTreeSet<String>>,
    #[prop(optional)] multiple: bool,
    /// Optionally limit how many checkboxes can be selected at once.
    #[prop(optional)] max_choices: Option<usize>,
    #[prop(optional)] show_results: bool,
    /// When supplied, the voter explicitly submits the selected options and then sees results.
    #[prop(optional, into)]
    submitted: Option<RwSignal<bool>>,
    #[prop(optional)] compact: bool,
) -> impl IntoView {
    let name = unique_id();
    let status = NodeRef::<leptos::html::Div>::new();
    let complete = move || submitted.is_some_and(|state| state.get());
    let results_visible = move || show_results || complete();
    let limit = max_choices.filter(|_| multiple).map(|limit| limit.max(1));
    let total = Signal::derive(move || {
        selected.with(|ids| {
            options
                .iter()
                .map(|row| u64::from(row.votes) + u64::from(ids.contains(row.id)))
                .sum::<u64>()
        })
    });
    view! {
        <fieldset data-slot="choice-poll" class="grid w-full min-w-0 gap-2">
            <legend class="mb-3 text-base font-semibold">{title}</legend>
            {multiple.then(|| view! {
                <p class="mb-1 text-sm text-muted-foreground">
                    {limit.map_or_else(|| "Choose any that apply.".to_owned(), |limit| format!("Choose up to {limit}."))}
                </p>
            })}
            {options.iter().map(|option| {
                let BallotOption { id, label, detail, votes } = *option;
                let pct = move || {
                    let count = u64::from(votes) + u64::from(selected.with(|ids| ids.contains(id)));
                    let total = total.get();
                    if total == 0 { 0 } else { (count * 100 + total / 2) / total }
                };
                view! {
                    <label class="relative isolate flex cursor-pointer items-center gap-3 overflow-hidden rounded-lg border px-2.5 text-sm has-checked:border-primary has-disabled:cursor-default has-focus-visible:ring-2 has-focus-visible:ring-ring"
                        class:min-h-9=compact class:min-h-11=!compact class:py-1=compact class:py-2=!compact>
                        <Show when=results_visible>
                            <span aria-hidden="true" class="pointer-events-none absolute inset-y-0 start-0 -z-10 bg-primary/10 motion-safe:transition-[width]"
                                style:width=move || format!("{}%", pct())></span>
                        </Show>
                        <input name=name.clone() type=if multiple { "checkbox" } else { "radio" }
                            class="size-4 shrink-0 accent-primary" value=id disabled=move || complete() ||
                                limit.is_some_and(|limit| selected.with(|ids| ids.len() >= limit && !ids.contains(id)))
                            prop:checked=move || selected.with(|ids| ids.contains(id))
                            on:change=move |event| {
                                let input = event_target::<web_sys::HtmlInputElement>(&event);
                                let checked = input.checked();
                                if checked && limit.is_some_and(|limit| selected.with_untracked(|ids| ids.len() >= limit && !ids.contains(id))) {
                                    input.set_checked(false);
                                } else {
                                    toggle_id(selected, id, checked, multiple);
                                }
                            } />
                        <span class="grid min-w-0 flex-1">
                            <span class="font-medium">{label}</span>
                            {(!detail.is_empty()).then(|| view! { <span class="text-xs text-muted-foreground">{detail}</span> })}
                        </span>
                        <Show when=results_visible>
                            <span class="font-mono text-xs tabular-nums">{move || format!("{}%", pct())}</span>
                        </Show>
                    </label>
                }
            }).collect_view()}
            <div node_ref=status tabindex="-1" aria-live="polite" class="text-xs text-muted-foreground">
                <Show when=results_visible>
                    {move || complete().then_some("Vote recorded. ")}
                    {move || { let n = total.get(); format!("{n} {}", if n == 1 { "vote" } else { "votes" }) }}
                </Show>
            </div>
            {submitted.map(|state| view! {
                <Show when=move || !state.get()>
                    <Button class="w-fit" disabled=Signal::derive(move || selected.with(BTreeSet::is_empty))
                        on:click=move |_| {
                            state.set(true);
                            if let Some(status) = status.get_untracked() {
                                let _ = status.focus();
                            }
                        }>"Submit vote"</Button>
                </Show>
            })}
        </fieldset>
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum WidgetPlacement {
    #[default]
    Inline,
    Popover,
    Dialog,
}

/// Provides alternative containers for one poll. The poll's ballot can live outside the container.
#[component]
pub fn PollWidget(
    label: &'static str,
    #[prop(optional)] placement: WidgetPlacement,
    children: Children,
) -> impl IntoView {
    match placement {
        WidgetPlacement::Inline => {
            view! { <div class="w-full rounded-xl border bg-card p-4">{children()}</div> }
                .into_any()
        }
        WidgetPlacement::Popover => view! {
            <Popover>
                <PopoverTrigger>{label}</PopoverTrigger>
                <PopoverContent class="w-80 max-w-[calc(100vw-2rem)]" >
                    <PopoverTitle>{label}</PopoverTitle>{children()}
                </PopoverContent>
            </Popover>
        }
        .into_any(),
        WidgetPlacement::Dialog => view! {
            <Dialog>
                <DialogTrigger>{label}</DialogTrigger>
                <DialogContent><DialogTitle>{label}</DialogTitle>{children()}</DialogContent>
            </Dialog>
        }
        .into_any(),
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct VoteRequest {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub votes: u32,
}

/// Rank requests by vote count, with either caller-owned or local vote state.
#[component]
pub fn VoteTally(
    requests: &'static [VoteRequest],
    #[prop(optional, into)] selected: Option<RwSignal<BTreeSet<String>>>,
    #[prop(optional, into)] sort_by_votes: Signal<bool>,
    #[prop(optional)] compact: bool,
) -> impl IntoView {
    let selected = selected.unwrap_or_else(|| RwSignal::new(BTreeSet::new()));
    let items = move || {
        let mut items = requests.to_vec();
        if sort_by_votes.get() {
            selected.with(|ids| {
                items.sort_by_key(|item| {
                    std::cmp::Reverse(item.votes.saturating_add(u32::from(ids.contains(item.id))))
                })
            });
        }
        items
    };
    view! {
        <ul aria-label="Feature requests" data-slot="vote-tally" class="grid w-full min-w-0 gap-2">
            <For each=items key=|request| request.id children=move |VoteRequest { id, title, detail, votes }| {
                let voted = move || selected.with(|ids| ids.contains(id));
                let toggle = move |_| toggle_id(selected, id, !selected.with_untracked(|ids| ids.contains(id)), true);
                view! {
                    <li class="flex min-w-0 items-center gap-3 rounded-xl border bg-card"
                        class:p-2=compact class:p-3=!compact>
                        <Button size={if compact { Size::Sm } else { Size::Lg }} variant=Variant::Outline
                            class="min-w-14 aria-pressed:border-primary aria-pressed:bg-primary/10"
                            attr:aria-label=format!("Upvote {title}")
                            attr:aria-pressed=move || voted().to_string()
                            on:click=toggle>
                            <Icon d=ARROW_UP/>
                            <span class="tabular-nums">{move || votes.saturating_add(u32::from(voted()))}</span>
                        </Button>
                        <div class="grid min-w-0 gap-0.5">
                            <span class="text-sm font-semibold">{title}</span>
                            <span class="text-sm text-muted-foreground">{detail}</span>
                        </div>
                    </li>
                }
            }/>
        </ul>
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct PromptTemplate {
    pub category: String,
    pub title: String,
    pub text: String,
}

impl PromptTemplate {
    pub fn new(
        category: impl Into<String>,
        title: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            category: category.into(),
            title: title.into(),
            text: text.into(),
        }
    }
}

/// Browse and add prompt templates. Choosing one calls the composer and closes the panel.
#[component]
pub fn PromptLibrary(
    templates: RwSignal<Vec<PromptTemplate>>,
    #[prop(into)] on_insert: Callback<String>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    let title = RwSignal::new(String::new());
    let text = RwSignal::new(String::new());
    let filter = RwSignal::new(String::new());
    let category_id = unique_id();
    let shown = Memo::new(move |_| {
        let query = query.get().trim().to_lowercase();
        let filter = filter.get();
        templates.with(|items| {
            items
                .iter()
                .filter(|item| {
                    (filter.is_empty() || item.category == filter)
                        && (item.title.to_lowercase().contains(&query)
                            || item.text.to_lowercase().contains(&query))
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let eligible =
        move || !title.with(|t| t.trim().is_empty()) && !text.with(|t| t.trim().is_empty());
    let status = RwSignal::new("");
    view! {
        <Popover open=open>
            <PopoverTrigger>"Prompt library"</PopoverTrigger>
            <PopoverContent class="w-88 max-w-[calc(100vw-2rem)]">
                <PopoverTitle>"Prompt library"</PopoverTitle>
                <div data-slot="prompt-library" class="grid min-w-0 gap-3">
                    <Input attr:r#type="search" attr:placeholder="Find a prompt" attr:aria-label="Find a prompt"
                        prop:value=move || query.get() on:input=move |event| query.set(event_target_value(&event))/>
                    <div class="flex items-center justify-between gap-2 text-sm">
                        <label for=category_id.clone()>"Category"</label>
                        <Select id=category_id label="Category" class="bg-card" value=filter
                            on_change=move |category: String| filter.set(category)>
                            <option value="">"All prompts"</option>
                            {move || templates.with(|items| items.iter().map(|p| p.category.clone()).collect::<BTreeSet<_>>())
                                .into_iter().map(|category| {
                                    let option = category.clone();
                                    view! { <option value=option>{category}</option> }
                                }).collect_view()}
                        </Select>
                    </div>
                    <div class="grid max-h-48 gap-1 overflow-y-auto">
                        {move || shown.get().into_iter().map(|item| {
                            let value = item.text.clone();
                            view! {
                                <button type="button" class="grid min-w-0 gap-0.5 rounded-md px-2 py-1.5 text-start hover:bg-muted focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring"
                                    on:click=move |_| { on_insert.run(value.clone()); open.set(false); }>
                                    <span class="text-sm font-medium">{item.title}</span>
                                    <span class="line-clamp-2 text-xs text-muted-foreground">{item.text}</span>
                                </button>
                            }
                        }).collect_view()}
                        <Show when=move || shown.with(Vec::is_empty)>
                            <p class="px-2 text-sm text-muted-foreground">"No matching prompts."</p>
                        </Show>
                    </div>
                    <details class="border-t pt-2">
                        <summary class="cursor-pointer text-sm font-medium">"Save a prompt"</summary>
                        <form class="mt-3 grid gap-2" on:submit=move |event| {
                            event.prevent_default();
                            if eligible() {
                                templates.update(|items| items.push(PromptTemplate::new("Saved", title.get_untracked().trim(), text.get_untracked().trim())));
                                title.set(String::new());
                                text.set(String::new());
                                query.set(String::new());
                                filter.set(String::new());
                                status.set("Prompt saved.");
                            }
                        }>
                            <Input attr:required=true attr:aria-label="Prompt title" attr:placeholder="Prompt title"
                                prop:value=move || title.get() on:input=move |event| title.set(event_target_value(&event))/>
                            <textarea required class="min-h-16 rounded-md border bg-card px-2 py-1.5 text-sm focus-visible:ring-2 focus-visible:ring-ring"
                                aria-label="Prompt text" placeholder="Write the prompt"
                                prop:value=move || text.get() on:input=move |event| text.set(event_target_value(&event))></textarea>
                            <Button attr:r#type="submit" size=Size::Sm>"Save prompt"</Button>
                            <span role="status" class="text-xs text-muted-foreground">{status}</span>
                        </form>
                    </details>
                </div>
            </PopoverContent>
        </Popover>
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct Instruction {
    pub text: String,
    pub enabled: bool,
}

impl Instruction {
    pub fn new(text: impl Into<String>, enabled: bool) -> Self {
        Self {
            text: text.into(),
            enabled,
        }
    }
}

/// Lets a composer enable instructions and add custom ones. Caller owns the instruction list.
#[component]
pub fn AiInstructions(instructions: RwSignal<Vec<Instruction>>) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let custom = RwSignal::new(String::new());
    let shown = Memo::new(move |_| {
        let needle = query.get().trim().to_lowercase();
        instructions.with(|items| {
            items
                .iter()
                .enumerate()
                .filter(|(_, item)| item.text.to_lowercase().contains(&needle))
                .map(|(index, item)| (index, item.text.clone()))
                .collect::<Vec<_>>()
        })
    });
    view! {
        <Popover>
            <PopoverTrigger>{move || format!("Instructions ({})", instructions.with(|items| items.iter().filter(|item| item.enabled).count()))}</PopoverTrigger>
            <PopoverContent class="w-80 max-w-[calc(100vw-2rem)]">
                <PopoverTitle>"Instructions"</PopoverTitle>
                <div class="grid gap-3" data-slot="ai-instructions">
                    <Input attr:r#type="search" attr:aria-label="Filter instructions" attr:placeholder="Filter instructions"
                        prop:value=move || query.get() on:input=move |event| query.set(event_target_value(&event))/>
                    <div class="grid max-h-44 gap-1 overflow-y-auto">
                        {move || shown.get().into_iter().map(|(index, text)| {
                            let active = move || instructions.with(|items| items.get(index).is_some_and(|item| item.enabled));
                            view! {
                                <label class="flex cursor-pointer items-start gap-2 rounded-md px-2 py-1.5 text-sm hover:bg-muted">
                                    <input type="checkbox" class="mt-0.5 size-4 shrink-0 accent-primary" prop:checked=active
                                        on:change=move |event| {
                                            let checked = event_target::<web_sys::HtmlInputElement>(&event).checked();
                                            instructions.update(|items| if let Some(item) = items.get_mut(index) { item.enabled = checked; });
                                        }/>
                                    {text}
                                </label>
                            }
                        }).collect_view()}
                        <Show when=move || shown.with(Vec::is_empty)>
                            <p class="px-2 text-sm text-muted-foreground">"No matching instructions."</p>
                        </Show>
                    </div>
                    <form class="flex min-w-0 items-center gap-1.5 border-t pt-3" on:submit=move |event| {
                        event.prevent_default();
                        let text = custom.with_untracked(|value| value.trim().to_owned());
                        if !text.is_empty() {
                            instructions.update(|items| {
                                if let Some(item) = items.iter_mut().find(|row| row.text.eq_ignore_ascii_case(&text)) {
                                    item.enabled = true;
                                } else {
                                    items.push(Instruction::new(text, true));
                                }
                            });
                            custom.set(String::new());
                            query.set(String::new());
                        }
                    }>
                        <Input attr:required=true attr:aria-label="New instruction" attr:placeholder="New instruction"
                            prop:value=move || custom.get() on:input=move |event| custom.set(event_target_value(&event))/>
                        <Button size=Size::Icon attr:r#type="submit" attr:aria-label="Add instruction"><Icon d=PLUS/></Button>
                    </form>
                </div>
            </PopoverContent>
        </Popover>
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SuggestionStatus {
    Working(u8),
    Mixed { progress: u8, passed: u8, failed: u8 },
    Ready,
    Failed,
    Applied,
}

#[derive(Clone, PartialEq)]
pub struct AgentSuggestion {
    pub id: &'static str,
    pub title: &'static str,
    pub detail: &'static str,
    pub status: SuggestionStatus,
}

/// Displays changing agent suggestion states. Only a ready suggestion can be applied.
#[component]
pub fn AgentSuggestionStack(
    #[prop(into)] suggestions: Signal<Vec<AgentSuggestion>>,
    #[prop(into)] on_apply: Callback<&'static str>,
) -> impl IntoView {
    view! {
        <section data-slot="agent-suggestion-stack" aria-label="Agent suggestions" class="grid w-full min-w-0">
            <For each=move || suggestions.with(|items| items.iter().map(|item| item.id).collect::<Vec<_>>())
                key=|id| *id children=move |id| {
                    let item = Memo::new(move |_| suggestions.with(|items| items.iter().find(|item| item.id == id).cloned()));
                    view! {
                        {move || item.get().map(|item| {
                            let status = match item.status {
                                SuggestionStatus::Working(_) => "In progress",
                                SuggestionStatus::Mixed { .. } => "Mixed results",
                                SuggestionStatus::Ready => "Ready to apply",
                                SuggestionStatus::Failed => "Needs attention",
                                SuggestionStatus::Applied => "Applied",
                            };
                            view! {
                                <article class="relative rounded-xl border bg-card p-3 shadow-sm [&+article]:-mt-px">
                                    <div class="flex items-start gap-2">
                                        <div class="grid min-w-0 flex-1 gap-1">
                                            <h3 class="text-sm font-semibold">{item.title}</h3>
                                            <p class="text-sm text-muted-foreground">{item.detail}</p>
                                        </div>
                                        <span class="flex shrink-0 items-center gap-1 rounded-md border px-1.5 py-0.5 text-xs">
                                            {(item.status == SuggestionStatus::Failed).then(|| view! { <Icon d=CIRCLE_ALERT attr:class="size-3"/> })}
                                            {(item.status == SuggestionStatus::Applied).then(|| view! { <Icon d=CHECK attr:class="size-3"/> })}
                                            {status}
                                        </span>
                                    </div>
                                    {match item.status {
                                        SuggestionStatus::Working(percent) => view! {
                                            <Progress class="mt-3" aria_label=format!("Progress for {}", item.title) value=f64::from(percent) />
                                        }.into_any(),
                                        SuggestionStatus::Mixed { progress, passed, failed } => view! {
                                            <Progress class="mt-3" aria_label=format!("Progress for {}", item.title) value=f64::from(progress) />
                                            <p class="mt-1 text-xs text-muted-foreground">{format!("{passed} checks passed · {failed} failed")}</p>
                                        }.into_any(),
                                        SuggestionStatus::Ready => view! {
                                            <Button class="mt-3" size=Size::Sm attr:aria-label=format!("Apply {}", item.title)
                                                on:click=move |_| on_apply.run(id)>"Apply suggestion"</Button>
                                        }.into_any(),
                                        _ => ().into_any()
                                    }}
                                </article>
                            }
                        })}
                    }
                }/>
        </section>
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PresenceTone {
    #[default]
    Sky,
    Moss,
    Plum,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Collaborator {
    pub name: &'static str,
    pub initials: &'static str,
    pub online: bool,
    pub tone: PresenceTone,
}

/// Shows an editor's initials and presence with a textual accessible name.
#[component]
pub fn CollabAvatar(
    person: Collaborator,
    #[prop(optional)] size: PresenceSize,
    #[prop(optional, into)] image: Option<String>,
) -> impl IntoView {
    let class = match person.tone {
        PresenceTone::Sky => "bg-linear-to-br from-sky-100 to-sky-300 text-sky-950",
        PresenceTone::Moss => "bg-linear-to-br from-lime-100 to-emerald-300 text-emerald-950",
        PresenceTone::Plum => "bg-linear-to-br from-fuchsia-100 to-fuchsia-300 text-fuchsia-950",
    };
    let label = format!(
        "{}, {}",
        person.name,
        if person.online { "online" } else { "offline" }
    );
    view! {
        <span role="img" aria-label=label.clone() title=label class="inline-flex shrink-0">
            <Avatar class=match size {
                PresenceSize::Small => "size-6",
                PresenceSize::Default => "",
                PresenceSize::Medium => "size-10",
                PresenceSize::Large => "size-14",
            }>
                {image.map(|src| view! { <AvatarImage src=src alt="" /> })}
                <AvatarFallback class=class>{person.initials}</AvatarFallback>
                {person.online.then(|| view! { <AvatarBadge class="bg-emerald-500"/> })}
            </Avatar>
        </span>
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum PresenceSize {
    Small,
    #[default]
    Default,
    Medium,
    Large,
}

/// A group of editor controls with a separate group of live collaborators.
#[component]
pub fn CollabToolbar(
    people: &'static [Collaborator],
    #[prop(optional, into)] trailing: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="flex w-fit max-w-full flex-wrap items-center gap-2 rounded-xl border bg-card p-1.5 shadow-sm"
            data-slot="collab-toolbar">
            <div role="group" aria-label="Editing tools" class="flex flex-wrap items-center gap-1">
                {children()}
            </div>
            <div role="group" aria-label="Collaborators" class="flex flex-wrap items-center gap-1 border-s ps-2">
                {people.iter().copied().map(|person| view! { <CollabAvatar person=person/> }).collect_view()}
            </div>
            {trailing.map(|trailing| view! {
                <div role="group" aria-label="Workspace actions" class="flex flex-wrap items-center gap-1 border-s ps-2">
                    {trailing.run()}
                </div>
            })}
        </div>
    }
}

/// Pointer, touch, and keyboard reordering are handled by Kiln's List engine.
#[component]
pub fn SortableChecklist(
    title: &'static str,
    entries: RwSignal<Vec<ListEntry>>,
    checked: RwSignal<BTreeSet<String>>,
) -> impl IntoView {
    view! {
        <ListProvider value=entries class="w-full">
            <ListGroup id="checklist">
                <ListHeader name=title />
                <ListItems>
                    <For each=move || entries.get() key=|row| row.id.clone() children=move |row: ListEntry| {
                        let id = row.id;
                        let name = row.name;
                        let checked_id = id.clone();
                        let remove_id = id.clone();
                        let label = name.clone();
                        view! {
                            <ListItem id=id name=name>
                                {let checked_id = checked_id.clone();
                                 let remove_id = remove_id.clone();
                                 let label = label.clone();
                                 let a11y_name = format!("Complete {label}");
                                 let remove_name = format!("Remove {label}");
                                 let checked_for_view = checked_id.clone();
                                 let is_checked = Signal::derive(move || checked.with(|ids| ids.contains(&checked_for_view)));
                                 view! {
                                    <Checkbox checked=is_checked label=a11y_name on_checked_change=move |on| toggle_id(checked, &checked_id, on, true)/>
                                    <span class="min-w-0 flex-1" class:line-through=move || is_checked.get()>{label}</span>
                                    <Button size=Size::IconSm variant=Variant::Ghost attr:aria-label=remove_name on:click=move |_| {
                                        entries.update(|rows| rows.retain(|row| row.id != remove_id));
                                        checked.update(|ids| { ids.remove(&remove_id); });
                                    }><Icon d=TRASH/></Button>
                                 }}
                            </ListItem>
                        }
                    }/>
                    <Show when=move || entries.with(Vec::is_empty)>
                        <p class="px-2 py-1 text-sm text-muted-foreground">"No tasks left."</p>
                    </Show>
                </ListItems>
            </ListGroup>
        </ListProvider>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct GuideStep {
    pub title: &'static str,
    pub description: &'static str,
}

/// A controlled sequence with caller-provided step content and validation.
/// When the caller supplies a validity signal, false disables advancing.
#[component]
pub fn GuidedFlow(
    steps: &'static [GuideStep],
    current: RwSignal<usize>,
    #[prop(optional, into)] can_advance: Option<Signal<bool>>,
    #[prop(into)] on_finish: Callback<()>,
    #[prop(optional, into)] content: Option<Callback<usize, AnyView>>,
) -> impl IntoView {
    if steps.is_empty() {
        return ().into_any();
    }
    let position = move || current.get().min(steps.len() - 1);
    let progress = Signal::derive(move || (position() + 1) as f64 * 100.0 / steps.len() as f64);
    let disabled = Signal::derive(move || can_advance.is_some_and(|allowed| !allowed.get()));
    let next = move |_| {
        let at = current.get_untracked().min(steps.len() - 1);
        if !disabled.get_untracked() {
            if at + 1 == steps.len() {
                on_finish.run(());
            } else {
                current.set(at + 1);
            }
        }
    };
    view! {
        <section data-slot="guided-flow" aria-label="Setup steps" class="grid w-full min-w-0 gap-4">
            <div class="grid min-w-0 gap-2">
                <div class="text-xs font-medium text-muted-foreground" aria-live="polite">
                    {move || format!("Step {} of {}", position() + 1, steps.len())}
                </div>
                <Progress aria_label="Setup progress" value=progress />
                <h3 class="text-lg font-semibold">{move || steps[position()].title}</h3>
                <p class="text-sm text-muted-foreground">{move || steps[position()].description}</p>
            </div>
            {move || content.map(|content| content.run(position()))}
            <div class="flex flex-wrap justify-between gap-2 border-t pt-3">
                <Button variant=Variant::Outline disabled=Signal::derive(move || position() == 0)
                    on:click=move |_| current.update(|at| *at = at.saturating_sub(1))>"Back"</Button>
                <Button disabled=disabled on:click=next>
                    {move || if position() + 1 == steps.len() { "Finish setup" } else { "Continue" }}
                    <Icon d=CHEVRON_RIGHT/>
                </Button>
            </div>
        </section>
    }.into_any()
}

fn intro_storage(method: &str, key: &str, value: Option<&str>) -> Option<JsValue> {
    let storage = Reflect::get(&window(), &"localStorage".into()).ok()?;
    let action = Reflect::get(&storage, &method.into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    match value {
        Some(value) => action.call2(&storage, &key.into(), &value.into()).ok(),
        None => action.call1(&storage, &key.into()).ok(),
    }
}

fn intro_key(key: &str, mobile: bool) -> String {
    format!("{key}:{}", if mobile { "mobile" } else { "desktop" })
}

/// Read the stored preference for a particular screen presentation.
pub fn intro_dismissal(key: &str, mobile: bool) -> bool {
    intro_storage("getItem", &intro_key(key, mobile), None)
        .and_then(|value| value.as_string())
        .is_some_and(|value| value == "true")
}

/// Store or clear the dismissal for a particular screen presentation.
pub fn set_intro_dismissal(key: &str, mobile: bool, dismissed: bool) {
    let key = intro_key(key, mobile);
    if dismissed {
        intro_storage("setItem", &key, Some("true"));
    } else {
        intro_storage("removeItem", &key, None);
    }
}

/// Presents the same setup flow in a narrow-screen drawer or a desktop dialog.
#[component]
pub fn IntroDisclosure(
    title: &'static str,
    open: RwSignal<bool>,
    /// Opt in to remembering whether the visitor wants to see the intro again.
    #[prop(optional)]
    dismissal_key: Option<&'static str>,
    /// Open on mount when the visitor has not dismissed the intro on this screen size.
    #[prop(optional)]
    auto_open: bool,
    /// Force a presentation when comparing layouts in a preview.
    #[prop(optional)]
    mobile_preview: Option<bool>,
    #[prop(optional, into)]
    on_dismissal_change: Option<Callback<()>>,
    #[prop(optional, into)]
    dismissal_revision: Signal<u32>,
    children: ChildrenFn,
) -> impl IntoView {
    let narrow = use_is_mobile();
    let mobile = move || mobile_preview.unwrap_or_else(|| narrow.get());
    let dismissed = RwSignal::new(false);
    Effect::new(move |initialized: Option<()>| {
        dismissal_revision.track();
        let stored = dismissal_key.is_some_and(|key| intro_dismissal(key, mobile()));
        dismissed.set(stored);
        if initialized.is_none() && auto_open && !stored {
            open.set(true);
        }
    });
    let preference = move || {
        dismissal_key.map(|_| {
            view! {
            <label class="flex cursor-pointer items-center gap-2 border-t pt-3 text-sm">
                <Checkbox checked=dismissed
                            on_checked_change=move |checked| {
                                dismissed.set(checked);
                                if let Some(key) = dismissal_key {
                                    set_intro_dismissal(key, untrack(mobile), checked);
                                }
                                if let Some(notify) = on_dismissal_change {
                                    notify.run(());
                                }
                            } />
                "Don't show this tour automatically"
            </label>
                }
        })
    };
    view! {
        {move || {
            let children = children.clone();
            if mobile() {
                view! {
                    <Drawer open=open>
                        <DrawerTrigger>{title}</DrawerTrigger>
                        <DrawerContent class="p-4">
                            <DrawerTitle>{title}</DrawerTitle>
                            <div class="grid gap-3">{children()}{preference()}</div>
                        </DrawerContent>
                    </Drawer>
                }.into_any()
            } else {
                view! {
                    <Dialog open=open>
                        <DialogTrigger>{title}</DialogTrigger>
                        <DialogContent class="max-w-md">
                            <DialogTitle>{title}</DialogTitle>
                            {children()}{preference()}
                        </DialogContent>
                    </Dialog>
                }.into_any()
            }
        }}
    }
}
