//! Composable conversation controls and work summaries.
//! Applications supply conversation data, approval decisions and tool output.

use super::attachment::{Attachment, AttachmentGroup, AttachmentSize};
use super::badge::{Badge, BadgeVariant};
use super::bubble::{Bubble, BubbleVariant};
use super::button::{Button, Size, Variant};
use super::clipboard::CopyButton;
use super::code_block::{CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockLine, CodeBlockSize, CodeBlockTitle, highlight, strip_ansi};
use super::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuGroupLabel, DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuTrigger};
use super::hover_card::{HoverCard, HoverCardContent, HoverCardTrigger};
use super::item::{Item, ItemActions, ItemContent, ItemDescription, ItemTitle, ItemVariant};
use super::marker::{Marker, MarkerVariant};
use super::message::{Message, MessageAlign, MessageContent, MessageFooter};
use super::message_scroller::{MessageScrollController, MessageScrollStart, MessageScroller};
use super::progress::Progress;
use super::sheet::{Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger};
use super::trace::{Trace, TraceLine, TraceStatus, TraceStep};
use super::tree_view::{TreeNode, TreeView, TreeViewBranch, TreeViewBranchContent, TreeViewBranchItem, TreeViewContent, TreeViewItem, TreeViewLabel, TreeViewNode, TreeViewTree};
use leptos::children::ViewFn;
use leptos::html::{Form, Input};
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_PROMPT: AtomicUsize = AtomicUsize::new(0);

/// The caller owns the chronological transcript and can anchor individual turns
/// with MessageScrollItem. Scrolling updates never move keyboard focus.
#[component]
pub fn AiChat(
    #[prop(optional)] controller: Option<MessageScrollController>,
    #[prop(default = Signal::stored(String::new()), into)] conversation: Signal<String>,
    #[prop(optional)] start_at: MessageScrollStart,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <MessageScroller controller=controller.unwrap_or_default() conversation=conversation
            start_at=start_at label="Chat conversation" class=class>{children()}</MessageScroller>
    }
}

/// Read or update a saved point using caller-owned conversation state.
#[component]
pub fn Checkpoint(
    #[prop(into)] label: String,
    #[prop(into)] on_restore: Callback<()>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
) -> impl IntoView {
    view! {
        <Marker variant=MarkerVariant::Separator>
            <span class="inline-flex flex-wrap items-center justify-center gap-2">
                {label}
                <Button size=Size::Xs variant=Variant::Outline disabled=Signal::derive(move || disabled.get().unwrap_or(false))
                    on:click=move |_| on_restore.run(())>"Restore"</Button>
            </span>
        </Marker>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Approval {
    #[default]
    Pending,
    Approved,
    Denied,
}

/// An approval request is an explicit decision. The caller owns execution and
/// supplies the current state for this request.
#[component]
pub fn Confirmation(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] state: Signal<Approval>,
    #[prop(into)] on_decision: Callback<Approval>,
) -> impl IntoView {
    let choose = move |decision| {
        if state.get_untracked() == Approval::Pending {
            on_decision.run(decision);
        }
    };
    view! {
        <Item variant=ItemVariant::Outline class="w-full flex-wrap">
            <ItemContent class="min-w-0 basis-40">
                <ItemTitle class="w-full whitespace-normal">{title}</ItemTitle>
                <ItemDescription>{description}</ItemDescription>
                <p role="status" class="empty:hidden text-xs text-muted-foreground">
                    {move || match state.get() {
                        Approval::Pending => "",
                        Approval::Approved => "Approved",
                        Approval::Denied => "Denied",
                    }}
                </p>
            </ItemContent>
            <Show when=move || state.get() == Approval::Pending>
                <ItemActions>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| choose(Approval::Denied)>"Deny"</Button>
                    <Button size=Size::Sm on:click=move |_| choose(Approval::Approved)>"Approve"</Button>
                </ItemActions>
            </Show>
        </Item>
    }
}

/// Context accounting uses disjoint token counts supplied by the caller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextTokens {
    pub input: u64,
    pub output: u64,
    pub cached: u64,
    pub capacity: u64,
}

impl ContextTokens {
    fn used(self) -> u64 {
        self.input.saturating_add(self.output).saturating_add(self.cached)
    }

    fn percent(self) -> Option<f64> {
        (self.capacity != 0).then(|| (self.used() as f64 / self.capacity as f64 * 100.0).round())
    }
}

