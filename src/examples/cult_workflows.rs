//! Cult UI workflow examples, composed with Kiln's Rust controls.

use crate::icons::{Icon, ELLIPSIS, FOLDER, LAYOUT_GRID, LIST, MESSAGE_SQUARE, MONITOR, MOUSE_POINTER_2, PENCIL, PHONE, UPLOAD};
use crate::site::Gallery;
use crate::ui::ai_elements::{PromptInput, PromptSubmission};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::carousel::{Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious};
use crate::ui::clipboard::use_clipboard;
use crate::ui::cult_workflows::{intro_dismissal, set_intro_dismissal, AgentSuggestion, AgentSuggestionStack, AiInstructions, BallotOption, ChoicePoll, CollabAvatar, CollabToolbar, Collaborator, GuideStep, GuidedFlow, Instruction, IntroDisclosure, PollWidget, PresenceSize, PresenceTone, PromptLibrary, PromptTemplate, SortableChecklist, SuggestionStatus, VoteRequest, VoteTally, WidgetPlacement};
use crate::ui::file_upload::FileUpload;
use crate::ui::input::Input;
use crate::ui::list::ListEntry;
use crate::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::ui::select::Select;
use leptos::prelude::*;
use std::collections::BTreeSet;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-workflows",
    title: "Cult UI Workflows",
    summary: "Vote on requests, build reusable prompts, review agent suggestions, and guide people through setup.",
    examples: &[
        ("cult-choice-poll-submit", "Single-choice ballot", "Voting", "Submit one integration request before seeing totals."),
        ("cult-choice-poll-multiple", "Three-choice ballot", "Voting", "Choose up to three collaboration tools for a roadmap ballot."),
        ("cult-feature-poll-basic", "Feature poll without totals", "Voting", "Choose a roadmap priority in a single-choice ballot."),
        ("cult-feature-poll-results", "Feature poll with results", "Voting", "Unlock percentages after submitting a roadmap priority."),
        ("cult-vote-tally-standard", "Standard vote tally", "Voting", "Upvote requests with full-size controls and reversible local voting."),
        ("cult-prompt-library-copy", "Copy a prompt template", "AI", "Find a reusable prompt and copy it to the clipboard."),
        ("cult-collab-avatar-sizes", "Collaboration avatar sizes", "Collaboration", "Compare 24-, 40-, and 56-pixel presence avatars."),
        ("cult-collab-toolbar-groups", "Divided workspace toolbar", "Collaboration", "Use display and chat controls, a roster, and a separate group for files and actions."),
        ("cult-sortable-list-workflow", "Sortable workflow editor", "Collaboration", "Add, reorder, and remove workflow tasks, then configure the prompt and generation settings."),
        ("cult-intro-disclosure-storage", "Saved intro preferences", "Onboarding", "Inspect and reset independent desktop and mobile dismissal preferences."),
        ("cult-onboarding-personalization", "Role-based onboarding", "Onboarding", "Pick a role and a goal in a modal walkthrough with personalized tips."),
        ("cult-toolbar-expandable-deployment", "Deployment toolbar", "Onboarding", "Walk through project, configuration, appearance, assets, and release options."),
        ("cult-toolbar-expandable-download", "Download options toolbar", "Onboarding", "Select an export format and inclusions, then download a preferences file."),
        ("cult-wizard-expandable-validation", "Validated account wizard", "Onboarding", "Validate five steps and review the account details before finishing."),
        ("cult-choice-poll", "Choice Poll", "Voting", "Choose a workshop time and see the results, or use a compact ballot without totals."),
        ("cult-feature-poll", "Feature Poll", "Voting", "Choose multiple improvements with independently checked options."),
        ("cult-feature-voting", "Feature Voting", "Voting", "Upvote feature requests, then rank by popularity."),
        ("cult-vote-tally", "Vote Tally", "Voting", "Record preferences and observe the caller-owned selections."),
        ("cult-poll-widget", "Poll Widget", "Voting", "Submit the same feedback question inline, in a popover, or in a dialog."),
        ("cult-prompt-library", "Prompt Library", "AI", "Search, save, and insert templates directly into a prompt composer."),
        ("cult-ai-instructions", "AI Instructions", "AI", "Search, enable, and create reusable guidance."),
        ("cult-agent-suggest-card-stack", "Agent Suggest Card Stack", "AI", "Inspect suggestions as they move through progress, ready, and applied states."),
        ("cult-collab-avatar", "Collab Avatar", "Collaboration", "Use a color-tinted initial and an accessible presence label."),
        ("cult-collab-toolbar", "Collab Toolbar", "Collaboration", "Switch editing tools beside an accessible roster."),
        ("cult-sortable-list", "Sortable List", "Collaboration", "Check, remove, and reorder a small list with mouse, touch, or keyboard."),
        ("cult-intro-disclosure", "Intro Disclosure", "Onboarding", "Open a desktop dialog or a mobile drawer, with an optional saved dismissal."),
        ("cult-onboarding", "Onboarding", "Onboarding", "Browse studio features, select a layout, and finish an inline walkthrough."),
        ("cult-toolbar-expandable", "Toolbar Expandable", "Onboarding", "Open a compact toolbar and advance the project tour."),
        ("cult-wizard-expandable", "Wizard Expandable", "Onboarding", "Name a project before advancing through the setup wizard."),
    ],
    source: include_str!("cult_workflows.rs"),
    render,
};

