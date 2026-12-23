//! Complete applications composed from the Kiln UI components.

use crate::site::Gallery;
use crate::icons::{Icon, ARCHIVE, ARROW_LEFT, BOOK_OPEN, CIRCLE_CHECK, ELLIPSIS, FOLDER, PLUS, SEARCH, SEND, SPARKLE, USERS};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::button_group::{ButtonGroup, ButtonGroupText};
use crate::ui::checkbox::Checkbox;
use crate::ui::clipboard::use_clipboard;
use crate::ui::code_block::{CodeBlock, CodeBlockContent, CodeBlockCopyButton};
use crate::ui::data_table::{DataColumn, DataTable};
use crate::ui::dialog::{Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::direction::{Direction, DirectionProvider};
use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger, ItemVariant};
use crate::ui::field::{Field, FieldDescription, FieldGroup, FieldLabel, FieldSeparator};
use crate::ui::input::Input;
use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput};
use crate::ui::select::Select;
use crate::ui::popover::{Align, Popover, PopoverContent, PopoverTrigger};
use crate::ui::progress::Progress;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::sheet::{SheetContent, SheetDescription, SheetHeader, SheetTitle, Side};
use crate::ui::slider::Slider;
use crate::ui::spinner::Spinner;
use crate::ui::switch::Switch;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const DASHBOARD: &str = "dashboard-01";

pub const GALLERY: Gallery = Gallery {
    slug: "full-page",
    title: "Full-page",
    summary: "Explore complete Rust pages for a dashboard, task management, a prompt playground, authentication, and right-to-left interfaces.",
    examples: &[
        (DASHBOARD, "Dashboard", "Analytics", "Track field visits with a collapsible sidebar, metrics, an interactive chart, and a data table."),
        ("tasks", "Tasks", "Work management", "Filter, sort, select, and edit a shared production list with a reusable Data Table."),
        ("playground", "Playground", "Prompt workspace", "Try three prompt modes, tune parameters, save presets, and review local runs."),
        ("authentication", "Authentication", "Account access", "Switch between account creation and sign-in, preview an email link, or choose GitHub."),
        ("rtl", "RTL", "Localization", "Try forms, settings, and directional controls in Arabic and Hebrew."),
    ],
    source: include_str!("full_pages.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        DASHBOARD => (crate::blocks::dashboard::GALLERY.render)(DASHBOARD),
        "tasks" => tasks().into_any(),
        "playground" => playground().into_any(),
        "authentication" => authentication().into_any(),
        "rtl" => rtl().into_any(),
        _ => ().into_any(),
    }
}

// <authentication>
pub fn authentication() -> impl IntoView {
    let signing_in = RwSignal::new(false);
    let notice = RwSignal::new("");
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        notice.set(if signing_in.get_untracked() {
            "Sign-in link requested for this preview."
        } else {
            "Account invitation requested for this preview."
        });
    };
    let switch = move |_| {
        signing_in.update(|signing_in| *signing_in = !*signing_in);
        notice.set("");
    };

    view! {
        <section data-full-page="authentication" class="@container min-h-dvh w-full bg-background text-foreground">
            <div class="mx-auto grid max-w-[96rem] @4xl:min-h-dvh @4xl:grid-cols-[minmax(0,0.9fr)_minmax(0,1.1fr)]">
                <aside class="relative overflow-hidden bg-[#172929] px-7 py-8 text-[#f1e8d6] @lg:px-12 @4xl:grid @4xl:content-between @4xl:gap-16 @4xl:p-14">
                    <div class="flex items-center gap-3 text-sm font-semibold">
                        <span class="grid size-9 place-items-center rounded-full border border-current" aria-hidden="true"><Icon d=BOOK_OPEN attr:class="size-5" /></span>
                        "Marginalia"
                    </div>
                    <div class="relative z-[1] mt-10 max-w-xl @4xl:mt-0">
                        <p class="max-w-[15ch] font-serif text-[clamp(2rem,1.65rem+2.5cqi,5rem)] leading-[1.03] tracking-tight">"A shared desk for people making books."</p>
                        <p class="mt-5 max-w-sm text-sm leading-relaxed text-[#d4cdbb]">"Keep manuscripts, proofs, and decisions from the whole editorial team in one workspace."</p>
                    </div>
                    <div aria-hidden="true" class="pointer-events-none absolute -end-28 -bottom-40 size-[31rem] rotate-[-26deg] rounded-[50%] border border-[#dda66b]/60 @4xl:-end-36 @4xl:-bottom-28 @4xl:size-[42rem]">
                        <div class="absolute inset-7 rounded-[50%] border border-[#dda66b]/45"></div>
                        <div class="absolute inset-14 rounded-[50%] border border-[#dda66b]/30"></div>
                    </div>
                </aside>
                <div class="flex min-w-0 flex-col gap-10 px-6 pt-5 pb-12 @lg:px-10 @4xl:p-12">
                    <div class="flex justify-end">
                        <Button variant=Variant::Ghost on:click=switch>{move || if signing_in.get() { "Create an account" } else { "Sign in" }}</Button>
                    </div>
                    <div class="mx-auto my-auto grid w-full max-w-sm gap-5">
                        <div>
                            <h2 class="font-serif text-3xl tracking-tight">{move || if signing_in.get() { "Sign in to Marginalia" } else { "Create an account" }}</h2>
                            <p class="mt-2 text-sm leading-relaxed text-muted-foreground">{move || if signing_in.get() {
                                "Request a sign-in link for your workspace."
                            } else {
                                "Use your work email to open an editorial workspace."
                            }}</p>
                        </div>
                        <form class="grid gap-4" on:submit=submit>
                            <Field>
                                <FieldLabel html_for="marginalia-email">"Work email"</FieldLabel>
                                <Input attr:id="marginalia-email" attr:name="email" attr:r#type="email" attr:autocomplete="email"
                                    attr:spellcheck="false" attr:enterkeyhint="done" attr:placeholder="editor@example.com" attr:required=true
                                    class="w-full" on:input=move |_| notice.set("") />
                            </Field>
                            <Button attr:r#type="submit" class="w-full">{move || if signing_in.get() { "Request sign-in link" } else { "Continue with email" }}</Button>
                        </form>
                        <FieldSeparator>"Or continue with"</FieldSeparator>
                        <Button variant=Variant::Outline class="w-full" on:click=move |_| notice.set("GitHub selected for this preview.")>
                            "GitHub"
                        </Button>
                        <p class="min-h-5 text-sm text-muted-foreground" role="status">{notice}</p>
                        <div class="flex flex-wrap items-center gap-x-3 gap-y-1 border-t pt-3 text-sm">
                            <Dialog>
                                <DialogTrigger variant=Variant::Link class="px-0!">"Terms"</DialogTrigger>
                                <DialogContent>
                                    <DialogTitle>"Demo terms"</DialogTitle>
                                    <DialogDescription>"Marginalia illustrates account access with sample data. This preview does not create accounts or send email."</DialogDescription>
                                </DialogContent>
                            </Dialog>
                            <Dialog>
                                <DialogTrigger variant=Variant::Link class="px-0!">"Privacy"</DialogTrigger>
                                <DialogContent>
                                    <DialogTitle>"Demo privacy"</DialogTitle>
                                    <DialogDescription>"The address you enter stays in this page for this session."</DialogDescription>
                                </DialogContent>
                            </Dialog>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </authentication>

// <tasks>
const TASK_STATES: &[&str] = &["Backlog", "Ready", "In progress", "Done", "Canceled"];
const TASK_PRIORITIES: &[&str] = &["Low", "Medium", "High"];
const TASK_LABELS: &[&str] = &["Editorial", "Design", "Production"];

#[derive(Clone, PartialEq)]
struct PublishingTask {
    id: u32,
    title: String,
    label: String,
    status: String,
    priority: String,
    favorite: bool,
}

fn task_sample() -> Vec<PublishingTask> {
    [
        ("Check captions for the spring proof", "Editorial", "In progress", "High"),
        ("Reserve the paper stock", "Production", "Ready", "Medium"),
        ("Review the jacket typography", "Design", "Backlog", "High"),
        ("Approve the illustration credits", "Editorial", "Done", "Medium"),
        ("Print the color samples", "Production", "Ready", "Low"),
        ("Collect contributor biographies", "Editorial", "In progress", "Medium"),
        ("Check page numbers in the index", "Editorial", "Backlog", "Low"),
        ("Prepare the print-ready cover", "Design", "Ready", "High"),
        ("Confirm delivery with the bindery", "Production", "Done", "High"),
        ("Send the backlist to the archive", "Production", "Canceled", "Low"),
        ("Set the title page for the sampler", "Design", "Backlog", "Medium"),
        ("Review the glossary proof", "Editorial", "In progress", "High"),
    ].into_iter().enumerate().map(|(index, (title, label, status, priority))| PublishingTask {
        id: 401 + index as u32, title: title.into(), label: label.into(),
        status: status.into(), priority: priority.into(), favorite: false,
    }).collect()
}

fn task_facet(name: &'static str, options: Vec<(&'static str, RwSignal<bool>)>) -> impl IntoView {
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger><Icon d=PLUS />{name}</DropdownMenuTrigger>
            <DropdownMenuContent>
                {options.into_iter().map(|(label, state)| view! {
                    <DropdownMenuCheckboxItem checked=state>{label}</DropdownMenuCheckboxItem>
                }).collect_view()}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}