#[component]
pub fn ContextUsage(#[prop(into)] tokens: Signal<ContextTokens>) -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <HoverCard open=open>
            <HoverCardTrigger variant=Variant::Outline delay=80 class="h-8" on:click=move |_| open.set(true)>
                {move || tokens.get().percent().map_or_else(|| "Context usage".into(), |percent| format!("{percent:.0}% context"))}
            </HoverCardTrigger>
            <HoverCardContent class="grid w-60 gap-2">
                <p class="text-sm font-medium">"Context usage"</p>
                <p class="text-xs text-muted-foreground">
                    {move || {
                        let tokens = tokens.get();
                        if tokens.capacity == 0 { format!("{} tokens used", tokens.used()) }
                        else { format!("{} of {} tokens", tokens.used(), tokens.capacity) }
                    }}
                </p>
                <Show when=move || tokens.get().capacity != 0>
                    <meter class="h-2 w-full" min="0" max="100" value=move || tokens.get().percent().unwrap_or_default().min(100.0)
                        aria-label="Context window used"></meter>
                </Show>
                <dl class="grid grid-cols-[1fr_auto] gap-x-3 gap-y-1 text-xs tabular-nums">
                    <dt>"Input"</dt><dd>{move || tokens.get().input}</dd>
                    <dt>"Output"</dt><dd>{move || tokens.get().output}</dd>
                    <dt>"Cached"</dt><dd>{move || tokens.get().cached}</dd>
                </dl>
            </HoverCardContent>
        </HoverCard>
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub title: String,
    pub publisher: String,
    pub description: String,
    pub href: String,
}

impl Source {
    pub fn new(title: &str, publisher: &str, description: &str, href: &str) -> Self {
        Self { title: title.into(), publisher: publisher.into(), description: description.into(), href: href.into() }
    }

    fn link(&self) -> Option<String> {
        if self.href.starts_with('/') && !self.href.starts_with("//") && !self.href.contains('\\')
            && !self.href.chars().any(char::is_control)
        {
            return Some(self.href.clone());
        }
        let url = web_sys::Url::new(&self.href).ok()?;
        matches!(url.protocol().as_str(), "https:" | "http:").then(|| url.href())
    }
}

/// A citation opens on hover or focus. Its anchor also works by tap and keyboard.
#[component]
pub fn InlineCitation(source: Source) -> impl IntoView {
    let href = source.link();
    match href {
        Some(href) => view! {
            <HoverCard>
                <HoverCardTrigger href=href delay=80 class="inline-flex items-center rounded-md border bg-muted px-1.5 py-0.5 text-xs font-medium underline-offset-4 hover:underline">
                    {source.publisher}
                </HoverCardTrigger>
                <HoverCardContent class="grid w-64 gap-1.5">
                    <p class="text-sm font-medium">{source.title}</p>
                    <p class="text-xs text-muted-foreground">{source.description}</p>
                </HoverCardContent>
            </HoverCard>
        }.into_any(),
        None => view! { <Badge variant=BadgeVariant::Secondary>{source.publisher}</Badge> }.into_any(),
    }
}

