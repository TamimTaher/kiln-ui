//! Live examples for the AI Elements compositions.

use crate::site::Gallery;
use crate::ui::ai_elements::*;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::code_block::{CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockSize, CodeBlockTitle};
use crate::ui::message_scroller::{MessageScrollController, MessageScrollItem};
use crate::ui::trace::TraceStatus;
use crate::ui::tree_view::TreeNode;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "ai-elements",
    title: "AI Elements",
    summary: "Build conversational interfaces in Rust, from composing a prompt to reviewing activity and sources.",
    examples: &[
        ("ai-chat", "Chat", "Conversation", "Send a prompt, follow a simulated reply, or jump to the latest turn."),
        ("ai-checkpoint", "Checkpoint", "Conversation", "Restore the earlier turn and remove the work that followed it."),
        ("ai-context", "Context", "Conversation", "Inspect used tokens and the input, output, and cached breakdown."),
        ("ai-message", "Message Turn", "Conversation", "Show a human turn, formatted reply, copy action, and toggleable feedback."),
        ("ai-model-selector", "Model Selector", "Conversation", "Choose a model and an effort level independently."),
        ("ai-prompt-input", "Prompt Input", "Conversation", "Compose a message, attach files, and send with Enter or the button."),
        ("ai-suggestion", "Suggestions", "Conversation", "Scroll through suggested prompts and choose one."),
        ("ai-confirmation", "Confirmation", "Approvals", "Record approval or denial before a proposed action proceeds."),
        ("ai-tool-approval", "Tool Approval", "Approvals", "Approve or deny a simulated action, then display its final state."),
        ("ai-chain-of-thought", "Chain of Thought", "Work summaries", "Expand a summary and visit the sources gathered during the work."),
        ("ai-plan", "Plan", "Work summaries", "Advance a plan and update its completed step count."),
        ("ai-plan-details", "Plan with Details", "Work summaries", "Add context above the steps and explain an individual step in a disclosure."),
        ("ai-queue", "Queue", "Work summaries", "Move an item from remaining to completed."),
        ("ai-queue-descriptions", "Queue with Descriptions", "Work summaries", "Expand a queue item with notes next to a plain item."),
        ("ai-reasoning", "Streaming Summary", "Work summaries", "Expand a user-visible summary and replay its updates."),
        ("ai-reasoning-duration", "Summary Duration", "Work summaries", "Display the elapsed time reported by the application."),
        ("ai-task", "Task", "Work summaries", "Update completed work and switch the task title to past tense."),
        ("ai-file-tree", "File Tree", "Sources and files", "Navigate the changed files by folder and select an entry."),
        ("ai-inline-citation", "Inline Citation", "Sources and files", "Reveal the title and description of a source inside a sentence."),
        ("ai-sources", "Sources", "Sources and files", "Open an expandable list of titled, linked references."),
        ("ai-stack-trace", "Stack Trace", "Execution details", "Inspect the application frames of a failed preview."),
        ("ai-stack-trace-frame-links", "Stack Trace with Frame Links", "Execution details", "Keep application frames up front and group dependency frames."),
        ("ai-subagent", "Subagent", "Execution details", "See a completed delegate's task, work, and result."),
        ("ai-subagent-running", "Running Subagent", "Execution details", "Append a result after a delegated task finishes."),
        ("ai-subagent-details", "Subagent Details", "Execution details", "Show the delegated assignment, model, tools, and runtime."),
        ("ai-terminal", "Streaming Terminal Output", "Execution details", "Open automatically when the first line arrives, then stream the exit status."),
        ("ai-terminal-exit-code", "Terminal Exit Code", "Execution details", "Distinguish a successful command from one that returned a nonzero exit code."),
        ("ai-test-results", "Test Results", "Execution details", "See the run totals and inspect a failed assertion."),
        ("ai-test-results-suites", "Test Results by Suite", "Execution details", "Group results by file and expand the suite with failures."),
        ("ai-tool", "Tool Input and Output", "Execution details", "Inspect the matching arguments and result of a sample lookup."),
        ("ai-tool-states", "Tool States", "Execution details", "Compare lifecycle states and inspect available results."),
        ("ai-tool-output-in-a-sheet", "Tool Output in a Sheet", "Execution details", "Inspect a larger result in a keyboard-dismissible sheet."),
    ],
    source: include_str!("ai_elements.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "ai-chat" => chat().into_any(),
        "ai-chain-of-thought" => chain_of_thought().into_any(),
        "ai-checkpoint" => checkpoint().into_any(),
        "ai-confirmation" => confirmation().into_any(),
        "ai-context" => context().into_any(),
        "ai-file-tree" => file_tree().into_any(),
        "ai-inline-citation" => inline_citation().into_any(),
        "ai-message" => message().into_any(),
        "ai-model-selector" => model_selector().into_any(),
        "ai-plan" => plan().into_any(),
        "ai-plan-details" => plan_details().into_any(),
        "ai-prompt-input" => prompt_input().into_any(),
        "ai-queue" => queue().into_any(),
        "ai-queue-descriptions" => queue_descriptions().into_any(),
        "ai-reasoning" => reasoning().into_any(),
        "ai-reasoning-duration" => reasoning_duration().into_any(),
        "ai-sources" => sources().into_any(),
        "ai-stack-trace" => stack_trace().into_any(),
        "ai-stack-trace-frame-links" => stack_trace_frame_links().into_any(),
        "ai-subagent" => subagent().into_any(),
        "ai-subagent-running" => subagent_running().into_any(),
        "ai-subagent-details" => subagent_details().into_any(),
        "ai-suggestion" => suggestion().into_any(),
        "ai-task" => task().into_any(),
        "ai-terminal" => terminal().into_any(),
        "ai-terminal-exit-code" => terminal_exit_code().into_any(),
        "ai-test-results" => test_results().into_any(),
        "ai-test-results-suites" => test_results_suites().into_any(),
        "ai-tool" => tool().into_any(),
        "ai-tool-states" => tool_states().into_any(),
        "ai-tool-output-in-a-sheet" => tool_output_in_a_sheet().into_any(),
        "ai-tool-approval" => tool_approval().into_any(),
        _ => ().into_any(),
    }
}