pub fn tasks() -> impl IntoView {
    let rows = RwSignal::new(task_sample());
    let status_filters = TASK_STATES.iter().map(|&value| (value, RwSignal::new(false))).collect::<Vec<_>>();
    let priority_filters = TASK_PRIORITIES.iter().map(|&value| (value, RwSignal::new(false))).collect::<Vec<_>>();
    let facets = StoredValue::new([status_filters.clone(), priority_filters.clone()]);
    let only_favorites = RwSignal::new(false);
    let active = Memo::new(move |_| only_favorites.get() || facets.with_value(|filters| filters.iter().flatten().any(|(_, on)| on.get())));
    let filtered = Signal::derive(move || {
        let favorites = only_favorites.get();
        let [statuses, priorities] = facets.with_value(|facets| facets.each_ref().map(|values| values.iter()
            .filter_map(|(label, on)| on.get().then_some(*label)).collect::<Vec<_>>()));
        rows.with(|rows| rows.iter().filter(|row| {
            (!favorites || row.favorite)
                && (statuses.is_empty() || statuses.contains(&row.status.as_str()))
                && (priorities.is_empty() || priorities.contains(&row.priority.as_str()))
        }).cloned().collect::<Vec<_>>())
    });
    let editor = RwSignal::new(false);
    let edited = RwSignal::new(None::<u32>);
    let removed = RwSignal::new(None::<PublishingTask>);
    let next_id = StoredValue::new(413u32);
    let notice = RwSignal::new("");
    let title = RwSignal::new(String::new());
    let label = RwSignal::new(TASK_LABELS[0].to_owned());
    let status = RwSignal::new(TASK_STATES[0].to_owned());
    let priority = RwSignal::new(TASK_PRIORITIES[1].to_owned());
    let new_id = move || {
        let id = next_id.get_value();
        next_id.set_value(id + 1);
        id
    };
    let open_task = move |row: Option<PublishingTask>| {
        edited.set(row.as_ref().map(|row| row.id));
        let row = row.unwrap_or(PublishingTask {
            id: 0, title: String::new(), label: TASK_LABELS[0].into(),
            status: TASK_STATES[0].into(), priority: TASK_PRIORITIES[1].into(), favorite: false,
        });
        title.set(row.title);
        label.set(row.label);
        status.set(row.status);
        priority.set(row.priority);
        editor.set(true);
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let title = title.get_untracked();
        let title = title.trim();
        if title.is_empty() { return; }
        let existing = edited.get_untracked();
        let mut task = PublishingTask {
            id: existing.unwrap_or_else(new_id), title: title.into(), label: label.get_untracked(),
            status: status.get_untracked(), priority: priority.get_untracked(), favorite: false,
        };
        rows.update(|rows| {
            if let Some(previous) = rows.iter_mut().find(|row| row.id == task.id) {
                task.favorite = previous.favorite;
                *previous = task;
            } else {
                rows.insert(0, task);
            }
        });
        notice.set(if existing.is_some() { "Task updated." } else { "Task added." });
        editor.set(false);
    };
    let columns = vec![
        DataColumn::new("id", "Task", |row: PublishingTask| view! {
            <span class="font-mono text-xs text-muted-foreground">{format!("ED-{}", row.id)}</span>
        }.into_any()).sortable_by(|a, b| a.id.cmp(&b.id))
            .searchable(|row| format!("ED-{}", row.id)),
        DataColumn::new("title", "Title", |row: PublishingTask| view! {
            <span class="flex min-w-52 items-center gap-2">
                <Badge variant=BadgeVariant::Outline>{row.label}</Badge>
                <span class="whitespace-normal font-medium">{row.title}</span>
                {row.favorite.then(|| view! { <span aria-label="Favorite" class="text-amber-700 dark:text-amber-300">"★"</span> })}
            </span>
        }.into_any()).hideable(false).sortable_by(|a, b| a.title.cmp(&b.title)).searchable(|row| row.title.clone()),
        DataColumn::new("status", "Status", |row: PublishingTask| view! {
            <Badge variant=match row.status.as_str() {
                "Done" => BadgeVariant::Success,
                "In progress" => BadgeVariant::Info,
                "Canceled" => BadgeVariant::Destructive,
                _ => BadgeVariant::Secondary,
            }>{row.status}</Badge>
        }.into_any()).sortable_by(|a, b| a.status.cmp(&b.status)),
        DataColumn::new("priority", "Priority", |row: PublishingTask| view! {
            <span class="text-sm">{row.priority}</span>
        }.into_any()).sortable_by(|a, b| TASK_PRIORITIES.iter().position(|&p| p == a.priority)
            .cmp(&TASK_PRIORITIES.iter().position(|&p| p == b.priority))),
        DataColumn::new("actions", "Actions", move |row: PublishingTask| {
            let id = row.id;
            let edit = row.clone();
            let copy = row.clone();
            let favorite = if row.favorite { "Remove favorite" } else { "Favorite" };
            view! {
                <DropdownMenu>
                    <DropdownMenuTrigger variant=Variant::Ghost size=Size::IconSm attr:aria-label=format!("Actions for ED-{id}")>
                        <Icon d=ELLIPSIS />
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align=Align::End>
                        <DropdownMenuItem on:click=move |_| open_task(Some(edit.clone()))>"Edit"</DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| {
                            let mut row = copy.clone();
                            row.id = new_id();
                            row.title.push_str(" (copy)");
                            row.favorite = false;
                            rows.update(|rows| rows.insert(0, row));
                            notice.set("Task duplicated.");
                        }>"Make a copy"</DropdownMenuItem>
                        <DropdownMenuItem on:click=move |_| rows.update(|rows| {
                            if let Some(row) = rows.iter_mut().find(|row| row.id == id) { row.favorite = !row.favorite; }
                        })>{favorite}</DropdownMenuItem>
                        <DropdownMenuSeparator />
                        <DropdownMenuItem variant=ItemVariant::Destructive on:click=move |_| {
                            rows.update(|rows| {
                                if let Some(position) = rows.iter().position(|row| row.id == id) {
                                    removed.set(Some(rows.remove(position)));
                                }
                            });
                            notice.set("Task removed.");
                        }>"Delete"</DropdownMenuItem>
                    </DropdownMenuContent>
                </DropdownMenu>
            }.into_any()
        }).hideable(false).hide_heading().class("text-end"),
    ];
    view! {
        <section data-full-page="tasks" class="@container min-h-dvh w-full bg-background text-foreground">
            <div class="mx-auto grid max-w-7xl gap-7 p-5 @2xl:p-9">
                <header class="flex flex-wrap items-start justify-between gap-4 border-b pb-6">
                    <div>
                        <p class="mb-2 text-sm font-medium text-muted-foreground">"Marginalia / Spring list"</p>
                        <h2 class="font-serif text-4xl tracking-tight">"Production tasks"</h2>
                        <p class="mt-2 text-sm text-muted-foreground">"Track work from first proof to delivery."</p>
                    </div>
                    <Avatar><AvatarFallback>"MP"</AvatarFallback></Avatar>
                </header>
                <div class="flex flex-wrap items-center gap-2">
                    {task_facet("Status", status_filters)}
                    {task_facet("Priority", priority_filters)}
                    <Button variant=Variant::Outline attr:aria-pressed=move || only_favorites.get().to_string()
                        on:click=move |_| only_favorites.update(|show| *show = !*show)>"Favorites"</Button>
                    <Show when=move || active.get()>
                        <Button variant=Variant::Ghost on:click=move |_| {
                            only_favorites.set(false);
                            facets.with_value(|filters| filters.iter().flatten().for_each(|(_, on)| on.set(false)));
                        }>"Clear filters"</Button>
                    </Show>
                    <Dialog open=editor>
                        <Button class="ms-auto" attr:aria-haspopup="dialog" on:click=move |_| open_task(None)>
                            <Icon d=PLUS />"Add task"
                        </Button>
                        <DialogContent>
                            <DialogHeader>
                                <DialogTitle>{move || if edited.get().is_some() { "Edit task" } else { "Add task" }}</DialogTitle>
                                <DialogDescription>"Set the title, label, status, and priority."</DialogDescription>
                            </DialogHeader>
                            <form class="grid gap-4" on:submit=submit>
                                <FieldGroup class="gap-3!">
                                    <Field>
                                        <FieldLabel html_for="publishing-task-title">"Title"</FieldLabel>
                                        <Input attr:id="publishing-task-title" attr:required=true attr:maxlength="120"
                                            prop:value=move || title.get() on:input=move |event| title.set(event_target_value(&event)) />
                                    </Field>
                                    {[
                                        ("publishing-task-label", "Label", label, TASK_LABELS),
                                        ("publishing-task-state", "Status", status, TASK_STATES),
                                        ("publishing-task-priority", "Priority", priority, TASK_PRIORITIES),
                                    ].map(|(id, caption, chosen, options)| view! {
                                        <Field>
                                            <FieldLabel html_for=id>{caption}</FieldLabel>
                                            <Select id=id label=caption class="w-full" value=chosen on_change=move |value| chosen.set(value)>
                                                {options.iter().map(|&option| view! {
                                                    <option value=option>{option}</option>
                                                }).collect_view()}
                                            </Select>
                                        </Field>
                                    }).collect_view()}
                                </FieldGroup>
                                <DialogFooter>
                                    <DialogClose>"Cancel"</DialogClose>
                                    <Button attr:r#type="submit" disabled=Signal::derive(move || title.with(|text| text.trim().is_empty()))>"Save task"</Button>
                                </DialogFooter>
                            </form>
                        </DialogContent>
                    </Dialog>
                </div>
                <DataTable rows=filtered columns=columns row_key=|row: &PublishingTask| format!("ED-{}", row.id)
                    label="Production tasks" filter_label="Search tasks" page_size=5 page_sizes=vec![5, 10, 20] selectable=true header_menus=true />
                <div class="flex items-center gap-2 text-sm">
                    <p role="status" class="text-muted-foreground">{notice}</p>
                    <Show when=move || removed.with(Option::is_some)>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| {
                            if let Some(task) = removed.try_update(Option::take).flatten() {
                                rows.update(|rows| rows.insert(0, task));
                                notice.set("Task restored.");
                            }
                        }>"Undo deletion"</Button>
                    </Show>
                </div>
            </div>
        </section>
    }
}
// </tasks>