#[component]
pub fn Sources(#[prop(into)] sources: Signal<Vec<Source>>, #[prop(optional)] default_open: bool) -> impl IntoView {
    let title = Signal::derive(move || sources.with(|sources| {
        let noun = if sources.len() == 1 { "source" } else { "sources" };
        format!("{} {noun}", sources.len())
    }));
    view! {
        <Trace label="Sources">
            <TraceStep title=title default_open=default_open>
                <Show when=move || !sources.with(Vec::is_empty) fallback=|| view! {
                    <p class="text-sm text-muted-foreground">"No sources attached."</p>
                }>
                    <ul class="grid gap-2">
                        {move || sources.get().into_iter().map(|source| {
                            let href = source.link();
                            view! {
                                <li class="rounded-md border p-2">
                                    {match href {
                                        Some(href) => view! { <a href=href class="font-medium underline underline-offset-4">{source.title}</a> }.into_any(),
                                        None => source.title.into_any(),
                                    }}
                                    <p class="text-xs text-muted-foreground">{source.publisher}" · "{source.description}</p>
                                </li>
                            }
                        }).collect_view()}
                    </ul>
                </Show>
            </TraceStep>
        </Trace>
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageFeedback {
    Helpful,
    Unhelpful,
}

/// Render an individual message. Custom content can contain prose, code or
/// activity summaries while the caller supplies the plain-text copy value.
#[component]
pub fn AiMessage(
    #[prop(into)] text: Signal<String>,
    #[prop(optional)] outgoing: bool,
    #[prop(optional, into)] on_feedback: Option<Callback<Option<MessageFeedback>>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let feedback = RwSignal::new(None::<MessageFeedback>);
    let vote = move |choice| {
        let next = (feedback.get_untracked() != Some(choice)).then_some(choice);
        feedback.set(next);
        if let Some(on_feedback) = on_feedback {
            on_feedback.run(next);
        }
    };
    view! {
        <Message align=if outgoing { MessageAlign::End } else { MessageAlign::Start }
            label=if outgoing { "Your message" } else { "Assistant message" }>
            <MessageContent>
                {match children {
                    Some(content) => content(),
                    None => view! { <Bubble variant=if outgoing { BubbleVariant::Outgoing } else { BubbleVariant::Incoming }
                        class="whitespace-pre-wrap">{text}</Bubble> }.into_any(),
                }}
                <MessageFooter>
                    <CopyButton value=text variant=Variant::Ghost size=Size::IconSm />
                    {(!outgoing).then(|| view! {
                        <Button variant=Variant::Ghost size=Size::Sm
                            attr:aria-pressed=move || (feedback.get() == Some(MessageFeedback::Helpful)).to_string()
                            on:click=move |_| vote(MessageFeedback::Helpful)>"Helpful"</Button>
                        <Button variant=Variant::Ghost size=Size::Sm
                            attr:aria-pressed=move || (feedback.get() == Some(MessageFeedback::Unhelpful)).to_string()
                            on:click=move |_| vote(MessageFeedback::Unhelpful)>"Unhelpful"</Button>
                    })}
                </MessageFooter>
            </MessageContent>
        </Message>
    }
}

/// Model and effort choices are independent signals owned by the caller.
#[component]
pub fn ModelSelector(
    model: RwSignal<String>,
    effort: RwSignal<String>,
    models: &'static [&'static str],
    efforts: &'static [&'static str],
) -> impl IntoView {
    view! {
        <div data-slot="model-selector" role="group" aria-label="Model and effort" class="flex flex-wrap gap-1.5">
            <DropdownMenu>
                <DropdownMenuTrigger variant=Variant::Ghost size=Size::Sm>
                    <span class="text-muted-foreground">"Model"</span>{model}
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroupLabel>"Model"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=model>
                        {models.iter().map(|&name| view! { <DropdownMenuRadioItem value=name>{name}</DropdownMenuRadioItem> }).collect_view()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
            <DropdownMenu>
                <DropdownMenuTrigger variant=Variant::Ghost size=Size::Sm>
                    <span class="text-muted-foreground">"Effort"</span>{effort}
                </DropdownMenuTrigger>
                <DropdownMenuContent>
                    <DropdownMenuGroupLabel>"Effort"</DropdownMenuGroupLabel>
                    <DropdownMenuRadioGroup value=effort>
                        {efforts.iter().map(|&name| view! { <DropdownMenuRadioItem value=name>{name}</DropdownMenuRadioItem> }).collect_view()}
                    </DropdownMenuRadioGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </div>
    }
}

/// Browser File handles stay on the client. The consumer decides whether to
/// upload them and where to send the message.
pub struct PromptSubmission {
    pub text: String,
    pub files: Vec<web_sys::File>,
}

#[component]
pub fn PromptInput(
    text: RwSignal<String>,
    #[prop(into)] on_send: Callback<PromptSubmission>,
    #[prop(default = "Message".to_string(), into)] label: String,
    #[prop(default = 5)] max_files: usize,
    #[prop(optional, into)] accept: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] tools: Option<ViewFn>,
) -> impl IntoView {
    let files = RwSignal::new_local(Vec::<(usize, web_sys::File)>::new());
    let next_file = StoredValue::new(0usize);
    let announcement = RwSignal::new(String::new());
    let picker = NodeRef::<Input>::new();
    let form = NodeRef::<Form>::new();
    let id = format!("ai-prompt-{}", NEXT_PROMPT.fetch_add(1, Ordering::Relaxed));
    let placeholder = label.clone();
    let unavailable = move || disabled.get().unwrap_or(false);
    let empty = move || text.with(|value| value.trim().is_empty()) && files.with(Vec::is_empty);
    let ready = Signal::derive(move || !unavailable() && !empty());
    let multiple = max_files > 1;
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        if !ready.get_untracked() { return; }
        let attachments = files.try_update(std::mem::take).unwrap_or_default().into_iter().map(|(_, file)| file).collect();
        let message = text.try_update(std::mem::take).unwrap_or_default();
        announcement.set(String::new());
        on_send.run(PromptSubmission { text: message.trim().into(), files: attachments });
    };
    let key = move |event: leptos::ev::KeyboardEvent| {
        if event.key() != "Enter" || event.shift_key() { return; }
        if event.is_composing() || event.key_code() == 229 { return; }
        event.prevent_default();
        if let Some(form) = form.get_untracked() {
            let _ = form.request_submit();
        }
    };
    let select_files = move |event: leptos::ev::Event| {
        let input = event_target::<web_sys::HtmlInputElement>(&event);
        let Some(selected) = input.files() else { return };
        let selected_count = selected.length();
        let room = max_files.saturating_sub(files.with_untracked(Vec::len));
        let mut added = 0;
        files.update(|files| {
            for file in (0..selected_count).filter_map(|i| selected.get(i)) {
                if added == room { break; }
                let id = next_file.get_value();
                next_file.set_value(id.wrapping_add(1));
                files.push((id, file));
                added += 1;
            }
        });
        input.set_value("");
        announcement.set(if (added as u32) < selected_count {
            format!("Only {max_files} attachments fit per message.")
        } else {
            format!("{added} added to the message.")
        });
    };
    view! {
        <form node_ref=form data-slot="prompt-input" class="grid w-full min-w-0 gap-2 rounded-lg border bg-card p-2" on:submit=submit>
            <Show when=move || !files.with(Vec::is_empty)>
                <AttachmentGroup label="Prompt attachments">
                    <For each=move || files.with(Clone::clone) key=|(id, _)| *id
                        children=move |(id, file): (usize, web_sys::File)| {
                            let name = file.name();
                            let remove = format!("Remove {name}");
                            view! {
                                <Attachment size=AttachmentSize::ExtraSmall name=name
                                    description=format!("{} bytes", file.size()) actions=move || {
                                        let remove = remove.clone();
                                        view! {
                                            <Button size=Size::Xs variant=Variant::Ghost attr:aria-label=remove
                                                disabled=Signal::derive(unavailable)
                                                on:click=move |_| files.update(|files| files.retain(|(key, _)| *key != id))>
                                                "Remove"
                                            </Button>
                                        }
                                    } />
                            }
                        } />
                </AttachmentGroup>
            </Show>
            <label class="sr-only" for=id.clone()>{label}</label>
            <textarea id=id placeholder=placeholder prop:value=move || text.get() disabled=unavailable
                class="field-sizing-content min-h-14 max-h-44 w-full resize-y rounded-md bg-background p-2 text-sm placeholder:text-muted-foreground focus-visible:outline-2 focus-visible:outline-ring"
                on:input=move |event| text.set(event_target_value(&event)) on:keydown=key></textarea>
            <div class="flex flex-wrap items-center gap-2">
                {(max_files > 0).then(|| view! {
                    <input type="file" hidden=true node_ref=picker multiple=multiple
                        aria-label="Choose attachments" accept=accept on:change=select_files />
                    <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(unavailable)
                        on:click=move |_| { if let Some(input) = picker.get_untracked() { input.click(); } }>"Attach files"</Button>
                })}
                {tools.map(|tools| view! { <div class="ms-auto">{tools.run()}</div> })}
                <Button size=Size::Sm class="ms-auto" attr:r#type="submit"
                    disabled=Signal::derive(move || !ready.get())>"Send"</Button>
            </div>
            <p role="status" class="empty:hidden text-xs text-muted-foreground">{announcement}</p>
        </form>
    }
}