pub fn render(slug: &str) -> AnyView {
    match slug {
        "cult-choice-poll-submit" => choice_poll_submit().into_any(),
        "cult-choice-poll-multiple" => choice_poll_multiple().into_any(),
        "cult-feature-poll-basic" => feature_poll_basic().into_any(),
        "cult-feature-poll-results" => feature_poll_results().into_any(),
        "cult-vote-tally-standard" => vote_tally_standard().into_any(),
        "cult-prompt-library-copy" => prompt_library_copy().into_any(),
        "cult-collab-avatar-sizes" => collab_avatar_sizes().into_any(),
        "cult-collab-toolbar-groups" => collab_toolbar_groups().into_any(),
        "cult-sortable-list-workflow" => sortable_list_workflow().into_any(),
        "cult-intro-disclosure-storage" => intro_disclosure_storage().into_any(),
        "cult-onboarding-personalization" => onboarding_personalization().into_any(),
        "cult-toolbar-expandable-deployment" => toolbar_deployment().into_any(),
        "cult-toolbar-expandable-download" => toolbar_download().into_any(),
        "cult-wizard-expandable-validation" => wizard_validation().into_any(),
        "cult-choice-poll" => choice_poll().into_any(),
        "cult-feature-poll" => feature_poll().into_any(),
        "cult-feature-voting" => feature_voting().into_any(),
        "cult-vote-tally" => vote_tally().into_any(),
        "cult-poll-widget" => poll_widget().into_any(),
        "cult-prompt-library" => prompt_library().into_any(),
        "cult-ai-instructions" => ai_instructions().into_any(),
        "cult-agent-suggest-card-stack" => agent_suggest_card_stack().into_any(),
        "cult-collab-avatar" => collab_avatar().into_any(),
        "cult-collab-toolbar" => collab_toolbar().into_any(),
        "cult-sortable-list" => sortable_list().into_any(),
        "cult-intro-disclosure" => intro_disclosure().into_any(),
        "cult-onboarding" => onboarding().into_any(),
        "cult-toolbar-expandable" => toolbar_expandable().into_any(),
        "cult-wizard-expandable" => wizard_expandable().into_any(),
        _ => ().into_any(),
    }
}

// <cult-choice-poll>
fn choice_poll() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    let compact_selected = RwSignal::new(BTreeSet::new());
    const OPTIONS: &[BallotOption] = &[
        BallotOption { id: "thu", label: "Thursday", detail: "After the studio session", votes: 9 },
        BallotOption { id: "fri", label: "Friday", detail: "Before the weekend", votes: 12 },
        BallotOption { id: "sat", label: "Saturday", detail: "Open workshop", votes: 7 },
    ];
    const MATERIALS: &[BallotOption] = &[
        BallotOption { id: "paper", label: "Paper", detail: "", votes: 0 },
        BallotOption { id: "fabric", label: "Fabric", detail: "", votes: 0 },
    ];
    view! {
        <div class="grid w-full max-w-sm gap-5">
            <ChoicePoll title="When should we run the print workshop?" options=OPTIONS selected=selected show_results=true />
            <ChoicePoll title="What shall we print on?" options=MATERIALS selected=compact_selected compact=true />
        </div>
    }
}
// </cult-choice-poll>

// <cult-feature-poll>
fn feature_poll() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    const OPTIONS: &[BallotOption] = &[
        BallotOption { id: "offline", label: "Offline editing", detail: "Write and collect notes without a connection", votes: 14 },
        BallotOption { id: "history", label: "Document history", detail: "Review changes and restore an earlier version", votes: 11 },
        BallotOption { id: "sharing", label: "Review links", detail: "Share a read-only draft with guests", votes: 16 },
    ];
    view! {
        <div class="w-full max-w-sm">
            <ChoicePoll title="Pick the next studio tools" options=OPTIONS selected=selected multiple=true max_choices=2 show_results=true />
        </div>
    }
}
// </cult-feature-poll>

// <cult-requests>
const REQUESTS: &[VoteRequest] = &[
    VoteRequest { id: "research", title: "Research folders", detail: "Organize clips and notes by subject.", votes: 8 },
    VoteRequest { id: "print", title: "Printer-ready export", detail: "Create a review PDF in one step.", votes: 24 },
    VoteRequest { id: "comments", title: "Comment mentions", detail: "Call in a collaborator for a second look.", votes: 15 },
];
// </cult-requests>

// <cult-feature-voting>
// Include demo: cult-requests
fn feature_voting() -> impl IntoView {
    let ranked = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-3">
            <label class="flex w-fit items-center gap-2 text-sm">
                <input type="checkbox" class="size-4 accent-primary" on:change=move |event| {
                    ranked.set(event_target::<web_sys::HtmlInputElement>(&event).checked());
                }/>
                "Sort by votes"
            </label>
            <VoteTally requests=REQUESTS sort_by_votes=ranked />
        </div>
    }
}
// </cult-feature-voting>

// <cult-vote-tally>
// Include demo: cult-requests
fn vote_tally() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    view! {
        <div class="grid w-full max-w-md gap-3">
            <VoteTally requests=REQUESTS selected=selected compact=true />
            <p role="status" class="text-xs text-muted-foreground">{move || format!("Your votes: {}", selected.with(BTreeSet::len))}</p>
            <Button variant=Variant::Outline class="w-fit" on:click=move |_| selected.update(BTreeSet::clear)>"Clear my votes"</Button>
        </div>
    }
}
// </cult-vote-tally>

// <cult-poll-widget>
fn poll_widget() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    let submitted = RwSignal::new(false);
    const OPTIONS: &[BallotOption] = &[
        BallotOption { id: "contrast", label: "Improve contrast", detail: "", votes: 2 },
        BallotOption { id: "labels", label: "Clarify field labels", detail: "", votes: 4 },
    ];
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <PollWidget label="Design review">
                <ChoicePoll title="What would help most?" options=OPTIONS selected=selected submitted=submitted />
            </PollWidget>
            <div class="flex flex-wrap gap-2">
                <PollWidget placement=WidgetPlacement::Popover label="Poll in a popover">
                    <ChoicePoll title="What would help most?" options=OPTIONS selected=selected submitted=submitted />
                </PollWidget>
                <PollWidget placement=WidgetPlacement::Dialog label="Poll in a dialog">
                    <ChoicePoll title="What would help most?" options=OPTIONS selected=selected submitted=submitted />
                </PollWidget>
            </div>
        </div>
    }
}
// </cult-poll-widget>