// <playground>
#[derive(Clone, Copy, PartialEq)]
struct RunSettings {
    mode: &'static str,
    model: &'static str,
    temperature: u32,
    length: u32,
    top_p: u32,
}

const PLAY_MODES: &[&str] = &["Complete", "Insert", "Edit"];
const PLAY_MODELS: &[&str] = &["Quill", "Folio", "Vellum"];
const PLAY_DEFAULT: RunSettings = RunSettings { mode: "Complete", model: "Quill", temperature: 56, length: 256, top_p: 90 };
const PLAY_PROMPT: &str = "Preview the spring exhibition in one sentence.";

fn playground_link(settings: RunSettings) -> String {
    let origin = window().location().origin().unwrap_or_default();
    format!(
        "{origin}/view/examples/playground?mode={}&model={}&temp={}&length={}&top-p={}",
        settings.mode, settings.model, settings.temperature, settings.length, settings.top_p,
    )
}

fn playground_settings() -> RunSettings {
    let query = window().location().search().unwrap_or_default();
    let value = |name| query.trim_start_matches('?').split('&')
        .filter_map(|part| part.split_once('=')).find_map(|(key, value)| (key == name).then_some(value));
    let named = |name, options: &'static [&'static str], fallback| {
        value(name).and_then(|picked| options.iter().copied().find(|&option| option == picked)).unwrap_or(fallback)
    };
    let number = |name, min, max, fallback| value(name)
        .and_then(|raw| raw.parse::<u32>().ok()).filter(|&n| n >= min && n <= max).unwrap_or(fallback);
    RunSettings {
        mode: named("mode", PLAY_MODES, PLAY_DEFAULT.mode),
        model: named("model", PLAY_MODELS, PLAY_DEFAULT.model),
        temperature: number("temp", 0, 200, PLAY_DEFAULT.temperature),
        length: number("length", 16, 512, PLAY_DEFAULT.length),
        top_p: number("top-p", 1, 100, PLAY_DEFAULT.top_p),
    }
}