#[component]
pub fn Suggestions(
    prompts: &'static [&'static str],
    #[prop(into)] on_pick: Callback<String>,
) -> impl IntoView {
    view! {
        <div data-slot="suggestions" role="group" aria-label="Suggested prompts"
            class="scroll-fade-x flex w-full min-w-0 gap-2 overflow-x-auto overscroll-x-contain p-1">
            {prompts.iter().map(|&prompt| view! {
                <Button variant=Variant::Outline size=Size::Sm class="shrink-0"
                    on:click=move |_| on_pick.run(prompt.into())>{prompt}</Button>
            }).collect_view()}
        </div>
    }
}

/// A file browser for changed files, with keyboard navigation from TreeView.
#[component]
pub fn FileTree(
    collection: RwSignal<Vec<TreeNode>>,
    selected: RwSignal<Vec<String>>,
    #[prop(optional)] expanded: Option<RwSignal<Vec<String>>>,
) -> impl IntoView {
    fn row(node: TreeNode, path: Vec<usize>) -> AnyView {
        let title = node.name.clone();
        if let Some(descendants) = node.children.clone() {
            view! {
                <TreeViewNode node=node path=path.clone()>
                    <TreeViewBranch>
                        <TreeViewBranchItem>{title}</TreeViewBranchItem>
                        <TreeViewBranchContent>
                            {descendants.into_iter().enumerate().map(|(index, child)| {
                                let mut path = path.clone();
                                path.push(index);
                                row(child, path)
                            }).collect_view()}
                        </TreeViewBranchContent>
                    </TreeViewBranch>
                </TreeViewNode>
            }.into_any()
        } else {
            view! {
                <TreeViewNode node=node path=path>
                    <TreeViewContent><TreeViewItem>{title}</TreeViewItem></TreeViewContent>
                </TreeViewNode>
            }.into_any()
        }
    }
    let expanded = expanded.unwrap_or_else(|| RwSignal::new(Vec::new()));
    view! {
        <TreeView collection=collection expanded=expanded selected=selected class="w-full rounded-lg border bg-card p-2">
            <TreeViewLabel>"Changed files"</TreeViewLabel>
            <TreeViewTree>
                {move || collection.get().into_iter().enumerate().map(|(index, node)| row(node, vec![index])).collect_view()}
            </TreeViewTree>
        </TreeView>
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkStep {
    pub title: String,
    pub detail: Option<String>,
    pub status: TraceStatus,
}

impl WorkStep {
    pub fn new(title: &str, status: TraceStatus) -> Self {
        Self { title: title.into(), detail: None, status }
    }

    pub fn described(mut self, detail: &str) -> Self {
        self.detail = Some(detail.into());
        self
    }
}

fn work_state(steps: &[WorkStep]) -> TraceStatus {
    if steps.iter().any(|step| step.status == TraceStatus::Failed) {
        TraceStatus::Failed
    } else if steps.is_empty() {
        TraceStatus::Neutral
    } else if steps.iter().all(|step| step.status == TraceStatus::Completed) {
        TraceStatus::Completed
    } else if steps.iter().any(|step| matches!(step.status, TraceStatus::Running | TraceStatus::Completed)) {
        TraceStatus::Running
    } else {
        TraceStatus::Pending
    }
}

fn work_rows(steps: Vec<WorkStep>) -> impl IntoView {
    steps.into_iter().map(|step| {
        if let Some(detail) = step.detail {
            view! {
                <TraceStep title=step.title status=step.status><p>{detail}</p></TraceStep>
            }.into_any()
        } else {
            view! { <TraceStep title=step.title status=step.status /> }.into_any()
        }
    }).collect_view()
}

/// A summary of actions already performed. Optionally show links from a search.
#[component]
pub fn ChainOfThought(
    #[prop(into)] summary: String,
    #[prop(into)] steps: Signal<Vec<WorkStep>>,
    #[prop(optional)] sources: Vec<Source>,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    view! {
        <Trace label="Activity summary">
            <TraceStep title=summary default_open=default_open
                status=Signal::derive(move || steps.with(|steps| work_state(steps)))>
                <Trace label="Work completed">
                    {move || work_rows(steps.get())}
                </Trace>
                {(!sources.is_empty()).then(|| view! {
                    <ul aria-label="Search results" class="mt-2 flex flex-wrap gap-2">
                        {sources.into_iter().filter_map(|source| source.link().map(|href| view! {
                            <li><a class="rounded-md border bg-muted px-2 py-1 text-xs underline underline-offset-4"
                                title=source.title href=href>{source.publisher}</a></li>
                        })).collect_view()}
                    </ul>
                })}
            </TraceStep>
        </Trace>
    }
}

/// A plan tracks intended work and counts its completed steps.
#[component]
pub fn Plan(
    #[prop(into)] title: String,
    #[prop(optional, into)] description: String,
    #[prop(into)] steps: Signal<Vec<WorkStep>>,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    let totals = Memo::new(move |_| steps.with(|steps| {
        (steps.iter().filter(|step| step.status == TraceStatus::Completed).count(), steps.len())
    }));
    let percent = Signal::derive(move || {
        let (done, total) = totals.get();
        if total == 0 { 0.0 } else { done as f64 * 100.0 / total as f64 }
    });
    view! {
        <Trace label="Plan">
            <TraceStep title=title default_open=default_open
                status=Signal::derive(move || steps.with(|steps| work_state(steps)))>
                <div class="grid gap-2">
                    {(!description.is_empty()).then(|| view! { <p class="text-sm text-muted-foreground">{description}</p> })}
                    <p class="text-xs text-muted-foreground">{move || {
                        let (done, total) = totals.get();
                        format!("{done} of {total} steps complete")
                    }}</p>
                    <Progress aria_label="Plan completion" value=percent />
                    <Trace label="Plan steps">{move || work_rows(steps.get())}</Trace>
                </div>
            </TraceStep>
        </Trace>
    }
}