// <ai-chain-of-thought>
fn chain_of_thought() -> impl IntoView {
    let steps = vec![
        WorkStep::new("Found the latest access policy", TraceStatus::Completed).described("Read the museum's public access notes."),
        WorkStep::new("Checked the Friday schedule", TraceStatus::Completed),
        WorkStep::new("Could not verify parking", TraceStatus::Failed).described("The published notes did not list a parking contact."),
    ];
    let sources = vec![
        Source::new("Museum access policy", "W3C WAI", "Guidance for accessible venues and events.", "https://www.w3.org/WAI/teach-advocate/accessible-events/"),
        Source::new("Workshop notes", "Kiln UI", "Examples for displaying conversational messages.", "/message"),
    ];
    view! { <ChainOfThought summary="Checked workshop access" steps=steps sources=sources default_open=true /> }
}
// </ai-chain-of-thought>

// <ai-chat>
// <hero>
fn chat() -> impl IntoView {
    let controller = MessageScrollController::new();
    let draft = RwSignal::new(String::new());
    let turns = RwSignal::new(Vec::<(usize, String, Vec<String>)>::new());
    let reply = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let on_send = move |prompt: PromptSubmission| {
        let id = turns.with_untracked(Vec::len);
        let files = prompt.files.into_iter().map(|file| file.name()).collect();
        turns.update(|turns| turns.push((id, prompt.text, files)));
        reply.set(String::new());
        busy.set(true);
        use std::time::Duration;
        set_timeout(move || { let _ = reply.try_set("I found the workshop notes.".into()); }, Duration::from_millis(250));
        set_timeout(move || {
            let _ = reply.try_set("I found the workshop notes. The side entrance opens at 9 am.".into());
            let _ = busy.try_set(false);
        }, Duration::from_millis(650));
    };
    view! {
        <div class="grid min-w-0 gap-2">
            <AiChat controller=controller class="h-60">
                <MessageScrollItem id="welcome"><AiMessage text="What would you like to check before the workshop?" /></MessageScrollItem>
                <For each=move || turns.get() key=|(id, _, _)| *id
                    children=move |(id, text, files)| view! {
                        <MessageScrollItem id=format!("turn-{id}") scroll_anchor=true>
                            <div class="grid gap-2">
                                <AiMessage text=text outgoing=true />
                                {(!files.is_empty()).then(|| view! {
                                    <div class="ms-auto text-xs text-muted-foreground">{files.join(", ")}</div>
                                })}
                                <Show when=move || turns.with(|turns| turns.len() == id + 1)
                                    fallback=move || view! { <AiMessage text="I found the workshop notes. The side entrance opens at 9 am." /> }>
                                    <AiMessage text=Signal::derive(move || if reply.with(String::is_empty) { "Checking the notes…".into() } else { reply.get() }) />
                                </Show>
                            </div>
                        </MessageScrollItem>
                    } />
            </AiChat>
            <div class="flex justify-between gap-2">
                <p role="status" class="text-xs text-muted-foreground">
                    {move || if busy.get() { "Reply in progress" } else if turns.with(Vec::is_empty) { "" } else { "Reply ready" }}
                </p>
                <Button size=Size::Xs variant=Variant::Outline on:click=move |_| controller.jump_to_latest()>"Latest"</Button>
            </div>
            <PromptInput text=draft label="Ask about the workshop" disabled=busy on_send=on_send />
        </div>
    }
}
// </hero>
// </ai-chat>