#[derive(Clone)]
struct PlayRun {
    id: usize,
    settings: RunSettings,
    prompt: String,
    instruction: String,
    output: String,
}

fn sample_playback(settings: RunSettings, prompt: &str, instruction: &str) -> String {
    let continuation = match (settings.model, settings.temperature >= 75 && settings.top_p >= 50) {
        ("Folio", _) => "The first edition brings together sketches, type samples, and finished prints.",
        ("Vellum", _) => "Browse the edition, then add the gallery dates to your calendar.",
        (_, true) => "Follow the ink from the printer’s workshop to the gallery wall.",
        _ => "The exhibition opens on Saturday with a walk-through led by the printmakers.",
    };
    let generated = match settings.mode {
        "Insert" if prompt.contains("{{insert}}") => prompt.replacen("{{insert}}", continuation, 1),
        "Edit" => {
            let text = prompt.split_whitespace().collect::<Vec<_>>().join(" ");
            let instruction = instruction.to_lowercase();
            if instruction.contains("lowercase") { text.to_lowercase() }
            else if instruction.contains("uppercase") { text.to_uppercase() }
            else { text }
        }
        _ => format!("{prompt}\n\n{continuation}"),
    };
    generated.chars().take(settings.length as usize).collect()
}

fn sampling_slider(name: &'static str, min: f64, max: f64, value: RwSignal<Vec<f64>>) -> impl IntoView {
    view! {
        <div class="grid gap-3">
            <div class="flex items-center justify-between gap-2 text-sm">
                <span class="font-medium">{name}</span>
                <span class="tabular-nums text-muted-foreground">{move || value.with(|value| format!("{:.2}", value[0]))}</span>
            </div>
            <Slider label=name min=min max=max step=0.01 large_step=0.1 value=value />
        </div>
    }
}