/// A queue separates outstanding entries and completed work.
#[component]
pub fn Queue(#[prop(into)] steps: Signal<Vec<WorkStep>>) -> impl IntoView {
    let done = Memo::new(move |_| steps.with(|steps| steps.iter().filter(|step| step.status == TraceStatus::Completed).cloned().collect::<Vec<_>>()));
    let remaining = Memo::new(move |_| steps.with(|steps| steps.iter().filter(|step| step.status != TraceStatus::Completed).cloned().collect::<Vec<_>>()));
    view! {
        <Trace label="Queue">
            <TraceStep title="Work queue" default_open=true>
                <div class="grid gap-2">
                    <h4 class="text-xs font-medium">{move || format!("Remaining ({})", remaining.with(Vec::len))}</h4>
                    <Show when=move || !remaining.with(Vec::is_empty) fallback=|| view! {
                        <p class="text-xs text-muted-foreground">"No work remaining."</p>
                    }>
                        <Trace label="Remaining items">{move || work_rows(remaining.get())}</Trace>
                    </Show>
                    <h4 class="text-xs font-medium">{move || format!("Completed ({})", done.with(Vec::len))}</h4>
                    <Show when=move || !done.with(Vec::is_empty) fallback=|| view! {
                        <p class="text-xs text-muted-foreground">"No completed items."</p>
                    }>
                        <Trace label="Completed items">{move || work_rows(done.get())}</Trace>
                    </Show>
                </div>
            </TraceStep>
        </Trace>
    }
}

