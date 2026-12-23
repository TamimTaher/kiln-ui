//! Live examples for Trace.

use crate::site::Gallery;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::dialog::{Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::message::{Message, MessageAlign, MessageContent};
use crate::ui::sheet::{Sheet, SheetContent, SheetDescription, SheetHeader, SheetTitle, SheetTrigger};
use crate::ui::trace::TraceLine;
use crate::ui::icon::Icon;
use crate::ui::trace::{Trace, TraceStatus, TraceStep};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "trace",
    title: "Trace",
    summary: "Activity entries for checks, tool output, and sources.",
    examples: &[
        ("trace-activity-steps", "Expandable Activity Trace", "Trace", "Expand a completed check or a failed command to inspect the details."),
        ("trace-static-line", "Static Trace Line", "Trace", "Read a completed step with no disclosure or action."),
        ("trace-status-states", "Trace Statuses", "Trace", "Compare pending, running, completed, and failed steps."),
        ("trace-step-description", "Trace Description", "Trace", "Add a count, duration, or other detail below the step title."),
        ("trace-collapsible-detail", "Collapsible Trace Step", "Trace", "Expand a row to read its output in context."),
        ("trace-controlled-open", "Trace Open State", "Trace", "Compare an initially expanded row and a controlled disclosure."),
        ("trace-linked-step", "Linked Trace Step", "Trace", "A trace row opens a related source page as a native link."),
        ("trace-dialog-detail", "Trace with Dialog", "Trace", "Open the full inspection result in a dialog."),
        ("trace-sheet-detail", "Trace with Sheet", "Trace", "Open a side sheet to inspect the change without leaving the trace."),
        ("trace-grouped-steps", "Grouped Trace", "Trace", "Combine text, linked sources, and a disclosure in one ordered list."),
        ("trace-linked-sources", "Trace Sources", "Trace", "Expand a sources summary to reach the underlying links."),
        ("trace-nested-steps", "Trace Reasoning Summary", "Trace", "A concise planning summary opens a list of checks."),
        ("trace-commit-diffs", "Trace Commit and Diffs", "Trace", "Expand a change summary, then open each file’s diff in a Sheet."),
        ("trace-complete-turn", "Trace Across a Conversation Turn", "Trace", "Show the request, nested activity, and final reply together."),
        ("trace-streamed-summary", "Streaming Reasoning Summary", "Trace", "Advance a sample run to reveal the summary after its first update."),
        ("trace-tool-execution", "Tool Call Trace", "Trace", "Advance a simulated tool call and inspect its request and result."),
    ],
    source: include_str!("trace.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "trace-activity-steps" => example().into_any(),
        "trace-static-line" => trace_static_line().into_any(),
        "trace-status-states" => trace_status_states().into_any(),
        "trace-step-description" => trace_step_description().into_any(),
        "trace-collapsible-detail" => trace_collapsible_detail().into_any(),
        "trace-controlled-open" => trace_controlled_open().into_any(),
        "trace-linked-step" => trace_linked_step().into_any(),
        "trace-dialog-detail" => trace_dialog_detail().into_any(),
        "trace-sheet-detail" => trace_sheet_detail().into_any(),
        "trace-grouped-steps" => trace_grouped_steps().into_any(),
        "trace-linked-sources" => trace_linked_sources().into_any(),
        "trace-nested-steps" => trace_nested_steps().into_any(),
        "trace-commit-diffs" => trace_commit_diffs().into_any(),
        "trace-complete-turn" => trace_complete_turn().into_any(),
        "trace-streamed-summary" => trace_streamed_summary().into_any(),
        "trace-tool-execution" => trace_tool_execution().into_any(),
        _ => ().into_any(),
    }
}

// <trace-static-line>
fn trace_static_line() -> impl IntoView {
    view! { <Trace class="max-w-md"><TraceStep title="Opened the project schedule" /></Trace> }
}
// </trace-static-line>

// <trace-status-states>
fn trace_status_states() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Find a room" status=TraceStatus::Completed />
            <TraceStep title="Check access" status=TraceStatus::Running />
            <TraceStep title="Read the lockbox instructions" status=TraceStatus::Failed />
            <TraceStep title="Send the update" status=TraceStatus::Pending />
        </Trace>
    }
}
// </trace-status-states>