pub fn playground() -> impl IntoView {
    let initial = playground_settings();
    let mode = RwSignal::new(initial.mode.to_owned());
    let model = RwSignal::new(initial.model.to_owned());
    let temperature = RwSignal::new(vec![initial.temperature as f64 / 100.0]);
    let length = RwSignal::new(vec![initial.length as f64]);
    let top_p = RwSignal::new(vec![initial.top_p as f64 / 100.0]);
    let prompt = RwSignal::new(PLAY_PROMPT.to_owned());
    let instruction = RwSignal::new(String::new());
    let runs = RwSignal::new(Vec::<PlayRun>::new());
    let next = StoredValue::new(1usize);
    let result = RwSignal::new(String::new());
    let notice = RwSignal::new("");
    let presets = RwSignal::new(vec![
        ("Balanced copy".to_owned(), PLAY_DEFAULT, false),
        ("Short revision".to_owned(), RunSettings { mode: "Edit", model: "Folio", temperature: 25, length: 96, top_p: 55 }, false),
        ("Exhibition insert".to_owned(), RunSettings { mode: "Insert", model: "Vellum", ..PLAY_DEFAULT }, false),
    ]);
    let chosen = RwSignal::new(String::new());
    let preset_name = RwSignal::new(String::new());
    let preset_error = RwSignal::new("");
    let save_open = RwSignal::new(false);
    let history_open = RwSignal::new(false);
    let settings = Signal::derive(move || RunSettings {
        mode: PLAY_MODES.iter().copied().find(|&name| mode.with(|value| value == name)).unwrap_or(PLAY_DEFAULT.mode),
        model: PLAY_MODELS.iter().copied().find(|&name| model.with(|value| value == name)).unwrap_or(PLAY_DEFAULT.model),
        temperature: temperature.with(|value| (value[0] * 100.0).round() as u32),
        length: length.with(|value| value[0] as u32),
        top_p: top_p.with(|value| (value[0] * 100.0).round() as u32),
    });
    let apply = move |settings: RunSettings| {
        mode.set(settings.mode.into());
        model.set(settings.model.into());
        temperature.set(vec![settings.temperature as f64 / 100.0]);
        length.set(vec![settings.length as f64]);
        top_p.set(vec![settings.top_p as f64 / 100.0]);
    };
    let load = move |name: String| {
        if let Some(settings) = presets.with_untracked(|presets| presets.iter().find(|(title, _, _)| *title == name).map(|p| p.1)) {
            apply(settings);
            notice.set("Preset loaded.");
        }
        chosen.set(name);
    };
    let save = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let name = preset_name.get_untracked().trim().to_owned();
        if name.is_empty() {
            preset_error.set("Enter a preset name.");
            return;
        }
        if presets.with_untracked(|presets| presets.iter().any(|(previous, _, custom)| *previous == name && !custom)) {
            preset_error.set("Choose a name different from the built-in presets.");
            return;
        }
        presets.update(|presets| {
            let settings = settings.get_untracked();
            if let Some(preset) = presets.iter_mut().find(|preset| preset.0 == name) { preset.1 = settings; }
            else { presets.push((name.clone(), settings, true)); }
        });
        chosen.set(name);
        preset_error.set("");
        notice.set("Preset saved for this session.");
        save_open.set(false);
    };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        let prompt = prompt.get_untracked();
        let prompt = prompt.trim();
        if prompt.is_empty() { return; }
        let id = next.get_value();
        next.set_value(id + 1);
        let settings = settings.get_untracked();
        let instruction = instruction.get_untracked();
        let output = sample_playback(settings, prompt, &instruction);
        result.set(output.clone());
        runs.update(|runs| runs.insert(0, PlayRun { id, settings, prompt: prompt.into(), instruction, output }));
        notice.set("Preview ready.");
    };
    let share = Signal::derive(move || playground_link(settings.get()));
    let (copied, copy_link) = use_clipboard(share, 2000, None);
    let rust = Signal::derive(move || {
        let RunSettings { mode, model, temperature, length, top_p } = settings.get();
        format!("let mode = {mode:?};\nlet model = {model:?};\nlet temperature = {:.2};\nlet max_characters = {length};\nlet top_p = {:.2};", temperature as f64 / 100.0, top_p as f64 / 100.0)
    });
    view! {
        <section data-full-page="playground" class="@container min-h-dvh w-full bg-background text-foreground">
            <div class="mx-auto grid max-w-7xl gap-5 p-5 @2xl:p-9">
                <header class="flex flex-wrap items-center justify-between gap-4 border-b pb-5">
                    <div>
                        <h2 class="flex items-center gap-2 font-serif text-4xl tracking-tight"><Icon d=SPARKLE attr:class="size-6 shrink-0" />"Prompt playground"</h2>
                        <p class="mt-2 text-sm text-muted-foreground">"Tune a prompt and preview a local sample response."</p>
                    </div>
                    <div class="flex flex-wrap items-center gap-2">
                        {move || {
                            let options = presets.get();
                            view! {
                                <Select label="Load a preset" value=chosen on_change=load>
                                    <option value="">"Load a preset…"</option>
                                    {options.into_iter().map(|(name, _, _)| {
                                        let value = name.clone();
                                        view! { <option value=value>{name}</option> }
                                    }).collect_view()}
                                </Select>
                            }
                        }}
                        <Dialog open=save_open>
                            <DialogTrigger on:click=move |_| preset_error.set("")>"Save preset"</DialogTrigger>
                            <DialogContent>
                                <DialogTitle>"Save preset"</DialogTitle>
                                <DialogDescription>"Save the current mode, model, and sampling settings for this session."</DialogDescription>
                                <form class="grid gap-3" on:submit=save>
                                    <Field>
                                        <FieldLabel html_for="play-preset-name">"Preset name"</FieldLabel>
                                        <Input attr:id="play-preset-name" attr:required=true attr:maxlength="40"
                                            prop:value=move || preset_name.get() on:input=move |event| {
                                                preset_name.set(event_target_value(&event));
                                                preset_error.set("");
                                            } />
                                    </Field>
                                    <p role="status" class="text-sm text-destructive">{preset_error}</p>
                                    <DialogFooter><DialogClose>"Cancel"</DialogClose><Button attr:r#type="submit">"Save"</Button></DialogFooter>
                                </form>
                            </DialogContent>
                        </Dialog>
                        <Dialog>
                            <DialogTrigger>"View code"</DialogTrigger>
                            <DialogContent>
                                <DialogTitle>"Rust settings"</DialogTitle>
                                <DialogDescription>"Copy the current settings into a Rust application."</DialogDescription>
                                <CodeBlock><CodeBlockContent code=rust /><CodeBlockCopyButton value=rust /></CodeBlock>
                            </DialogContent>
                        </Dialog>
                        <Dialog>
                            <DialogTrigger>"Share"</DialogTrigger>
                            <DialogContent>
                                <DialogTitle>"Share settings"</DialogTitle>
                                <DialogDescription>"The link includes the controls’ values. Prompt text and history stay in this session."</DialogDescription>
                                <Field>
                                    <FieldLabel html_for="play-share-url">"Link"</FieldLabel>
                                    <Input attr:id="play-share-url" attr:readonly=true prop:value=move || share.get() />
                                </Field>
                                <Button on:click=move |_| copy_link()>{move || if copied.get() { "Copied link" } else { "Copy link" }}</Button>
                            </DialogContent>
                        </Dialog>
                        <DropdownMenu>
                            <DropdownMenuTrigger>"Actions"</DropdownMenuTrigger>
                            <DropdownMenuContent align=Align::End>
                                <DropdownMenuItem on:click=move |_| {
                                    apply(PLAY_DEFAULT);
                                    chosen.set(String::new());
                                    prompt.set(PLAY_PROMPT.into());
                                    instruction.set(String::new());
                                    result.set(String::new());
                                    notice.set("Playground reset.");
                                }>"Reset settings and editor"</DropdownMenuItem>
                                <DropdownMenuItem on:click=move |_| {
                                    let name = chosen.get_untracked();
                                    if !presets.with_untracked(|presets| presets.iter().any(|(label, _, custom)| label == &name && *custom)) {
                                        notice.set("Choose a saved preset to remove.");
                                        return;
                                    }
                                    presets.update(|presets| presets.retain(|(label, _, custom)| label != &name || !custom));
                                    chosen.set(String::new());
                                    notice.set("Saved preset removed.");
                                }>"Remove saved preset"</DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    </div>
                </header>
                <form class="grid min-w-0 gap-5 @4xl:grid-cols-[minmax(0,1fr)_16rem]" on:submit=submit>
                    <aside class="grid content-start gap-5 rounded-xl border bg-card p-4 @4xl:col-start-2 @4xl:row-start-1">
                        <Field>
                            <span class="text-sm font-medium">"Mode"</span>
                            <div role="group" aria-label="Mode" class="flex flex-wrap gap-1">
                                {PLAY_MODES.iter().map(|&option| view! {
                                    <Button size=Size::Sm variant=Variant::Outline class="aria-pressed:bg-muted aria-pressed:border-foreground"
                                        attr:aria-pressed=move || mode.with(|mode| mode == option).to_string()
                                        on:click=move |_| mode.set(option.into())>{option}</Button>
                                }).collect_view()}
                            </div>
                        </Field>
                        <Field>
                            <FieldLabel html_for="play-model">"Model"</FieldLabel>
                            <Select id="play-model" label="Model" class="w-full" value=model on_change=move |picked| model.set(picked)>
                                {PLAY_MODELS.iter().map(|&name| view! { <option value=name>{name}</option> }).collect_view()}
                            </Select>
                        </Field>
                        <div class="grid gap-6">
                            {sampling_slider("Temperature", 0.0, 2.0, temperature)}
                            <Slider title="Maximum characters" label="Maximum characters" min=16.0 max=512.0 value=length />
                            {sampling_slider("Top P", 0.01, 1.0, top_p)}
                        </div>
                    </aside>
                    <div class="grid min-w-0 content-start gap-4 @4xl:col-start-1 @4xl:row-start-1">
                        <Field>
                            <FieldLabel html_for="play-prompt">"Prompt"</FieldLabel>
                            <Textarea attr:id="play-prompt" attr:required=true attr:maxlength="4000" class="min-h-36 bg-card"
                                prop:value=move || prompt.get() on:input=move |event| prompt.set(event_target_value(&event)) />
                            <FieldDescription>{move || match mode.get().as_str() {
                                "Insert" => "Place {{insert}} where the response should go.",
                                "Edit" => "Add an instruction to see how the text can be transformed.",
                                _ => "Add a prompt to continue with a sample passage.",
                            }}</FieldDescription>
                        </Field>
                        <Show when=move || mode.with(|mode| mode == "Edit")>
                            <Field>
                                <FieldLabel html_for="play-instruction">"Edit instruction"</FieldLabel>
                                <Input attr:id="play-instruction" attr:placeholder="Convert to uppercase"
                                    prop:value=move || instruction.get() on:input=move |event| instruction.set(event_target_value(&event)) />
                            </Field>
                        </Show>
                        <section aria-label="Response" class="rounded-xl border bg-muted/30 p-4">
                            <h3 class="mb-2 text-sm font-semibold">"Response"</h3>
                            <p data-play-result="" class="min-h-16 whitespace-pre-wrap wrap-anywhere text-sm leading-relaxed" aria-live="polite">
                                {move || result.with(|result| if result.is_empty() { "Run the prompt to see a response here.".into() } else { result.clone() })}
                            </p>
                        </section>
                        <div class="flex flex-wrap items-center gap-2">
                            <Button attr:r#type="submit">"Run prompt"</Button>
                            <Button variant=Variant::Outline attr:aria-haspopup="dialog" on:click=move |_| history_open.set(true)>"Show history"</Button>
                            <p role="status" class="text-sm text-muted-foreground">{notice}</p>
                        </div>
                    </div>
                </form>
                <Dialog open=history_open>
                    <SheetContent side=Side::Right>
                        <SheetHeader><SheetTitle>"Run history"</SheetTitle><SheetDescription>"Restore the settings and response from a past run."</SheetDescription></SheetHeader>
                        <div class="grid gap-2 p-4 pt-0">
                            <Show when=move || runs.with(Vec::is_empty)><p class="text-muted-foreground">"No prompts run yet."</p></Show>
                            <For each=move || runs.get() key=|run| run.id children=move |run| {
                                let caption = format!("{} with {}", run.settings.mode, run.settings.model);
                                let question = run.prompt.clone();
                                view! {
                                    <button type="button" class="grid min-w-0 gap-1 rounded-lg border p-3 text-start hover:bg-muted"
                                        on:click=move |_| {
                                            apply(run.settings);
                                            prompt.set(run.prompt.clone());
                                            instruction.set(run.instruction.clone());
                                            result.set(run.output.clone());
                                            history_open.set(false);
                                            notice.set("Run restored.");
                                        }>
                                        <span class="text-xs font-medium text-muted-foreground">{caption}</span>
                                        <span class="line-clamp-2 wrap-anywhere">{question}</span>
                                    </button>
                                }
                            } />
                        </div>
                    </SheetContent>
                </Dialog>
            </div>
        </section>
    }
}
// </playground>