/// A task displays current activity and completed work using caller-supplied titles.
#[component]
pub fn Task(
    #[prop(into)] title: Signal<String>,
    #[prop(into)] steps: Signal<Vec<WorkStep>>,
    #[prop(default = true)] default_open: bool,
) -> impl IntoView {
    view! {
        <Trace label="Task activity">
            <TraceStep title=title default_open=default_open
                status=Signal::derive(move || steps.with(|steps| work_state(steps)))>
                <Trace label="Task steps">{move || work_rows(steps.get())}</Trace>
            </TraceStep>
        </Trace>
    }
}

/// User-visible summaries can grow while work is running. Duration is
/// measured by the application and expressed in seconds.
#[component]
pub fn Reasoning(
    #[prop(into)] summary: Signal<String>,
    #[prop(into)] running: Signal<bool>,
    #[prop(optional, into)] seconds: Option<f64>,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    let description = seconds.filter(|seconds| seconds.is_finite() && *seconds >= 0.0).map_or_else(
        String::new, |seconds| format!("{seconds:.1} seconds"));
    let title = Signal::derive(move || if running.get() { "Preparing a summary".to_owned() } else { "Review summary".to_owned() });
    view! {
        <Trace label="Reasoning summary">
            <TraceStep title=title description=description default_open=default_open
                status=Signal::derive(move || if running.get() { TraceStatus::Running } else { TraceStatus::Completed })>
                <p class="whitespace-pre-wrap break-words">{summary}</p>
            </TraceStep>
        </Trace>
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackFrame {
    pub location: String,
    pub href: Option<String>,
    pub dependency: bool,
}

#[component]
pub fn StackTrace(
    #[prop(into)] error: String,
    frames: Vec<StackFrame>,
    #[prop(default = true)] default_open: bool,
) -> impl IntoView {
    let (dependencies, application): (Vec<_>, Vec<_>) = frames.into_iter().partition(|frame| frame.dependency);
    let row = |frame: StackFrame| {
        let target = frame.href.and_then(|href| Source::new("", "", "", &href).link());
        if let Some(href) = target {
            view! { <TraceStep title=frame.location href=href /> }.into_any()
        } else {
            view! { <TraceStep title=frame.location /> }.into_any()
        }
    };
    view! {
        <Trace label="Stack trace">
            <TraceStep title=error status=TraceStatus::Failed default_open=default_open>
                <Trace label="Application frames" class="font-mono">
                    {application.into_iter().map(row).collect_view()}
                    {(!dependencies.is_empty()).then(|| view! {
                        <TraceStep title=format!("{} dependency frames", dependencies.len())>
                            <Trace label="Dependency frames">{dependencies.into_iter().map(row).collect_view()}</Trace>
                        </TraceStep>
                    })}
                </Trace>
            </TraceStep>
        </Trace>
    }
}

#[component]
pub fn Subagent(
    #[prop(into)] name: String,
    #[prop(into)] assignment: String,
    #[prop(into)] steps: Signal<Vec<WorkStep>>,
    #[prop(into)] status: Signal<TraceStatus>,
    #[prop(optional, into)] result: Signal<String>,
    #[prop(optional, into)] model: String,
    #[prop(optional)] tools: Vec<String>,
    #[prop(optional)] seconds: Option<f64>,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    let runtime = seconds.filter(|seconds| seconds.is_finite() && *seconds >= 0.0).map_or_else(
        String::new, |seconds| format!("{seconds:.1} seconds"));
    view! {
        <Trace label="Subagent">
            <TraceStep title=name description=runtime status=status default_open=default_open>
                <div class="grid gap-2">
                    <p>{assignment}</p>
                    {(!model.is_empty() || !tools.is_empty()).then(|| view! {
                        <div class="flex flex-wrap gap-1.5">
                            {(!model.is_empty()).then(|| view! { <Badge variant=BadgeVariant::Secondary>{model}</Badge> })}
                            {tools.into_iter().map(|tool| view! { <Badge variant=BadgeVariant::Outline>{tool}</Badge> }).collect_view()}
                        </div>
                    })}
                    <Trace label="Subagent steps">{move || work_rows(steps.get())}</Trace>
                    <p role="status" class="empty:hidden text-sm">{result}</p>
                </div>
            </TraceStep>
        </Trace>
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    #[default]
    Queued,
    ReadingInput,
    AwaitingApproval,
    Running,
    Succeeded,
    Failed,
    Denied,
}

impl ToolState {
    fn label(self) -> &'static str {
        match self {
            Self::Queued => "Queued",
            Self::ReadingInput => "Receiving input",
            Self::AwaitingApproval => "Awaiting approval",
            Self::Running => "Running",
            Self::Succeeded => "Output ready",
            Self::Failed => "Tool failed",
            Self::Denied => "Denied",
        }
    }

    fn trace_status(self) -> TraceStatus {
        match self {
            Self::Queued | Self::AwaitingApproval => TraceStatus::Pending,
            Self::Running | Self::ReadingInput => TraceStatus::Running,
            Self::Succeeded => TraceStatus::Completed,
            Self::Failed | Self::Denied => TraceStatus::Failed,
        }
    }
}