// <trace-step-description>
fn trace_step_description() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Compared the booking options" description="Three available rooms from two buildings" />
        </Trace>
    }
}
// </trace-step-description>

// <trace-collapsible-detail>
fn trace_collapsible_detail() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Checked the room directory">
                <p>"Room 204 has seating for 16 and step-free access."</p>
            </TraceStep>
        </Trace>
    }
}
// </trace-collapsible-detail>

// <trace-controlled-open>
fn trace_controlled_open() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Button size=Size::Sm variant=Variant::Outline class="justify-self-start" on:click=move |_| open.update(|expanded| *expanded = !*expanded)>
                {move || if open.get() { "Close controlled step" } else { "Open controlled step" }}
            </Button>
            <Trace>
                <TraceStep title="Initially expanded" default_open=true><p>"Visible on load."</p></TraceStep>
                <TraceStep title="Controlled details" open=open><p>"This row and the button share open state."</p></TraceStep>
            </Trace>
        </div>
    }
}
// </trace-controlled-open>

// <trace-linked-step>
fn trace_linked_step() -> impl IntoView {
    view! { <Trace class="max-w-md"><TraceStep title="Read the Message docs" description="Component guide" href="/message" /></Trace> }
}
// </trace-linked-step>

// <trace-dialog-detail>
fn trace_dialog_detail() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <li>
                <Dialog>
                    <DialogTrigger variant=Variant::Ghost class="w-full justify-start">
                        <TraceLine title="Inspect room details" status=TraceStatus::Completed />
                    </DialogTrigger>
                    <DialogContent>
                        <DialogHeader><DialogTitle>"Room inspection"</DialogTitle><DialogDescription>"Room 204 · North Building"</DialogDescription></DialogHeader>
                        <p class="text-sm">"Projector, step-free access, and sixteen seats."</p>
                    </DialogContent>
                </Dialog>
            </li>
        </Trace>
    }
}
// </trace-dialog-detail>

// <trace-sheet-detail>
fn trace_sheet_detail() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <li>
                <Sheet>
                    <SheetTrigger variant=Variant::Ghost class="w-full justify-start"><TraceLine title="Inspect schedule changes" /></SheetTrigger>
                    <SheetContent>
                        <SheetHeader><SheetTitle>"Schedule changes"</SheetTitle><SheetDescription>"The afternoon session moved by 30 minutes."</SheetDescription></SheetHeader>
                        <pre class="mx-4 overflow-x-auto rounded-md bg-muted p-3">"- 14:00 Walkthrough\n+ 14:30 Walkthrough"</pre>
                    </SheetContent>
                </Sheet>
            </li>
        </Trace>
    }
}
// </trace-sheet-detail>

// <trace-grouped-steps>
fn trace_grouped_steps() -> impl IntoView {
    view! {
        <Trace class="max-w-md" label="Visit preparation">
            <TraceStep title="Read the schedule" status=TraceStatus::Completed />
            <TraceStep title="Open attachment guidance" href="/attachment" />
            <TraceStep title="Check access notes"><p>"Use the north entrance before 5 pm."</p></TraceStep>
        </Trace>
    }
}
// </trace-grouped-steps>

// <trace-linked-sources>
fn trace_linked_sources() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Used two sources">
                <Trace label="Source pages">
                    <TraceStep title="Attachment" href="/attachment" />
                    <TraceStep title="Message Scroller" href="/message-scroller" />
                </Trace>
            </TraceStep>
        </Trace>
    }
}
// </trace-linked-sources>

// <trace-nested-steps>
fn trace_nested_steps() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Reviewed the visit plan" description="2 checks" status=TraceStatus::Completed>
                <Trace label="Planning checks">
                    <TraceStep title="Compare the available rooms" status=TraceStatus::Completed />
                    <TraceStep title="Confirm the step-free route" status=TraceStatus::Completed />
                </Trace>
            </TraceStep>
        </Trace>
    }
}
// </trace-nested-steps>