// <rtl>
#[derive(Clone, Copy)]
enum RtlLanguage {
    Arabic,
    Hebrew,
}

impl RtlLanguage {
    fn text(self, arabic: &'static str, hebrew: &'static str) -> &'static str {
        match self { Self::Arabic => arabic, Self::Hebrew => hebrew }
    }
}

const RTL_CARD: &str = "grid min-w-0 content-start gap-4 rounded-xl border bg-card p-4 @lg:p-5";
const RTL_TITLE: &str = "text-base font-semibold";

pub fn rtl() -> impl IntoView {
    let language = RwSignal::new("ar".to_owned());
    let locale = Signal::derive(move || if language.with(|code| code == "he") { RtlLanguage::Hebrew } else { RtlLanguage::Arabic });
    let message = RwSignal::new(String::new());
    let order_name = RwSignal::new(String::new());
    let reference = RwSignal::new(String::new());
    view! {
        <section data-full-page="rtl" dir="rtl" lang=move || locale.get().text("ar", "he")
            class="@container min-h-dvh w-full bg-background text-foreground">
            <DirectionProvider direction=Direction::Rtl>
                <div class="mx-auto grid max-w-7xl gap-6 p-5 @2xl:p-9">
                    <header class="flex flex-wrap items-center justify-between gap-4 border-b pb-5">
                        <div>
                            <h2 class="text-3xl font-semibold tracking-tight">{move || locale.get().text("استوديو المرسى", "סטודיו הרציף")}</h2>
                            <p class="mt-2 text-sm text-muted-foreground">{move || locale.get().text("مساحة عمل من اليمين إلى اليسار", "סביבת עבודה מימין לשמאל")}</p>
                        </div>
                        <Select label="Preview language" value=language on_change=move |value| language.set(value)>
                            <option value="ar">"العربية"</option>
                            <option value="he">"עברית"</option>
                        </Select>
                    </header>
                    {move || rtl_workspace(locale.get(), order_name, reference, message)}
                </div>
            </DirectionProvider>
        </section>
    }
}