// <cult-prompt-library>
fn prompt_library() -> impl IntoView {
    let draft = RwSignal::new(String::new());
    let sent = RwSignal::new(String::new());
    let templates = RwSignal::new(vec![
        PromptTemplate::new("Writing", "Draft a museum label", "Write a short gallery label for this print. Mention the technique and one detail visitors can look for."),
        PromptTemplate::new("Planning", "Schedule a review", "Propose a 30-minute agenda to review the next studio exhibition."),
        PromptTemplate::new("Writing", "Rewrite for clarity", "Use plain language and explain unfamiliar studio terms."),
    ]);
    view! {
        <div class="grid w-full max-w-md gap-3">
            <PromptLibrary templates=templates on_insert=move |value| draft.set(value) />
            <PromptInput label="Studio prompt" text=draft on_send=move |message: PromptSubmission| sent.set(message.text) />
            <Show when=move || !sent.with(String::is_empty)>
                <p role="status" class="rounded-lg border bg-muted p-2 text-sm">{move || format!("Previewed: {}", sent.get())}</p>
            </Show>
        </div>
    }
}
// </cult-prompt-library>

// <cult-ai-instructions>
fn ai_instructions() -> impl IntoView {
    let rules = RwSignal::new(vec![
        Instruction::new("Use plain language.", true),
        Instruction::new("Keep captions under 80 words.", false),
        Instruction::new("Use metric units.", false),
    ]);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <AiInstructions instructions=rules />
            <section class="rounded-xl border bg-card p-3">
                <h3 class="text-sm font-semibold">"Active guidance"</h3>
                <ul class="mt-2 grid gap-1 text-sm text-muted-foreground">
                    {move || rules.with(|items| items.iter().filter(|item| item.enabled).map(|item| {
                        let text = item.text.clone();
                        view! { <li>{text}</li> }
                    }).collect_view())}
                </ul>
            </section>
        </div>
    }
}
// </cult-ai-instructions>

// <cult-agent-suggest-card-stack>
fn agent_suggest_card_stack() -> impl IntoView {
    let suggestions = RwSignal::new(vec![
        AgentSuggestion { id: "credits", title: "Add photo credits", detail: "Four gallery photographs have a known author.", status: SuggestionStatus::Ready },
        AgentSuggestion { id: "alt", title: "Review image descriptions", detail: "Check the captions and text alternatives.", status: SuggestionStatus::Mixed { progress: 65, passed: 2, failed: 1 } },
        AgentSuggestion { id: "link", title: "Check staging links", detail: "The preview site could not be reached.", status: SuggestionStatus::Failed },
        AgentSuggestion { id: "index", title: "Index the proof notes", detail: "Collecting notes from the latest draft.", status: SuggestionStatus::Working(42) },
    ]);
    let apply = move |id| suggestions.update(|items| {
        if let Some(item) = items.iter_mut().find(|item| item.id == id) {
            item.status = SuggestionStatus::Applied;
        }
    });
    view! {
        <div class="grid w-full max-w-md gap-3">
            <AgentSuggestionStack suggestions=suggestions on_apply=apply />
            <Button variant=Variant::Outline class="w-fit" on:click=move |_| suggestions.update(|items| {
                if let Some(item) = items.iter_mut().find(|item| item.id == "alt") {
                    if matches!(item.status, SuggestionStatus::Mixed { .. }) {
                        item.status = SuggestionStatus::Ready;
                    }
                }
            })>"Complete review"</Button>
        </div>
    }
}
// </cult-agent-suggest-card-stack>

// <cult-collaborators>
const PEOPLE: &[Collaborator] = &[
    Collaborator { name: "Naomi Fern", initials: "NF", online: true, tone: PresenceTone::Sky },
    Collaborator { name: "Inez Sol", initials: "IS", online: true, tone: PresenceTone::Moss },
    Collaborator { name: "Elio Wren", initials: "EW", online: false, tone: PresenceTone::Plum },
];
// </cult-collaborators>

// <cult-collab-avatar>
// Include demo: cult-collaborators
fn collab_avatar() -> impl IntoView {
    view! {
        <ul aria-label="Project collaborators" class="grid gap-2">
            {PEOPLE.iter().copied().map(|person| view! {
                <li class="flex items-center gap-2 text-sm"><CollabAvatar person=person /><span>{person.name}</span></li>
            }).collect_view()}
        </ul>
    }
}
// </cult-collab-avatar>

// <cult-collab-toolbar>
// Include demo: cult-collaborators
fn collab_toolbar() -> impl IntoView {
    let tool = RwSignal::new("Select");
    view! {
        <div class="grid w-full max-w-md justify-items-start gap-3">
            <CollabToolbar people=PEOPLE>
                {[
                    ("Select", MOUSE_POINTER_2),
                    ("Annotate", PENCIL),
                    ("Comment", MESSAGE_SQUARE),
                ].map(|(name, path)| view! {
                    <Button size=Size::IconLg variant=Variant::Ghost
                        class="aria-pressed:bg-primary/10 aria-pressed:text-primary"
                        attr:title=name attr:aria-label=name attr:aria-pressed=move || (tool.get() == name).to_string()
                        on:click=move |_| tool.set(name)>
                        <Icon d=path/>
                    </Button>
                }).collect_view()}
            </CollabToolbar>
            <p role="status" class="text-sm text-muted-foreground">{move || format!("Active tool: {}", tool.get())}</p>
        </div>
    }
}
// </cult-collab-toolbar>