// <ai-checkpoint>
fn checkpoint() -> impl IntoView {
    let restored = RwSignal::new(false);
    view! {
        <div class="grid gap-3">
            <AiMessage outgoing=true text="Save the confirmed workshop schedule." />
            <AiMessage text="The workshop schedule is saved." />
            <Checkpoint label="Schedule saved" disabled=restored on_restore=move |()| restored.set(true) />
            <Show when=move || !restored.get()>
                <AiMessage outgoing=true text="Draft a different schedule." />
                <AiMessage text="I drafted a version that moves the tour to Wednesday." />
            </Show>
            <p role="status" class="text-xs text-muted-foreground">{move || restored.get().then_some("Restored the saved schedule.")}</p>
        </div>
    }
}
// </ai-checkpoint>

// <ai-confirmation>
fn confirmation() -> impl IntoView {
    let decision = RwSignal::new(Approval::Pending);
    view! {
        <div class="grid gap-2">
            <Confirmation title="Prepare an attendance summary?" description="The summary uses the workshop's sample attendance list."
                state=decision on_decision=move |choice| decision.set(choice) />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start"
                on:click=move |_| decision.set(Approval::Pending)>"Reset request"</Button>
        </div>
    }
}
// </ai-confirmation>

// <ai-context>
fn context() -> impl IntoView {
    let tokens = RwSignal::new(ContextTokens { input: 3_200, output: 1_200, cached: 400, capacity: 8_000 });
    view! {
        <div class="flex flex-wrap items-center gap-2">
            <ContextUsage tokens=tokens />
            <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || tokens.get().output == 2_000)
                on:click=move |_| tokens.update(|tokens| tokens.output = 2_000)>"Add a reply"</Button>
        </div>
    }
}
// </ai-context>

// <ai-file-tree>
fn file_tree() -> impl IntoView {
    let files = RwSignal::new(vec![
        TreeNode::folder("guides", "guides", vec![TreeNode::file("guides/access.md", "access.md"), TreeNode::file("guides/visit.md", "visit.md")]),
        TreeNode::folder("data", "data", vec![TreeNode::file("data/rooms.json", "rooms.json")]),
        TreeNode::file("README.md", "README.md"),
    ]);
    let selected = RwSignal::new(Vec::<String>::new());
    let expanded = RwSignal::new(vec!["guides".into()]);
    view! {
        <div class="grid gap-2">
            <FileTree collection=files selected=selected expanded=expanded />
            <p role="status" class="text-sm text-muted-foreground">
                {move || selected.with(|files| files.first().map(|file| format!("Selected {file}")).unwrap_or_else(|| "Choose a file".into()))}
            </p>
        </div>
    }
}
// </ai-file-tree>