fn tool_details(input: Signal<String>, output: Signal<String>) -> impl IntoView {
    view! {
        <div class="grid gap-2">
            <Show when=move || !input.with(String::is_empty)>
                <CodeBlock size=CodeBlockSize::Sm>
                    <CodeBlockHeader><CodeBlockTitle>"Input"</CodeBlockTitle></CodeBlockHeader>
                    <CodeBlockContent code=input wrap=true class="max-h-40" />
                </CodeBlock>
            </Show>
            <Show when=move || !output.with(String::is_empty)>
                <CodeBlock size=CodeBlockSize::Sm>
                    <CodeBlockHeader>
                        <CodeBlockTitle>"Output"</CodeBlockTitle>
                        <CodeBlockActions><CodeBlockCopyButton value=output /></CodeBlockActions>
                    </CodeBlockHeader>
                    <CodeBlockContent code=output wrap=true class="max-h-64" />
                </CodeBlock>
            </Show>
        </div>
    }
}

/// Caller-provided descriptions of a tool call. This component never dispatches
/// or executes actions.
#[component]
pub fn Tool(
    #[prop(into)] title: String,
    #[prop(into)] state: Signal<ToolState>,
    #[prop(optional, into)] input: Signal<String>,
    #[prop(optional, into)] output: Signal<String>,
    #[prop(optional)] sheet: bool,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    let status = Signal::derive(move || state.get().trace_status());
    let description = Signal::derive(move || state.get().label().to_owned());
    let sheet_title = title.clone();
    view! {
        <Trace label="Tool activity">
            {if sheet {
                view! {
                    <li>
                        <Sheet>
                            <SheetTrigger variant=Variant::Ghost class="h-auto w-full justify-start px-3 py-2">
                                <TraceLine title=title status=status description=description />
                            </SheetTrigger>
                            <SheetContent>
                                <SheetHeader><SheetTitle>{sheet_title}</SheetTitle><SheetDescription>"Input and output for this tool call."</SheetDescription></SheetHeader>
                                <div class="p-4">{tool_details(input, output)}</div>
                            </SheetContent>
                        </Sheet>
                    </li>
                }.into_any()
            } else {
                view! {
                    <TraceStep title=title description=description status=status default_open=default_open>
                        {tool_details(input, output)}
                    </TraceStep>
                }.into_any()
            }}
        </Trace>
    }
}