// <cult-sortable-list>
fn sortable_list() -> impl IntoView {
    let entries = RwSignal::new(vec![
        ListEntry::new("paper", "Choose paper weight", "checklist"),
        ListEntry::new("proof", "Check the print proof", "checklist"),
        ListEntry::new("venue", "Send the venue directions", "checklist"),
    ]);
    let checked = RwSignal::new(BTreeSet::new());
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <SortableChecklist title="Exhibition checklist" entries=entries checked=checked />
            <p role="status" class="text-xs text-muted-foreground">{move || format!("{} of {} complete", checked.with(BTreeSet::len), entries.with(Vec::len))}</p>
        </div>
    }
}
// </cult-sortable-list>

// <cult-guide-stages>
const STAGES: &[GuideStep] = &[
    GuideStep { title: "Make a studio space", description: "Keep proofs, notes, and reviews together in one project." },
    GuideStep { title: "Arrange the workspace", description: "Choose how you want to see your work." },
    GuideStep { title: "Invite a reviewer", description: "Give a collaborator a place to leave notes before the first print run." },
];
// </cult-guide-stages>

// <cult-intro-disclosure>
// Include demo: cult-guide-stages
fn intro_disclosure() -> impl IntoView {
    let open = RwSignal::new(false);
    let stage = RwSignal::new(0);
    let finished = RwSignal::new(false);
    let finish = move |_| {
        finished.set(true);
        open.set(false);
        stage.set(0);
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <IntroDisclosure title="Start studio tour" open=open dismissal_key="kiln:studio-tour">
                <GuidedFlow steps=STAGES current=stage on_finish=finish />
            </IntroDisclosure>
            <Show when=move || finished.get()><p role="status" class="text-xs text-muted-foreground">"Studio tour completed."</p></Show>
        </div>
    }
}
// </cult-intro-disclosure>

// <cult-onboarding>
// Include demo: cult-guide-stages
fn onboarding() -> impl IntoView {
    let current = RwSignal::new(0);
    let complete = RwSignal::new(false);
    let layout = RwSignal::new("Grid");
    let render = move |index| match index {
        0 => view! {
            <Carousel label="Studio features" class="w-full min-w-0">
                <CarouselContent>
                    {[(FOLDER, "Projects", "Keep briefs and proofs in one place."),
                      (MESSAGE_SQUARE, "Reviews", "Gather feedback on a draft.")].map(|(icon, title, detail)| view! {
                        <CarouselItem>
                            <div class="grid min-h-24 content-center justify-items-center gap-1 rounded-lg border bg-muted/50 px-12 py-3 text-center">
                                <Icon d=icon/>
                                <span class="text-sm font-semibold">{title}</span>
                                <span class="text-xs text-muted-foreground">{detail}</span>
                            </div>
                        </CarouselItem>
                    }).collect_view()}
                </CarouselContent>
                <CarouselPrevious overlay=true/>
                <CarouselNext overlay=true/>
            </Carousel>
        }.into_any(),
        1 => view! {
            <div class="flex flex-wrap gap-2" role="group" aria-label="Workspace layout">
                { [("Grid", LAYOUT_GRID), ("List", LIST)].map(|(label, path)| view! {
                    <Button variant=Variant::Outline attr:aria-pressed=move || (layout.get() == label).to_string()
                        class="aria-pressed:border-primary"
                        on:click=move |_| layout.set(label)><Icon d=path/>{label}</Button>
                }).collect_view() }
            </div>
        }.into_any(),
        _ => view! {
            <ul class="list-inside list-disc text-sm text-muted-foreground">
                <li>"Give guests a review link."</li><li>"Use mentions to request a second opinion."</li>
            </ul>
        }.into_any(),
    };
    view! {
        <div class="grid w-full max-w-md gap-3 rounded-xl border bg-card p-4">
            <Show when=move || !complete.get() fallback=move || view! {
                <div class="grid gap-3">
                    <p role="status">{move || format!("Workspace ready in {} view.", layout.get().to_lowercase())}</p>
                    <Button variant=Variant::Outline class="w-fit" on:click=move |_| {
                        current.set(0);
                        complete.set(false);
                    }>"Restart tour"</Button>
                </div>
            }>
                <GuidedFlow steps=STAGES current=current on_finish=move |_| complete.set(true) content=render />
            </Show>
        </div>
    }
}
// </cult-onboarding>

// <cult-toolbar-expandable>
// Include demo: cult-guide-stages
fn toolbar_expandable() -> impl IntoView {
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    view! {
        <div class="flex w-fit items-center gap-2 rounded-lg border bg-card p-1.5">
            <Popover open=open>
                <PopoverTrigger size=Size::Sm>"Project tour"</PopoverTrigger>
                <PopoverContent class="max-h-[min(24rem,75dvh)] w-80 max-w-[calc(100vw-2rem)] overflow-y-auto">
                    <PopoverTitle>"Project tour"</PopoverTitle>
                    <GuidedFlow steps=STAGES current=current on_finish=move |_| {
                        current.set(0);
                        open.set(false);
                    } />
                </PopoverContent>
            </Popover>
            <span class="pe-2 font-mono text-xs tabular-nums text-muted-foreground">{move || format!("{}/{}", current.get() + 1, STAGES.len())}</span>
        </div>
    }
}
// </cult-toolbar-expandable>