// <ai-inline-citation>
fn inline_citation() -> impl IntoView {
    let source = Source::new("Organizing accessible events", "w3.org", "A checklist for planning accessible in-person and remote events.", "https://www.w3.org/WAI/teach-advocate/accessible-events/");
    view! { <p class="text-sm leading-relaxed">"Ask participants about access needs before confirming the venue. " <InlineCitation source=source /></p> }
}
// </ai-inline-citation>

// <ai-message>
fn message() -> impl IntoView {
    const CODE: &str = "let starts_at = \"09:00\";";
    const TEXT: &str = "The workshop starts at 9 am.\n\n```rust\nlet starts_at = \"09:00\";\n```";
    view! {
        <div class="grid gap-3">
            <AiMessage text="When should I open the workshop room?" outgoing=true />
            <AiMessage text=TEXT>
                <div class="grid min-w-0 gap-2 rounded-lg border bg-card p-3 text-sm">
                    <p>"The workshop starts at "<strong>"9 am"</strong>"."</p>
                    <CodeBlock size=CodeBlockSize::Sm>
                        <CodeBlockHeader>
                            <CodeBlockTitle>"schedule.rs"</CodeBlockTitle>
                            <CodeBlockActions><CodeBlockCopyButton value=CODE /></CodeBlockActions>
                        </CodeBlockHeader>
                        <CodeBlockContent code=CODE line_numbers=true />
                    </CodeBlock>
                </div>
            </AiMessage>
        </div>
    }
}
// </ai-message>

// <ai-model-selector>
fn model_selector() -> impl IntoView {
    let model = RwSignal::new("Swift".to_string());
    let effort = RwSignal::new("Balanced".to_string());
    view! {
        <div class="grid gap-2">
            <ModelSelector model=model effort=effort models=&["Swift", "Atlas", "Local"] efforts=&["Quick", "Balanced", "Deep"] />
            <p role="status" class="text-xs text-muted-foreground">{move || format!("{} · {} effort", model.get(), effort.get())}</p>
        </div>
    }
}
// </ai-model-selector>

// <ai-plan>
fn plan() -> impl IntoView {
    let steps = RwSignal::new(vec![
        WorkStep::new("Review room requests", TraceStatus::Completed),
        WorkStep::new("Confirm the accessible route", TraceStatus::Running),
        WorkStep::new("Publish the visit schedule", TraceStatus::Pending),
    ]);
    let advance = move |_| steps.update(|steps| {
        if let Some(index) = steps.iter().position(|step| step.status != TraceStatus::Completed) {
            steps[index].status = TraceStatus::Completed;
            if let Some(next) = steps.get_mut(index + 1) { next.status = TraceStatus::Running; }
        }
    });
    view! {
        <div class="grid gap-2">
            <Plan title="Prepare the site visit" steps=steps default_open=true />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start" on:click=advance>"Complete next step"</Button>
        </div>
    }
}
// </ai-plan>

// <ai-plan-details>
fn plan_details() -> impl IntoView {
    let steps = vec![
        WorkStep::new("Photograph the side entrance", TraceStatus::Completed).described("Capture the ramp and the door handle from ground level."),
        WorkStep::new("Check interpreter availability", TraceStatus::Pending).described("Confirm the slot before sending invitations."),
    ];
    view! { <Plan title="Accessibility review" description="Collect practical access details for the event page." steps=steps default_open=true /> }
}
// </ai-plan-details>

// <ai-prompt-input>
fn prompt_input() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let submitted = RwSignal::new(String::new());
    let model = RwSignal::new("Swift".to_string());
    let effort = RwSignal::new("Balanced".to_string());
    let submit = move |prompt: PromptSubmission| {
        let names = prompt.files.iter().map(|file| file.name()).collect::<Vec<_>>();
        submitted.set(format!("Sent with {} · {} effort: {}{}", model.get_untracked(), effort.get_untracked(),
            prompt.text, if names.is_empty() { String::new() } else { format!(" ({})", names.join(", ")) }));
    };
    view! {
        <div class="grid gap-2">
            <PromptInput text=text on_send=submit tools=move || view! {
                <ModelSelector model=model effort=effort models=&["Swift", "Atlas"] efforts=&["Balanced", "Deep"] />
            } />
            <p role="status" class="whitespace-pre-wrap break-words text-sm text-muted-foreground">{submitted}</p>
        </div>
    }
}
// </ai-prompt-input>