// <trace-commit-diffs>
fn trace_commit_diffs() -> impl IntoView {
    view! {
        <Trace class="max-w-md">
            <TraceStep title="Update the visit schedule" description="2 files changed" status=TraceStatus::Completed>
                <Trace label="Changed files">
                    {[
                        ("Edited schedule.md", "+1 −1", "- 14:00 Walkthrough\n+ 14:30 Walkthrough"),
                        ("Added access.md", "+1", "+ Use the north entrance."),
                    ].into_iter().map(|(name, count, diff)| view! {
                        <li>
                            <Sheet>
                                <SheetTrigger variant=Variant::Ghost class="w-full justify-start">
                                    <TraceLine title=name description=count />
                                </SheetTrigger>
                                <SheetContent>
                                    <SheetHeader><SheetTitle>{name}</SheetTitle><SheetDescription>{count}</SheetDescription></SheetHeader>
                                    <pre class="mx-4 overflow-x-auto rounded-md bg-muted p-3 text-xs">{diff}</pre>
                                </SheetContent>
                            </Sheet>
                        </li>
                    }).collect_view()}
                </Trace>
            </TraceStep>
        </Trace>
    }
}
// </trace-commit-diffs>

// <trace-complete-turn>
fn trace_complete_turn() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md gap-3">
            <Message align=MessageAlign::End><MessageContent><Bubble variant=BubbleVariant::Outgoing>"Can we meet at 2:30?"</Bubble></MessageContent></Message>
            <Trace label="Availability check">
                <TraceStep title="Checked availability" description="2 results">
                    <Trace label="Rooms">
                        <TraceStep title="Room 204" status=TraceStatus::Completed />
                        <TraceStep title="Room 108 already booked" />
                    </Trace>
                </TraceStep>
            </Trace>
            <Message><MessageContent><Bubble>"Room 204 is free at 2:30."</Bubble></MessageContent></Message>
        </div>
    }
}
// </trace-complete-turn>

// <trace-streamed-summary>
fn trace_streamed_summary() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Trace>
                <Show when=move || step.get() != 0 fallback=|| view! { <TraceStep title="Reviewing room availability" status=TraceStatus::Running /> }>
                    <TraceStep title="Room availability summary" default_open=true
                        status=Signal::derive(move || if step.get() == 1 { TraceStatus::Running } else { TraceStatus::Completed })>
                        <p>{move || if step.get() == 1 { "The north building has one room available." } else { "Room 204 is available at 2:30 and has step-free access." }}</p>
                    </TraceStep>
                </Show>
            </Trace>
            <Button size=Size::Sm variant=Variant::Outline class="justify-self-start" disabled=Signal::derive(move || step.get() >= 2)
                on:click=move |_| step.update(|step| *step += 1)>"Advance summary"</Button>
        </div>
    }
}
// </trace-streamed-summary>

// <trace-tool-execution>
fn trace_tool_execution() -> impl IntoView {
    let step = RwSignal::new(0_usize);
    let state = Signal::derive(move || match step.get() {
        0 => TraceStatus::Pending,
        1 => TraceStatus::Running,
        _ => TraceStatus::Completed,
    });
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Trace><TraceStep title="Check room directory" description="Room 204" status=state>
                <p>"Request: availability for Friday at 2:30 pm."</p>
                <p class="mt-1 text-muted-foreground">
                    {move || if step.get() == 2 { "Result: available." } else { "Waiting for result." }}
                </p>
            </TraceStep></Trace>
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start" disabled=Signal::derive(move || step.get() >= 2)
                on:click=move |_| step.update(|step| *step += 1)>"Advance tool call"</Button>
        </div>
    }
}
// </trace-tool-execution>

// <trace-activity-steps>
// <hero>
fn example() -> impl IntoView {
    view! {
        <div class="w-full max-w-md">
            <Trace label="Schedule review activity">
                <TraceStep title="Checked available rooms" description="Room directory" status=TraceStatus::Completed
                    icon=|| view! { <Icon d="M5 12.5l4.5 4.5L19 7.5" /> }.into_any()>
                    <p class="text-muted-foreground">"Room 204 is free from 2 to 4 pm."</p>
                </TraceStep>
                <TraceStep title="Checked calendar access" status=TraceStatus::Failed>
                    <pre class="overflow-x-auto rounded-md bg-muted p-2 font-mono text-xs">"Calendar export unavailable: permission required."</pre>
                </TraceStep>
                <TraceStep title="Drafted a replacement slot" status=TraceStatus::Pending />
            </Trace>
        </div>
    }
}
// </hero>
// </trace-activity-steps>