// <cult-wizard-expandable>
// Include demo: cult-guide-stages
fn wizard_expandable() -> impl IntoView {
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let project_name = RwSignal::new(String::new());
    let created = RwSignal::new(String::new());
    let valid = Signal::derive(move || current.get() > 0 || !project_name.with(|name| name.trim().is_empty()));
    let fields = move |stage| if stage == 0 {
        view! {
            <label class="grid gap-1 text-sm font-medium">"Project name"
                <Input attr:placeholder="New exhibition" prop:value=move || project_name.get()
                    on:input=move |event| project_name.set(event_target_value(&event)) />
            </label>
        }.into_any()
    } else if stage == STAGES.len() - 1 {
        view! { <p class="text-sm">{move || format!("Ready to create “{}”.", project_name.get().trim())}</p> }.into_any()
    } else {
        ().into_any()
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <IntroDisclosure title="Create a project" open=open>
                <GuidedFlow steps=STAGES current=current can_advance=valid content=fields on_finish=move |_| {
                    created.set(project_name.with_untracked(|name| name.trim().to_owned()));
                    project_name.set(String::new());
                    current.set(0);
                    open.set(false);
                }/>
            </IntroDisclosure>
            <Show when=move || !created.with(String::is_empty)>
                <p role="status" class="text-sm text-muted-foreground">{move || format!("Created “{}”.", created.get())}</p>
            </Show>
        </div>
    }
}
// </cult-wizard-expandable>

// <cult-roadmap-options>
const ROADMAP: &[BallotOption] = &[
    BallotOption { id: "shared", label: "Shared proofs", detail: "Send a proof for review", votes: 12 },
    BallotOption { id: "alerts", label: "Release alerts", detail: "Follow print status changes", votes: 8 },
    BallotOption { id: "comments", label: "Comment mentions", detail: "Bring a reviewer into a thread", votes: 7 },
    BallotOption { id: "notes", label: "Offline notes", detail: "Write when away from the studio", votes: 5 },
];
// </cult-roadmap-options>

// <cult-choice-poll-submit>
// Include demo: cult-roadmap-options
fn choice_poll_submit() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm rounded-xl border bg-card p-4">
            <ChoicePoll title="Choose the next integration" options=ROADMAP selected=RwSignal::new(BTreeSet::new())
                submitted=RwSignal::new(false) />
        </div>
    }
}
// </cult-choice-poll-submit>

// <cult-choice-poll-multiple>
// Include demo: cult-roadmap-options
fn choice_poll_multiple() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    view! {
        <div class="w-full max-w-sm rounded-xl border bg-card p-4">
            <ChoicePoll title="Choose your top integrations" options=ROADMAP selected=selected multiple=true max_choices=3 />
            <p class="text-sm text-muted-foreground" role="status">{move || format!("{} of 3 selected", selected.with(BTreeSet::len))}</p>
        </div>
    }
}
// </cult-choice-poll-multiple>

// <cult-feature-poll-basic>
// Include demo: cult-roadmap-options
fn feature_poll_basic() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <ChoicePoll title="Which feature matters most?" options=ROADMAP selected=RwSignal::new(BTreeSet::new()) />
        </div>
    }
}
// </cult-feature-poll-basic>

// <cult-feature-poll-results>
// Include demo: cult-roadmap-options
fn feature_poll_results() -> impl IntoView {
    let selected = RwSignal::new(BTreeSet::new());
    let submitted = RwSignal::new(false);
    view! {
        <div class="w-full max-w-sm rounded-xl border bg-card p-4">
            <p class="mb-3 text-sm text-muted-foreground">"Results appear after your vote."</p>
            <ChoicePoll title="Set the next release focus" options=ROADMAP selected=selected submitted=submitted />
            <Show when=move || submitted.get()>
                <Button variant=Variant::Outline size=Size::Sm class="mt-2" on:click=move |_| {
                    selected.update(BTreeSet::clear);
                    submitted.set(false);
                }>"Reset ballot"</Button>
            </Show>
        </div>
    }
}
// </cult-feature-poll-results>

// <cult-vote-tally-standard>
// Include demo: cult-requests
fn vote_tally_standard() -> impl IntoView {
    view! { <div class="w-full max-w-sm"><VoteTally requests=REQUESTS /></div> }
}
// </cult-vote-tally-standard>

// <cult-prompt-library-copy>
fn prompt_library_copy() -> impl IntoView {
    let pending = RwSignal::new(String::new());
    let last_copied = RwSignal::new(String::new());
    let (_, copy) = use_clipboard(pending.into(), 3_000, Some(Callback::new(move |_| {
        if let Some(prompt) = pending.try_get_untracked() { let _ = last_copied.try_set(prompt); }
    })));
    let templates = RwSignal::new(vec![
        PromptTemplate::new("Review", "Check a proof", "Flag wording, alignment, or color issues in this proof."),
        PromptTemplate::new("Writing", "Describe an illustration", "Write concise alternative text for a printmaking illustration."),
        PromptTemplate::new("Planning", "Prepare a production checklist", "List the checks needed before sending the issue to the press."),
    ]);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <PromptLibrary templates=templates on_insert=move |prompt| {
                pending.set(prompt);
                copy();
            } />
            <output class="rounded-lg border bg-card p-3 text-sm text-muted-foreground" aria-live="polite">
                {move || last_copied.with(|text| if text.is_empty() {
                    "Choose a prompt to copy it.".to_owned()
                } else { format!("Last copied: {text}") })}
            </output>
        </div>
    }
}
// </cult-prompt-library-copy>

// <cult-collab-avatar-sizes>
// Include demo: cult-collaborators
fn collab_avatar_sizes() -> impl IntoView {
    view! {
        <ul class="flex max-w-full flex-wrap items-end justify-center gap-4" aria-label="Avatar sizes">
            {[(PresenceSize::Small, "Small"), (PresenceSize::Medium, "Medium"), (PresenceSize::Large, "Large")]
                .into_iter().enumerate().map(|(index, (size, name))| view! {
                    <li class="grid justify-items-center gap-2 text-xs text-muted-foreground">
                        <CollabAvatar person=PEOPLE[index] size=size />
                        <span>{name}</span>
                    </li>
                }).collect_view()}
        </ul>
    }
}
// </cult-collab-avatar-sizes>