// <ai-queue>
fn queue() -> impl IntoView {
    let steps = RwSignal::new(vec![
        WorkStep::new("Collect venue photos", TraceStatus::Completed),
        WorkStep::new("List the seating options", TraceStatus::Running),
        WorkStep::new("Confirm the arrival time", TraceStatus::Pending),
    ]);
    view! {
        <div class="grid gap-2">
            <Queue steps=steps />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start" on:click=move |_| {
                steps.update(|steps| {
                    if let Some(step) = steps.iter_mut().find(|step| step.status != TraceStatus::Completed) {
                        step.status = TraceStatus::Completed;
                    }
                });
            }>"Complete queue item"</Button>
        </div>
    }
}
// </ai-queue>

// <ai-queue-descriptions>
fn queue_descriptions() -> impl IntoView {
    let steps = vec![
        WorkStep::new("Share the room plan", TraceStatus::Running).described("Include the two accessible entrances and the quiet area."),
        WorkStep::new("Book a technician", TraceStatus::Pending),
        WorkStep::new("Reserve the studio", TraceStatus::Completed).described("The reservation covers 8 am to noon."),
    ];
    view! { <Queue steps=steps /> }
}
// </ai-queue-descriptions>

// <ai-reasoning>
fn reasoning() -> impl IntoView {
    let summary = RwSignal::new("The next update will summarize the venue requirements.".to_string());
    let running = RwSignal::new(false);
    let replay = move |_| {
        use std::time::Duration;
        running.set(true);
        summary.set("Checked the published room capacity.".into());
        set_timeout(move || {
            let _ = summary.try_set("Checked the published room capacity. Confirmed a step-free entrance and seating for 20.".into());
            let _ = running.try_set(false);
        }, Duration::from_millis(650));
    };
    view! {
        <div class="grid gap-2">
            <Reasoning summary=summary running=running default_open=true />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start" disabled=running on:click=replay>"Replay summary"</Button>
        </div>
    }
}
// </ai-reasoning>

// <ai-reasoning-duration>
fn reasoning_duration() -> impl IntoView {
    view! {
        <Reasoning summary="Compared the timetable with the venue's published visiting hours."
            running=false seconds=1.8 default_open=true />
    }
}
// </ai-reasoning-duration>

// <ai-sources>
fn sources() -> impl IntoView {
    let sources = vec![
        Source::new("Accessible event planning", "W3C WAI", "Checklist for event organizers.", "https://www.w3.org/WAI/teach-advocate/accessible-events/"),
        Source::new("Conversation examples", "Kiln UI", "Examples of message layout and actions.", "/message-examples"),
    ];
    view! { <Sources sources=sources /> }
}
// </ai-sources>

// <ai-stack-trace>
fn stack_trace() -> impl IntoView {
    let frames = vec![
        StackFrame { location: "build_schedule · src/schedule.rs:42".into(), href: None, dependency: false },
        StackFrame { location: "render_workshop · src/workshop.rs:18".into(), href: None, dependency: false },
    ];
    view! { <StackTrace error="Preview failed: missing room capacity" frames=frames /> }
}
// </ai-stack-trace>

// <ai-stack-trace-frame-links>
fn stack_trace_frame_links() -> impl IntoView {
    let frames = vec![
        StackFrame { location: "Read the Code Block guide".into(), href: Some("/code-block".into()), dependency: false },
        StackFrame { location: "renderer::dispatch · runtime.rs:96".into(), href: None, dependency: true },
        StackFrame { location: "renderer::mount · runtime.rs:51".into(), href: None, dependency: true },
    ];
    view! { <StackTrace error="Render failed: empty attachment" frames=frames /> }
}
// </ai-stack-trace-frame-links>