/// Display a command's output without running the command. Opens with the
/// first output when requested, then preserves the reader's disclosure state.
#[component]
pub fn Terminal(
    #[prop(into)] command: String,
    #[prop(into)] output: Signal<String>,
    #[prop(into)] exit_code: Signal<Option<i32>>,
    #[prop(default = true)] open_on_output: bool,
    #[prop(optional)] default_open: bool,
) -> impl IntoView {
    let expanded = RwSignal::new(default_open);
    let started = StoredValue::new(false);
    if open_on_output {
        Effect::new(move |_| {
            if !output.with(String::is_empty) && !started.get_value() {
                started.set_value(true);
                expanded.set(true);
            }
        });
    }
    let status = Signal::derive(move || match exit_code.get() {
        Some(0) => TraceStatus::Completed,
        Some(_) => TraceStatus::Failed,
        None => TraceStatus::Running,
    });
    let label = Signal::derive(move || exit_code.get().map_or_else(|| "Command output".into(), |code| format!("Exit code {code}")));
    let copy = Signal::derive(move || output.with(|value| strip_ansi(value)));
    view! {
        <Trace label="Terminal">
            <TraceStep title=command description=label status=status open=expanded>
                <CodeBlock size=CodeBlockSize::Sm>
                    <CodeBlockHeader>
                        <CodeBlockTitle>"Output"</CodeBlockTitle>
                        <CodeBlockActions><CodeBlockCopyButton value=copy /></CodeBlockActions>
                    </CodeBlockHeader>
                    <CodeBlockContent wrap=true class="max-h-64">
                        {move || output.with(|value| highlight(value, "ansi").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view())}
                    </CodeBlockContent>
                </CodeBlock>
            </TraceStep>
        </Trace>
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TestSuite {
    pub name: String,
    pub tests: Vec<WorkStep>,
}

#[component]
pub fn TestResults(suites: Vec<TestSuite>, #[prop(default = true)] default_open: bool) -> impl IntoView {
    let tests = || suites.iter().flat_map(|suite| &suite.tests);
    let passed = tests().filter(|item| item.status == TraceStatus::Completed).count();
    let failed = tests().filter(|item| item.status == TraceStatus::Failed).count();
    let pending = tests().count() - passed - failed;
    let summary = format!("{passed} passed · {failed} failed · {pending} pending");
    let status = if failed != 0 { TraceStatus::Failed } else if pending != 0 { TraceStatus::Pending } else { TraceStatus::Completed };
    view! {
        <Trace label="Test results">
            <TraceStep title="Test run" description=summary status=status default_open=default_open>
                <Trace label="Test suites">
                    {suites.into_iter().map(|suite| {
                        let state = work_state(&suite.tests);
                        view! {
                            <TraceStep title=suite.name status=state default_open=state == TraceStatus::Failed>
                                <Trace label="Tests">{work_rows(suite.tests)}</Trace>
                            </TraceStep>
                        }
                    }).collect_view()}
                </Trace>
            </TraceStep>
        </Trace>
    }
}