// <cult-collab-toolbar-groups>
// Include demo: cult-collaborators
fn collab_toolbar_groups() -> impl IntoView {
    let active = RwSignal::new("Desktop");
    let action = RwSignal::new("");
    let trailing = move || view! {
        <label class="relative">
            <span class="sr-only">"Attach a file"</span>
            <input type="file" class="peer sr-only"
                on:change=move |event| {
                    let files = event_target::<web_sys::HtmlInputElement>(&event).files();
                    if files.is_some_and(|files| files.length() > 0) {
                        action.set("File attached to the draft.");
                    }
                } />
            <span class="grid size-9 cursor-pointer place-items-center rounded-md hover:bg-muted peer-focus-visible:ring-2 peer-focus-visible:ring-ring">
                <Icon d=UPLOAD attr:class="size-4" />
            </span>
        </label>
        <Popover>
            <PopoverTrigger size=Size::IconSm attr:aria-label="Workspace options"><Icon d=ELLIPSIS /></PopoverTrigger>
            <PopoverContent>
                <PopoverTitle>"Workspace options"</PopoverTitle>
                <Button variant=Variant::Outline class="mt-2" on:click=move |_| action.set("View preferences saved.")>"Save view"</Button>
            </PopoverContent>
        </Popover>
    };
    view! {
        <div class="grid w-full max-w-md gap-2">
            <CollabToolbar people=PEOPLE trailing=trailing>
                {[(PHONE, "Phone"), (MONITOR, "Desktop"), (MESSAGE_SQUARE, "Chat")].map(|(icon, name)| view! {
                    <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label=name
                        attr:aria-pressed=move || (active.get() == name).to_string()
                        class="aria-pressed:bg-muted" on:click=move |_| active.set(name)>
                        <Icon d=icon />
                    </Button>
                }).collect_view()}
            </CollabToolbar>
            <p role="status" class="text-sm text-muted-foreground">{move || format!("{} view. {}", active.get(), action.get())}</p>
        </div>
    }
}
// </cult-collab-toolbar-groups>

// <cult-sortable-list-workflow>
fn sortable_list_workflow() -> impl IntoView {
    let entries = RwSignal::new(vec![
        ListEntry::new("gather", "Gather proof notes", "checklist"),
        ListEntry::new("revise", "Revise the draft", "checklist"),
    ]);
    let checked = RwSignal::new(BTreeSet::new());
    let serial = RwSignal::new(0u32);
    let draft = RwSignal::new(String::new());
    let prompt = RwSignal::new(String::new());
    let temperature = RwSignal::new(String::from("0.5"));
    let saved = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-3">
            <form class="flex gap-2" on:submit=move |event| {
                event.prevent_default();
                let title = draft.with_untracked(|text| text.trim().to_owned());
                if !title.is_empty() {
                    serial.update(|serial| *serial += 1);
                    entries.update(|items| items.push(ListEntry::new(format!("custom-{}", serial.get_untracked()), title, "checklist")));
                    draft.set(String::new());
                }
            }>
                <Input attr:aria-label="Task title" attr:placeholder="Add a task" prop:value=move || draft.get()
                    on:input=move |event| draft.set(event_target_value(&event)) />
                <Button attr:r#type="submit">"Add task"</Button>
            </form>
            <SortableChecklist title="Review workflow" entries=entries checked=checked />
            <details class="rounded-xl border bg-card p-3">
                <summary class="cursor-pointer font-medium">"Prompt and generation settings"</summary>
                <label class="mt-3 grid gap-1 text-sm">"Task prompt"
                    <textarea rows="3" class="rounded-control border bg-background p-2"
                        prop:value=move || prompt.get() on:input=move |event| { prompt.set(event_target_value(&event)); saved.set(false); }></textarea>
                </label>
                <label class="mt-2 grid gap-1 text-sm">"Temperature"
                    <input type="range" min="0" max="1" step="0.1"
                        prop:value=move || temperature.get() on:input=move |event| { temperature.set(event_target_value(&event)); saved.set(false); } />
                </label>
                <Button variant=Variant::Outline size=Size::Sm class="mt-2" on:click=move |_| saved.set(true)>"Apply changes"</Button>
                <Show when=move || saved.get()><p class="mt-2 text-sm" role="status">{move || format!("Settings saved at temperature {}.", temperature.get())}</p></Show>
            </details>
        </div>
    }
}
// </cult-sortable-list-workflow>

// <cult-intro-disclosure-storage>
fn intro_disclosure_storage() -> impl IntoView {
    const KEY: &str = "kiln:studio-onboarding-preview";
    let desktop = RwSignal::new(false);
    let mobile = RwSignal::new(false);
    let revision = RwSignal::new(0u32);
    let refresh = move |_| revision.update(|revision| *revision = revision.wrapping_add(1));
    view! {
        <div class="grid w-full max-w-md gap-3">
            <div class="flex flex-wrap gap-2">
                <IntroDisclosure title="Start desktop preview" open=desktop dismissal_key=KEY mobile_preview=false
                    dismissal_revision=revision on_dismissal_change=refresh>
                    <p class="text-sm text-muted-foreground">"This desktop dialog remembers its own preference."</p>
                </IntroDisclosure>
                <IntroDisclosure title="Start mobile preview" open=mobile dismissal_key=KEY mobile_preview=true
                    dismissal_revision=revision on_dismissal_change=refresh>
                    <p class="text-sm text-muted-foreground">"This drawer remembers its own preference."</p>
                </IntroDisclosure>
            </div>
            <details class="rounded-xl border bg-card p-3">
                <summary class="cursor-pointer text-sm font-medium">"Saved preferences"</summary>
                <p class="my-2 text-sm" role="status">{move || {
                    revision.track();
                    let text = |narrow| if intro_dismissal(KEY, narrow) { "dismissed" } else { "shows on launch" };
                    format!("Desktop: {} · Mobile: {}", text(false), text(true))
                }}</p>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| {
                    set_intro_dismissal(KEY, false, false);
                    set_intro_dismissal(KEY, true, false);
                    refresh(());
                }>"Reset saved preferences"</Button>
            </details>
        </div>
    }
}
// </cult-intro-disclosure-storage>