// <ai-subagent>
fn subagent() -> impl IntoView {
    let steps = vec![
        WorkStep::new("Read the existing schedule", TraceStatus::Completed),
        WorkStep::new("Compare room availability", TraceStatus::Completed),
    ];
    view! {
        <Subagent name="Schedule reviewer" assignment="Compare the workshop schedule with the confirmed booking."
            steps=steps status=TraceStatus::Completed result="The two schedules agree." default_open=true />
    }
}
// </ai-subagent>

// <ai-subagent-running>
fn subagent_running() -> impl IntoView {
    let status = RwSignal::new(TraceStatus::Running);
    let result = RwSignal::new(String::new());
    let steps = RwSignal::new(vec![WorkStep::new("Check each room entry", TraceStatus::Running)]);
    view! {
        <div class="grid gap-2">
            <Subagent name="Room reviewer" assignment="Check the room entries against the booking list." steps=steps status=status result=result default_open=true />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start"
                disabled=Signal::derive(move || status.get() == TraceStatus::Completed)
                on:click=move |_| {
                    steps.update(|steps| steps[0].status = TraceStatus::Completed);
                    result.set("All four rooms match the booking list.".into());
                    status.set(TraceStatus::Completed);
                }>"Finish review"</Button>
        </div>
    }
}
// </ai-subagent-running>

// <ai-subagent-details>
fn subagent_details() -> impl IntoView {
    let steps = vec![WorkStep::new("Compare the venue policies", TraceStatus::Completed)];
    view! {
        <Subagent name="Accessibility reviewer" assignment="Verify the venue's accessibility guidance."
            steps=steps status=TraceStatus::Completed result="Two entries need a clearer point of contact."
            model="Atlas" tools=vec!["Document search".into(), "Notes".into()] seconds=2.4 default_open=true />
    }
}
// </ai-subagent-details>

// <ai-suggestion>
fn suggestion() -> impl IntoView {
    let chosen = RwSignal::new(String::new());
    view! {
        <div class="grid min-w-0 gap-2">
            <Suggestions prompts=&["Check room capacity", "Draft the schedule", "Find the nearest entrance", "Summarize the visit notes"]
                on_pick=move |prompt| chosen.set(prompt) />
            <p role="status" class="text-sm text-muted-foreground">
                {move || if chosen.with(String::is_empty) { "Choose a suggestion.".into() } else { format!("Selected: {}", chosen.get()) }}
            </p>
        </div>
    }
}
// </ai-suggestion>

// <ai-task>
fn task() -> impl IntoView {
    let finished = RwSignal::new(false);
    let steps = Signal::derive(move || vec![
        WorkStep::new("Located the visit notes", TraceStatus::Completed),
        if finished.get() { WorkStep::new("Updated the room metadata", TraceStatus::Completed) }
        else { WorkStep::new("Updating the room metadata", TraceStatus::Running) },
    ]);
    let title = Signal::derive(move || if finished.get() { "Updated the visit notes".to_owned() } else { "Updating the visit notes".to_owned() });
    view! {
        <div class="grid gap-2">
            <Task title=title steps=steps />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start" disabled=finished
                on:click=move |_| finished.set(true)>"Finish task"</Button>
        </div>
    }
}
// </ai-task>

// <ai-terminal>
fn terminal() -> impl IntoView {
    let output = RwSignal::new(String::new());
    let exit = RwSignal::new(None::<i32>);
    let count = RwSignal::new(0u8);
    view! {
        <div class="grid gap-2">
            <Terminal command="cargo test --lib" output=output exit_code=exit />
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start"
                disabled=Signal::derive(move || exit.get().is_some())
                on:click=move |_| {
                    count.update(|count| *count += 1);
                    if count.get_untracked() == 1 {
                        output.set("running 2 tests\n".into());
                    } else {
                        output.update(|output| output.push_str("test schedule::dates ... ok\ntest schedule::rooms ... ok\n"));
                        exit.set(Some(0));
                    }
                }>"Append output"</Button>
        </div>
    }
}
// </ai-terminal>