fn rtl_workspace(
    locale: RtlLanguage,
    order_name: RwSignal<String>,
    reference: RwSignal<String>,
    message: RwSignal<String>,
) -> impl IntoView {
    let t = move |ar, he| locale.text(ar, he);
    let feedback = RwSignal::new("");
    let billing_same = RwSignal::new(true);
    let running = RwSignal::new(false);
    let verified = RwSignal::new(false);
    let discovery = RwSignal::new("search".to_owned());
    let theme = RwSignal::new("paper".to_owned());
    let page = RwSignal::new(1usize);
    let needle = RwSignal::new(String::new());
    let samples = [t("ألوان الميناء", "צבעי הנמל"), t("ورق الطباعة", "נייר דפוס"), t("دفتر المعرض", "מחברת תערוכה")];
    let send_message = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if message.with_untracked(|message| !message.trim().is_empty()) {
            message.set(String::new());
            feedback.set(t("تمت معاينة إرسال الرسالة.", "שליחת ההודעה הוצגה בתצוגה מקדימה."));
        }
    };
    view! {
        <div class="grid gap-4 @3xl:grid-cols-2 @6xl:grid-cols-3">
            <section class=RTL_CARD>
                <div>
                    <h3 class=RTL_TITLE>{t("بيانات الطلب", "פרטי ההזמנה")}</h3>
                    <p class="mt-1 text-sm text-muted-foreground">{t("راجع نموذج الفاتورة التجريبية.", "בדקו את טופס החשבונית לדוגמה.")}</p>
                </div>
                <form class="grid gap-4" on:submit=move |event: leptos::ev::SubmitEvent| {
                    event.prevent_default();
                    feedback.set(t("تم حفظ الطلب في المعاينة.", "ההזמנה נשמרה בתצוגה המקדימה."));
                }
                on:reset=move |_| {
                    order_name.set(String::new());
                    reference.set(String::new());
                    billing_same.set(true);
                    feedback.set("");
                }>
                    <Field>
                        <FieldLabel html_for="rtl-billing-name">{t("اسم العميل", "שם הלקוח")}</FieldLabel>
                        <Input attr:id="rtl-billing-name" attr:required=true attr:autocomplete="name" attr:dir="auto"
                            prop:value=move || order_name.get() on:input=move |event| order_name.set(event_target_value(&event)) />
                    </Field>
                    <div class="grid gap-3 @lg:grid-cols-2">
                        <Field>
                            <FieldLabel html_for="rtl-billing-code">{t("رقم الطلب", "מספר הזמנה")}</FieldLabel>
                            <Input attr:id="rtl-billing-code" attr:required=true attr:dir="ltr" attr:placeholder="MR-104"
                                prop:value=move || reference.get() on:input=move |event| reference.set(event_target_value(&event)) />
                        </Field>
                        <Field>
                            <FieldLabel html_for="rtl-billing-copies">{t("عدد النسخ", "מספר עותקים")}</FieldLabel>
                            <Input attr:id="rtl-billing-copies" attr:r#type="number" attr:min="1" attr:value="1" attr:required=true />
                        </Field>
                    </div>
                    <div class="flex items-center gap-2">
                        <Checkbox id="rtl-billing-same" checked=billing_same on_checked_change=move |on| billing_same.set(on) />
                        <FieldLabel html_for="rtl-billing-same">{t("عنوان الفوترة هو عنوان الشحن", "כתובת החיוב זהה לכתובת המשלוח")}</FieldLabel>
                    </div>
                    <Show when=move || !billing_same.get()>
                        <Field>
                            <FieldLabel html_for="rtl-billing-address">{t("عنوان الفوترة", "כתובת לחיוב")}</FieldLabel>
                            <Input attr:id="rtl-billing-address" attr:required=true attr:autocomplete="billing street-address" />
                        </Field>
                    </Show>
                    <Field>
                        <FieldLabel html_for="rtl-billing-notes">{t("ملاحظات", "הערות")}</FieldLabel>
                        <Textarea attr:id="rtl-billing-notes" attr:rows="2" attr:dir="auto" />
                    </Field>
                    <div class="flex flex-wrap gap-2">
                        <Button attr:r#type="submit">{t("معاينة الطلب", "תצוגה מקדימה")}</Button>
                        <Button variant=Variant::Outline attr:r#type="reset">{t("إعادة التعيين", "איפוס")}</Button>
                    </div>
                </form>
            </section>

            <div class="grid content-start gap-4">
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("فريق المشروع", "צוות הפרויקט")}</h3>
                    <div class="flex -space-x-2 space-x-reverse" aria-hidden="true">
                        {["NA", "ML", "RJ"].map(|initials| view! {
                            <Avatar class="ring-2 ring-card"><AvatarFallback>{initials}</AvatarFallback></Avatar>
                        }).collect_view()}
                    </div>
                    <p class="text-sm text-muted-foreground">{t("أضف زملاء لمراجعة البروفات معك.", "הוסיפו עמיתים לבדיקת ההגהות יחד.")}</p>
                    <div>
                        <Button variant=Variant::Outline on:click=move |_| feedback.set(t("تمت معاينة الدعوة.", "ההזמנה הוצגה בתצוגה מקדימה."))>
                            <Icon d=USERS />{t("دعوة أعضاء", "הזמנת חברים")}
                        </Button>
                    </div>
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("مراسلات الاستوديو", "הודעות הסטודיו")}</h3>
                    <form class="grid gap-3" on:submit=send_message>
                        <Field>
                            <FieldLabel html_for="rtl-message">{t("رسالة إلى الفريق", "הודעה לצוות")}</FieldLabel>
                            <InputGroup>
                                <InputGroupInput attr:id="rtl-message" attr:required=true attr:dir="auto"
                                    prop:value=move || message.get() on:input=move |event| message.set(event_target_value(&event)) />
                                <InputGroupAddon align=AddonAlign::InlineEnd>
                                    <Button attr:r#type="submit" size=Size::IconSm variant=Variant::Ghost
                                        attr:aria-label=t("معاينة الإرسال", "תצוגת שליחה מקדימה")><Icon d=SEND /></Button>
                                </InputGroupAddon>
                            </InputGroup>
                        </Field>
                        <div>
                            <ButtonGroup attr:aria-label=t("خيارات الرسالة", "אפשרויות הודעה")>
                                <Popover>
                                    <PopoverTrigger size=Size::Sm>{t("أضف سياقاً", "הוספת הקשר")}</PopoverTrigger>
                                    <PopoverContent align=Align::Start>
                                        <p class="mb-2 text-sm text-muted-foreground">{t("اختر ملفاً من المشروع.", "בחרו קובץ מהפרויקט.")}</p>
                                        <Button size=Size::Sm variant=Variant::Outline on:click=move |_| message.update(|draft| {
                                            draft.push_str(t(" دليل الطباعة", " מדריך הדפסה"));
                                        })><Icon d=FOLDER />{t("دليل الطباعة", "מדריך הדפסה")}</Button>
                                    </PopoverContent>
                                </Popover>
                                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| message.set(String::new())>
                                    {t("مسح الرسالة", "ניקוי ההודעה")}
                                </Button>
                            </ButtonGroup>
                        </div>
                    </form>
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("ميزانية الطباعة", "תקציב הדפסה")}</h3>
                    <Slider title=t("نطاق الميزانية", "טווח תקציב") label=t("نطاق الميزانية", "טווח תקציב")
                        min=100.0 max=1000.0 step=50.0 default_value=vec![250.0, 750.0] />
                    <Progress value=52.0 aria_label=t("الميزانية المستخدمة", "תקציב שנוצל") />
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("بحث في الملفات", "חיפוש בקבצים")}</h3>
                    <InputGroup>
                        <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
                        <InputGroupInput attr:aria-label=t("بحث", "חיפוש") attr:r#type="search" on:input=move |event| needle.set(event_target_value(&event)) />
                    </InputGroup>
                    {move || {
                        let query = needle.get();
                        let matching = samples.into_iter().filter(|file| file.contains(query.trim())).collect::<Vec<_>>();
                        if matching.is_empty() {
                            view! { <p class="text-sm text-muted-foreground">{t("لا توجد نتائج", "אין תוצאות")}</p> }.into_any()
                        } else {
                            view! { <ul class="grid gap-1 text-sm">{matching.into_iter().map(|file| view! { <li>{file}</li> }).collect_view()}</ul> }.into_any()
                        }
                    }}
                </section>
            </div>

            <div class="grid content-start gap-4 @3xl:col-span-2 @3xl:grid-cols-2 @6xl:col-span-1 @6xl:grid-cols-1">
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("إعدادات المشروع", "הגדרות הפרויקט")}</h3>
                    <Tabs default_value="appearance">
                        <TabsList attr:aria-label=t("أقسام الإعدادات", "חלקי הגדרות")>
                            <TabsTrigger value="appearance">{t("المظهر", "מראה")}</TabsTrigger>
                            <TabsTrigger value="security">{t("الأمان", "אבטחה")}</TabsTrigger>
                        </TabsList>
                        <TabsContent value="appearance" class="grid gap-3 pt-2">
                            <RadioGroup label=t("لوحة الألوان", "ערכת צבעים") value=theme on_value_change=move |value| theme.set(value)>
                                <label class="flex items-center gap-2"><RadioGroupItem value="paper" />{t("ورق", "נייר")}</label>
                                <label class="flex items-center gap-2"><RadioGroupItem value="ink" />{t("حبر", "דיו")}</label>
                            </RadioGroup>
                            <label class="flex items-center gap-2"><Switch />{t("تمييز الملفات الجديدة", "הדגשת קבצים חדשים")}</label>
                        </TabsContent>
                        <TabsContent value="security" class="grid gap-3 pt-2">
                            <p class="text-sm text-muted-foreground">{t("معاينة التحقق بخطوتين.", "הדגמה של אימות דו-שלבי.")}</p>
                            <Button variant=Variant::Outline attr:aria-pressed=move || verified.get().to_string()
                                on:click=move |_| verified.update(|on| *on = !*on)>
                                <Icon d=CIRCLE_CHECK />{move || if verified.get() { t("تم التفعيل", "הופעל") } else { t("تفعيل", "הפעלה") }}
                            </Button>
                        </TabsContent>
                    </Tabs>
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("أدوات النشر", "כלי פרסום")}</h3>
                    <InputGroup>
                        <InputGroupAddon><bdi dir="ltr">"https://"</bdi></InputGroupAddon>
                        <InputGroupInput attr:aria-label=t("موقع المشروع", "אתר הפרויקט") attr:dir="ltr" attr:placeholder="studio.example" />
                        <InputGroupAddon align=AddonAlign::InlineEnd>
                            <InputGroupButton on:click=move |_| feedback.set(t("تمت معاينة الموقع.", "האתר הוצג בתצוגה מקדימה."))>{t("تحقق", "בדיקה")}</InputGroupButton>
                        </InputGroupAddon>
                    </InputGroup>
                    <div class="flex flex-wrap gap-2">
                        <ButtonGroup attr:aria-label=t("إجراءات الملفات", "פעולות קבצים")>
                            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| feedback.set(t("تمت أرشفة الملف في المعاينة.", "הקובץ הועבר לארכיון בתצוגה המקדימה."))><Icon d=ARCHIVE />{t("أرشفة", "העברה לארכיון")}</Button>
                            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| feedback.set(t("تم تأجيل المراجعة.", "הבדיקה נדחתה."))>{t("تأجيل", "דחייה")}</Button>
                        </ButtonGroup>
                        <ButtonGroup attr:aria-label=t("صفحات الملفات", "דפי קבצים")>
                            <Button variant=Variant::Outline size=Size::IconSm disabled=Signal::derive(move || page.get() == 1)
                                attr:aria-label=t("الصفحة السابقة", "הדף הקודם") on:click=move |_| page.update(|page| *page -= 1)>
                                <Icon d=ARROW_LEFT attr:class="rotate-180" />
                            </Button>
                            <ButtonGroupText><bdi>{page}</bdi></ButtonGroupText>
                            <Button variant=Variant::Outline size=Size::IconSm disabled=Signal::derive(move || page.get() == 3)
                                attr:aria-label=t("الصفحة التالية", "הדף הבא") on:click=move |_| page.update(|page| *page += 1)>
                                <Icon d=ARROW_LEFT />
                            </Button>
                        </ButtonGroup>
                    </div>
                    <label class="flex items-center gap-2 text-sm"><Checkbox />{t("أرسل تحديثات المشروع", "שלחו עדכונים על הפרויקט")}</label>
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("كيف عرفت عنا؟", "איך שמעתם עלינו?")}</h3>
                    <RadioGroup label=t("طريقة التعرف", "מקור ההיכרות") value=discovery on_value_change=move |value| discovery.set(value)>
                        {[
                            ("search", t("البحث", "חיפוש")),
                            ("friend", t("توصية", "המלצה")),
                            ("other", t("أخرى", "אחר")),
                        ].map(|(key, label)| view! {
                            <label class="flex items-center gap-2 text-sm"><RadioGroupItem value=key />{label}</label>
                        }).collect_view()}
                    </RadioGroup>
                </section>
                <section class=RTL_CARD>
                    <h3 class=RTL_TITLE>{t("مزامنة الملفات", "סנכרון קבצים")}</h3>
                    <div class="flex flex-wrap items-center gap-2">
                        <Button variant=Variant::Outline on:click=move |_| {
                            running.update(|running| *running = !*running);
                            feedback.set(if running.get_untracked() { t("بدأت المزامنة التجريبية.", "סנכרון ההדגמה התחיל.") } else { t("تم إيقاف المزامنة.", "הסנכרון הופסק.") });
                        }>{move || if running.get() { t("إلغاء", "ביטול") } else { t("بدء المزامنة", "התחלת סנכרון") }}</Button>
                        <Show when=move || running.get()>
                            <Badge variant=BadgeVariant::Secondary><Spinner decorative=true />{t("جارٍ المزامنة", "מתבצע סנכרון")}</Badge>
                        </Show>
                    </div>
                </section>
            </div>
        </div>
        <p role="status" class="min-h-6 text-sm text-muted-foreground">{feedback}</p>
    }
}
// </rtl>