// <cult-personalization-fields>
fn choose_value(id: &'static str, label: &'static str, options: &'static [&'static str], selected: RwSignal<String>) -> impl IntoView {
    view! {
        <div class="grid gap-1 text-sm font-medium">
            <label for=id>{label}</label>
            <Select id=id label=label required=true class="w-full bg-background" value=selected
                on_change=move |value: String| selected.set(value)>
                <option value="">"Choose an option"</option>
                {options.iter().copied().map(|name| view! {
                    <option value=name>{name}</option>
                }).collect_view()}
            </Select>
        </div>
    }
}
// </cult-personalization-fields>

// <cult-onboarding-personalization>
// Include demo: cult-personalization-fields
fn onboarding_personalization() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Welcome to the studio", description: "Keep projects, proofs, and responses together." },
        GuideStep { title: "What best describes you?", description: "Your role changes the finishing tips." },
        GuideStep { title: "What would you like to create?", description: "Choose a goal for your first session." },
        GuideStep { title: "You're ready to start", description: "A few things to try on your first project." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let role = RwSignal::new(String::new());
    let goal = RwSignal::new(String::new());
    let done = RwSignal::new(false);
    let fields = move |step| match step {
        1 => choose_value("personalization-role", "Select your role", &["Designer", "Editor", "Reviewer"], role).into_any(),
        2 => choose_value("personalization-goal", "Select your goal", &["Draft a feature", "Review a proof", "Prepare a release"], goal).into_any(),
        3 => view! {
            <ul class="grid gap-2 text-sm text-muted-foreground">
                <li>{move || format!("Start with “{}”.", goal.get())}</li>
                <li>{move || if role.with(|role| role == "Reviewer") { "Open a proof and leave a note beside any proposed change." } else { "Share a review link when the first draft is ready." }}</li>
            </ul>
        }.into_any(),
        _ => view! { <p class="rounded-lg border bg-muted p-3 text-sm">"Projects collect your drafts and shareable proofs in one place."</p> }.into_any(),
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <IntroDisclosure title="Personalize your studio" open=open>
                <GuidedFlow steps=STEPS current=current
                    can_advance=Signal::derive(move || match current.get() {
                        1 => !role.with(String::is_empty),
                        2 => !goal.with(String::is_empty),
                        _ => true,
                    })
                    content=fields on_finish=move |_| { done.set(true); current.set(0); open.set(false); } />
            </IntroDisclosure>
            <Show when=move || done.get()>
                <p role="status" class="text-sm text-muted-foreground">{move || format!("Studio ready for {}.", role.get().to_lowercase())}</p>
            </Show>
        </div>
    }
}
// </cult-onboarding-personalization>

// <cult-toolbar-expandable-deployment>
// Include demo: cult-personalization-fields
fn toolbar_deployment() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Project setup", description: "Label the release and choose a target." },
        GuideStep { title: "Configuration", description: "Choose where to preview this release." },
        GuideStep { title: "Appearance", description: "Set the starting color theme." },
        GuideStep { title: "Assets", description: "Attach reference files to this local preview." },
        GuideStep { title: "Release review", description: "Confirm the prepared settings." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let project = RwSignal::new(String::new());
    let target = RwSignal::new(String::from("Static site"));
    let environment = RwSignal::new(String::from("Preview"));
    let theme = RwSignal::new(String::from("System"));
    let files = RwSignal::new(Vec::<String>::new());
    let ready = RwSignal::new(false);
    let fields = move |step| match step {
        0 => view! {
            <div class="grid gap-2">
                <label class="grid gap-1 text-sm font-medium">"Project name"
                    <Input prop:value=move || project.get() on:input=move |e| project.set(event_target_value(&e)) />
                </label>
                {choose_value("deployment-target", "Target", &["Static site", "Document bundle"], target)}
            </div>
        }.into_any(),
        1 => choose_value("deployment-environment", "Environment", &["Preview", "Staging", "Release"], environment).into_any(),
        2 => choose_value("deployment-theme", "Theme", &["System", "Light", "Dark"], theme).into_any(),
        3 => view! {
            <div class="grid gap-2">
                <FileUpload title="Reference assets" button="Choose files" max_files=3 accept="image/*,.pdf"
                    on_change={move |picked: Vec<web_sys::File>| files.set(picked.iter().map(web_sys::File::name).collect())} />
                <p class="text-xs text-muted-foreground">{move || format!("{} assets selected", files.with(Vec::len))}</p>
            </div>
        }.into_any(),
        _ => view! {
            <p class="text-sm">{move || format!("{} · {} · {} · {} theme · {} assets", project.get(), target.get(), environment.get(), theme.get(), files.with(Vec::len))}</p>
        }.into_any(),
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <Popover open=open>
                <PopoverTrigger>"Prepare a release"</PopoverTrigger>
                <PopoverContent class="w-88 max-w-[calc(100vw-2rem)] max-h-[80dvh] overflow-y-auto">
                    <PopoverTitle>"Deployment options"</PopoverTitle>
                    <GuidedFlow steps=STEPS current=current content=fields
                        can_advance=Signal::derive(move || match current.get() {
                            0 => !project.with(|value| value.trim().is_empty()) && !target.with(String::is_empty),
                            1 => !environment.with(String::is_empty),
                            2 => !theme.with(String::is_empty),
                            _ => true,
                        })
                        on_finish=move |_| { ready.set(true); current.set(0); open.set(false); } />
                </PopoverContent>
            </Popover>
            <Show when=move || ready.get()>
                <p role="status" class="text-sm text-muted-foreground">"Release settings prepared in this preview."</p>
            </Show>
        </div>
    }
}
// </cult-toolbar-expandable-deployment>