// <ai-terminal-exit-code>
fn terminal_exit_code() -> impl IntoView {
    view! {
        <div class="grid gap-2">
            <Terminal command="cargo check" output="Finished checking the workspace" exit_code=Signal::stored(Some(0)) open_on_output=false />
            <Terminal command="cargo test --lib" output="test schedule::room_capacity ... FAILED" exit_code=Signal::stored(Some(101)) default_open=true />
        </div>
    }
}
// </ai-terminal-exit-code>

// <ai-test-results>
fn test_results() -> impl IntoView {
    let suites = vec![TestSuite { name: "schedule.rs".into(), tests: vec![
        WorkStep::new("accepts the booking window", TraceStatus::Completed),
        WorkStep::new("requires room capacity", TraceStatus::Failed).described("Expected a capacity of 16. The fixture returned 0."),
    ]}];
    view! { <TestResults suites=suites /> }
}
// </ai-test-results>

// <ai-test-results-suites>
fn test_results_suites() -> impl IntoView {
    let suites = vec![
        TestSuite { name: "calendar.rs".into(), tests: vec![
            WorkStep::new("starts the week on Monday", TraceStatus::Completed),
            WorkStep::new("rejects blocked dates", TraceStatus::Completed),
        ] },
        TestSuite { name: "rooms.rs".into(), tests: vec![
            WorkStep::new("lists room capacity", TraceStatus::Failed).described("Missing capacity for the east studio."),
            WorkStep::new("filters by venue", TraceStatus::Pending),
        ] },
    ];
    view! { <TestResults suites=suites /> }
}
// </ai-test-results-suites>

// <ai-tool>
fn tool() -> impl IntoView {
    view! {
        <Tool title="Look up workshop rooms" state=ToolState::Succeeded
            input="{\"building\": \"North Hall\"}" output="{\"rooms\": [\"Studio 1\", \"Studio 4\"]}" default_open=true />
    }
}
// </ai-tool>

// <ai-tool-states>
fn tool_states() -> impl IntoView {
    let states = [
        ("Waiting on transport", ToolState::Queued), ("Preparing arguments", ToolState::ReadingInput),
        ("Waiting for a decision", ToolState::AwaitingApproval), ("Checking rooms", ToolState::Running),
        ("Room details retrieved", ToolState::Succeeded), ("Room lookup failed", ToolState::Failed),
        ("Export request denied", ToolState::Denied),
    ];
    view! {
        <div class="grid gap-1.5">
            {states.map(|(title, state)| view! { <Tool title=title state=state /> }).collect_view()}
        </div>
    }
}
// </ai-tool-states>

// <ai-tool-output-in-a-sheet>
fn tool_output_in_a_sheet() -> impl IntoView {
    view! {
        <Tool title="Inspect the venue summary" state=ToolState::Succeeded sheet=true
            input="{\"venue\": \"East Studio\"}" output="East Studio\nCapacity: 16\nStep-free entry: east doors\nQuiet room: on the same level\nCheck-in: 08:45" />
    }
}
// </ai-tool-output-in-a-sheet>

// <ai-tool-approval>
fn tool_approval() -> impl IntoView {
    let decision = RwSignal::new(Approval::Pending);
    let state = Signal::derive(move || match decision.get() {
        Approval::Approved => ToolState::Succeeded,
        Approval::Denied => ToolState::Denied,
        Approval::Pending => ToolState::AwaitingApproval,
    });
    let output = Signal::derive(move || match decision.get() {
        Approval::Approved => "Prepared the sample visit summary.".into(),
        Approval::Denied => "The request was declined.".into(),
        Approval::Pending => String::new(),
    });
    view! {
        <div class="grid gap-2">
            <Show when=move || decision.get() == Approval::Pending fallback=move || view! {
                <Tool title="Prepare visit summary" state=state output=output default_open=true />
            }>
                <Confirmation title="Prepare the visit summary?" description="The preview uses sample data from this gallery."
                    state=decision on_decision=move |choice| decision.set(choice) />
            </Show>
            <Button size=Size::Xs variant=Variant::Outline class="justify-self-start"
                on:click=move |_| decision.set(Approval::Pending)>"Reset approval"</Button>
        </div>
    }
}
// </ai-tool-approval>