// <cult-toolbar-expandable-download>
// Include demo: cult-personalization-fields
fn toolbar_download() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Choose format", description: "Select a package format." },
        GuideStep { title: "Configure options", description: "Choose which files to include." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let format = RwSignal::new(String::from("ZIP archive"));
    let docs = RwSignal::new(true);
    let samples = RwSignal::new(false);
    let export = RwSignal::new(String::new());
    let fields = move |step| if step == 0 {
        choose_value("download-format", "Format", &["ZIP archive", "Git repository"], format).into_any()
    } else {
        view! {
            <fieldset class="grid gap-2">
                <legend class="mb-2 text-sm font-medium">"Files to include"</legend>
                {[(docs, "Documentation"), (samples, "Example files")].map(|(checked, label)| view! {
                    <label class="flex items-center gap-2 text-sm">
                        <input type="checkbox" prop:checked=move || checked.get()
                            on:change=move |event| checked.set(event_target_checked(&event)) />
                        {label}
                    </label>
                }).collect_view()}
            </fieldset>
        }.into_any()
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <Popover open=open>
                <PopoverTrigger>"Configure download"</PopoverTrigger>
                <PopoverContent class="w-80 max-w-[calc(100vw-2rem)]">
                    <PopoverTitle>"Download configuration"</PopoverTitle>
                    <GuidedFlow steps=STEPS current=current content=fields
                        can_advance=Signal::derive(move || !format.with(String::is_empty))
                        on_finish=move |_| {
                            let settings = format!("Format: {}\nDocumentation: {}\nExamples: {}\n", format.get_untracked(), docs.get_untracked(), samples.get_untracked());
                            export.set(format!("data:text/plain;charset=utf-8,{}", web_sys::js_sys::encode_uri_component(&settings)));
                            current.set(0);
                            open.set(false);
                        } />
                </PopoverContent>
            </Popover>
            <Show when=move || !export.with(String::is_empty)>
                <a href=move || export.get() download="print-export-preferences.txt" class="rounded-md border bg-card px-3 py-2 text-sm underline underline-offset-4">
                    "Download preferences"
                </a>
            </Show>
        </div>
    }
}
// </cult-toolbar-expandable-download>

// <cult-wizard-expandable-validation>
// Include demo: cult-personalization-fields
fn wizard_validation() -> impl IntoView {
    const STEPS: &[GuideStep] = &[
        GuideStep { title: "Account", description: "Enter a name and email address." },
        GuideStep { title: "Profile", description: "Describe the work you do." },
        GuideStep { title: "Organization", description: "Name the organization or team." },
        GuideStep { title: "Plan", description: "Select a plan for the workspace." },
        GuideStep { title: "Review", description: "Review the information before finishing." },
    ];
    let open = RwSignal::new(false);
    let current = RwSignal::new(0);
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let headline = RwSignal::new(String::new());
    let organization = RwSignal::new(String::new());
    let plan = RwSignal::new(String::new());
    let complete = RwSignal::new(false);
    let nonempty = |field: RwSignal<String>| field.with(|value| !value.trim().is_empty());
    let email_valid = move || email.with(|email| {
        let email = email.trim();
        !email.chars().any(char::is_whitespace) &&
            email.split_once('@').is_some_and(|(local, host)| !local.is_empty() &&
                !host.contains('@') && host.split_once('.').is_some_and(|(first, last)| !first.is_empty() && !last.is_empty()))
    });
    let fields = move |step| match step {
        0..=2 => {
            let controls: &[(&str, &str, RwSignal<String>)] = match step {
                0 => &[("Full name", "text", name), ("Email", "email", email)],
                1 => &[("Headline", "text", headline)],
                _ => &[("Team name", "text", organization)],
            };
            view! {
                <div class="grid gap-2">
                    {controls.iter().copied().map(|(label, kind, value)| view! {
                        <label class="grid gap-1 text-sm font-medium">
                            {label}
                            <Input attr:r#type=kind attr:required=true prop:value=move || value.get()
                                on:input=move |event| value.set(event_target_value(&event)) />
                        </label>
                    }).collect_view()}
                    {(step == 0).then(|| view! { <p class="text-xs text-muted-foreground">"Use an address such as editor@example.com."</p> })}
                </div>
            }.into_any()
        }
        3 => choose_value("validation-product-tier", "Product tier", &["Starter", "Studio", "Business"], plan).into_any(),
        _ => view! {
            <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 rounded-lg border bg-muted/30 p-3 text-sm wrap-anywhere">
                <dt>"Name"</dt><dd>{name}</dd>
                <dt>"Email"</dt><dd>{email}</dd>
                <dt>"Headline"</dt><dd>{headline}</dd>
                <dt>"Organization"</dt><dd>{organization}</dd>
                <dt>"Plan"</dt><dd>{plan}</dd>
            </dl>
        }.into_any(),
    };
    view! {
        <div class="grid justify-items-start gap-2">
            <IntroDisclosure title="Start account wizard" open=open>
                <GuidedFlow steps=STEPS current=current content=fields
                    can_advance=Signal::derive(move || match current.get() {
                        0 => nonempty(name) && email_valid(),
                        1 => nonempty(headline),
                        2 => nonempty(organization),
                        3 => nonempty(plan),
                        _ => true,
                    })
                    on_finish=move |_| { complete.set(true); open.set(false); current.set(0); } />
            </IntroDisclosure>
            <Show when=move || complete.get()>
                <div class="flex flex-wrap items-center gap-2">
                    <p role="status" class="text-sm">{move || format!("{} plan selected for {}.", plan.get(), organization.get())}</p>
                    <Button variant=Variant::Ghost size=Size::Sm on:click=move |_| {
                        for field in [name, email, headline, organization, plan] { field.set(String::new()); }
                        complete.set(false);
                    }>"Reset wizard"</Button>
                </div>
            </Show>
        </div>
    }
}
// </cult-wizard-expandable-validation>
