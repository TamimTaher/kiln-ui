//! Live examples for Message Scroller.

use crate::site::Gallery;
use crate::ui::bubble::BubbleAlign;
use crate::ui::marker::Marker;
use crate::ui::message_scroller::MessageScrollStart;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::message::{Message, MessageAlign, MessageContent};
use crate::ui::message_scroller::{MessageScrollController, MessageScrollItem, MessageScroller};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "message-scroller",
    title: "Message Scroller",
    summary: "A conversation that follows replies and preserves the reader’s place when history loads.",
    examples: &[
        ("streaming-conversation", "Streaming Conversation", "Message Scroller", "Load older messages, add a reply, or jump to a saved point in the thread."),
        ("scroller-anchored-turn", "Anchoring Turns", "Message Scroller", "Start a turn and keep the prompt at the top as a reply grows."),
        ("scroller-group-anchors", "Anchoring a Group Chat", "Message Scroller", "Navigate to a speaker’s message or a system event in a shared thread."),
        ("scroller-previous-context", "Previous Context Peek", "Message Scroller", "Leave the bottom of the preceding message visible when jumping."),
        ("scroller-follow-reply", "Following the Live Edge", "Message Scroller", "Append a reply while at the latest message or while reading history."),
        ("scroller-saved-last-anchor", "Opening Saved Threads", "Message Scroller", "Open a saved conversation at its last marked turn."),
        ("scroller-prepended-history", "Loading Earlier Messages", "Message Scroller", "Prepend an older page without moving the current topic on screen."),
        ("scroller-animated-entry", "Animating New Messages", "Message Scroller", "Append a message with a short entrance animation that respects reduced motion."),
        ("scroller-message-jumps", "Jumping to Messages", "Message Scroller", "Use named controls to scroll and move keyboard focus to a message."),
        ("scroller-visible-message", "Tracking the Reader’s Position", "Message Scroller", "Read the ID of the first message visible on screen."),
        ("scroller-scroll-edges", "Reading Scroll State", "Message Scroller", "Read both edges to enable or disable navigation controls."),
    ],
    source: include_str!("message_scroller.rs"),
    render,
};

pub(crate) fn render(id: &str) -> AnyView {
    match id {
        "hero" | "streaming-conversation" => example().into_any(),
        "scroller-anchored-turn" => scroller_anchored_turn().into_any(),
        "scroller-group-anchors" => scroller_group_anchors().into_any(),
        "scroller-previous-context" => scroller_previous_context().into_any(),
        "scroller-follow-reply" => scroller_follow_reply().into_any(),
        "scroller-saved-last-anchor" => scroller_saved_last_anchor().into_any(),
        "scroller-prepended-history" => scroller_prepended_history().into_any(),
        "scroller-animated-entry" => scroller_animated_entry().into_any(),
        "scroller-message-jumps" => scroller_message_jumps().into_any(),
        "scroller-visible-message" => scroller_visible_message().into_any(),
        "scroller-scroll-edges" => scroller_scroll_edges().into_any(),
        _ => ().into_any(),
    }
}

// <scroller-anchored-turn>
fn scroller_anchored_turn() -> impl IntoView {
    let controller = MessageScrollController::new();
    let started = RwSignal::new(false);
    let reply = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm disabled=started on:click=move |_| {
                    started.set(true);
                    request_animation_frame(move || { controller.jump_to_message("new-turn"); });
                }>"Start a new turn"</Button>
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || !started.get() || reply.get())
                    on:click=move |_| reply.set(true)>"Add the reply"</Button>
            </div>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top follow=false class="h-52">
                <MessageScrollItem id="history"><Bubble>"Earlier in the day, the courier confirmed pickup."</Bubble></MessageScrollItem>
                <Show when=move || started.get()>
                    <MessageScrollItem id="new-turn" scroll_anchor=true class="grid min-h-64 content-start gap-3">
                        <Bubble variant=BubbleVariant::Outgoing align=BubbleAlign::End>"What time does the package arrive?"</Bubble>
                        <Show when=move || reply.get()><Bubble>"Delivery is scheduled between 1 and 3 pm."</Bubble></Show>
                    </MessageScrollItem>
                </Show>
            </MessageScroller>
        </div>
    }
}
// </scroller-anchored-turn>

// <scroller-group-anchors>
fn scroller_group_anchors() -> impl IntoView {
    let controller = MessageScrollController::new();
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.focus_message("request"); }>"Jump to Lena"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.focus_message("system"); }>"Jump to recording"</Button>
            </div>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top class="h-48">
                <MessageScrollItem id="welcome"><Bubble>"Jo · I’ve shared the workshop slides."</Bubble></MessageScrollItem>
                <MessageScrollItem id="request" scroll_anchor=true><Bubble>"Lena · Can someone record the demo?"</Bubble></MessageScrollItem>
                <MessageScrollItem id="ack"><Bubble>"Jo · I can take care of that."</Bubble></MessageScrollItem>
                <MessageScrollItem id="system" scroll_anchor=true><Marker>"Recording started"</Marker></MessageScrollItem>
                <MessageScrollItem id="demo"><Bubble>"Mika · The live demo is up next."</Bubble></MessageScrollItem>
                <MessageScrollItem id="summary"><Bubble>"Lena · I’ll summarize the questions."</Bubble></MessageScrollItem>
                <MessageScrollItem id="thanks"><Bubble>"Mika · Thanks, everyone."</Bubble></MessageScrollItem>
            </MessageScroller>
        </div>
    }
}
// </scroller-group-anchors>

// <scroller-previous-context>
fn scroller_previous_context() -> impl IntoView {
    let controller = MessageScrollController::new();
    let rows = [
        ("map", "The site map lists two loading areas."),
        ("ticket", "The visitor ticket covers the east entrance."),
        ("meeting", "Let’s meet outside the east entrance."),
        ("time", "The doors open at 8:30 am."),
        ("desk", "Pick up a visitor badge at the desk."),
        ("wrap", "The session ends just before lunch."),
    ];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start"
                on:click=move |_| { controller.jump_with_context("meeting", 35); }>"Show meeting with context"</Button>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top class="h-44">
                {rows.into_iter().map(|(id, text)| view! {
                    <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                }).collect_view()}
            </MessageScroller>
        </div>
    }
}
// </scroller-previous-context>

// <scroller-follow-reply>
fn scroller_follow_reply() -> impl IntoView {
    let controller = MessageScrollController::new();
    let count = RwSignal::new(0usize);
    let initial = ["The delivery is booked.", "The boxes are labeled.", "The address is confirmed.", "Keep the receipt.", "The courier is on the way."];
    let replies = ["The courier arrived.", "All six boxes are unloaded.", "The recipient signed the receipt."];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.jump_to_message("delivery"); }>"Read earlier"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| controller.jump_to_latest()>"Go to live edge"</Button>
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || count.get() == replies.len())
                    on:click=move |_| count.update(|value| *value += 1)>"Append reply"</Button>
            </div>
            <MessageScroller controller=controller class="h-44">
                {initial.into_iter().enumerate().map(|(index, text)| view! {
                    <MessageScrollItem id=if index == 0 { "delivery".into() } else { format!("delivery-{index}") }>
                        <Bubble>{text}</Bubble>
                    </MessageScrollItem>
                }).collect_view()}
                <For each=move || 0..count.get() key=|index| *index children=move |index| view! {
                    <MessageScrollItem id=format!("reply-{index}")><Bubble>{replies[index]}</Bubble></MessageScrollItem>
                } />
            </MessageScroller>
            <p class="text-xs text-muted-foreground">{move || if controller.at_latest().get() { "Following replies" } else { "Reading earlier messages" }}</p>
        </div>
    }
}
// </scroller-follow-reply>

// <scroller-saved-last-anchor>
fn scroller_saved_last_anchor() -> impl IntoView {
    let archive = RwSignal::new(false);
    let conversation = Signal::derive(move || if archive.get() { "archive".to_string() } else { "current".to_string() });
    let current = [("hello", "Check-in begins at noon."), ("schedule", "The schedule is in the welcome pack."), ("current-turn", "Can we move the studio tour to Tuesday?"), ("answer", "Tuesday works."), ("note", "I’ll update the schedule."), ("done", "The calendar is updated.")];
    let saved = [("opening", "The studio opened on Monday."), ("visitors", "Twenty people booked a tour."), ("saved-turn", "Which day did the newsletter go out?"), ("date", "It went out on Thursday."), ("counts", "Eleven subscribers booked tours."), ("close", "The report is in the archive.")];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start" on:click=move |_| archive.update(|value| *value = !*value)>
                {move || if archive.get() { "Open current thread" } else { "Open archive thread" }}
            </Button>
            <MessageScroller conversation=conversation start_at=MessageScrollStart::LastAnchor class="h-44">
                <For each=move || if archive.get() { saved } else { current } key=|(id, _)| *id
                    children=|(id, text)| view! {
                        <MessageScrollItem id=id scroll_anchor=id.ends_with("-turn")><Bubble>{text}</Bubble></MessageScrollItem>
                    } />
            </MessageScroller>
        </div>
    }
}
// </scroller-saved-last-anchor>

// <scroller-prepended-history>
fn scroller_prepended_history() -> impl IntoView {
    let older = RwSignal::new(false);
    let history = [("archive-a", "The west hall opened at nine."), ("archive-b", "We received the access cards."), ("archive-c", "All visitors signed in.")];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start" disabled=older
                on:click=move |_| older.set(true)>"Load earlier page"</Button>
            <MessageScroller start_at=MessageScrollStart::Message("topic".into()) follow=false class="h-44">
                <Show when=move || older.get()>
                    {history.into_iter().map(|(id, text)| view! {
                        <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                    }).collect_view()}
                </Show>
                <MessageScrollItem id="topic"><Bubble>"The walking tour begins at the west hall."</Bubble></MessageScrollItem>
                <MessageScrollItem id="guide"><Bubble>"The guide will meet you by the desk."</Bubble></MessageScrollItem>
                <MessageScrollItem id="route"><Bubble>"We’ll stop at the studio and the courtyard."</Bubble></MessageScrollItem>
                <MessageScrollItem id="finish"><Bubble>"The tour ends at the museum shop."</Bubble></MessageScrollItem>
            </MessageScroller>
        </div>
    }
}
// </scroller-prepended-history>

// <scroller-animated-entry>
fn scroller_animated_entry() -> impl IntoView {
    let added = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-2">
            <style>"@keyframes kiln-message-enter { from { opacity: 0; transform: translateY(0.35rem); } to { opacity: 1; transform: translateY(0); } } @media (prefers-reduced-motion: no-preference) { .kiln-message-enter { animation: kiln-message-enter 260ms ease-out both; } }"</style>
            <Button variant=Variant::Outline size=Size::Sm class="justify-self-start"
                on:click=move |_| added.update(|value| *value = !*value)>
                {move || if added.get() { "Reset reply" } else { "Animate reply" }}
            </Button>
            <MessageScroller class="h-36">
                <MessageScrollItem id="invitation"><Bubble>"Can you join the review at 2 pm?"</Bubble></MessageScrollItem>
                <Show when=move || added.get()>
                    <MessageScrollItem id="animated-reply" class="kiln-message-enter"><Bubble variant=BubbleVariant::Outgoing>"I’ll be there."</Bubble></MessageScrollItem>
                </Show>
            </MessageScroller>
        </div>
    }
}
// </scroller-animated-entry>

// <scroller-message-jumps>
fn scroller_message_jumps() -> impl IntoView {
    let controller = MessageScrollController::new();
    let rows = [("departure", "Depart the station at 9 am."), ("connection", "Change trains at Fulton."), ("break", "Meet by the café during the break."), ("arrival", "Arrive at the venue by noon."), ("return", "The return train leaves at 5 pm.")];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.focus_message("departure"); }>"Departure"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.focus_message("arrival"); }>"Venue arrival"</Button>
            </div>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top class="h-36">
                {rows.into_iter().map(|(id, text)| view! {
                    <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                }).collect_view()}
            </MessageScroller>
        </div>
    }
}
// </scroller-message-jumps>

// <scroller-visible-message>
fn scroller_visible_message() -> impl IntoView {
    let controller = MessageScrollController::new();
    let rows = [("Welcome", "The registration desk is open."), ("Schedule", "Pick up the printed schedule."), ("Studio", "Go upstairs to the recording studio."), ("Lunch", "Lunch is served on the terrace."), ("Closing", "The event ends in the main hall."), ("Exit", "Use the south doors to leave.")];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex items-center justify-between gap-2">
                <p class="text-sm" aria-live="polite">{move || format!("First visible: {}", controller.first_visible().get().unwrap_or_default())}</p>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { controller.focus_message("Studio"); }>"Skip to Studio"</Button>
            </div>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top class="h-36">
                {rows.into_iter().map(|(id, text)| view! {
                    <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                }).collect_view()}
            </MessageScroller>
        </div>
    }
}
// </scroller-visible-message>

// <scroller-scroll-edges>
fn scroller_scroll_edges() -> impl IntoView {
    let controller = MessageScrollController::new();
    let rows = [("intro", "The issue was reported this morning."), ("inspect", "The team checked the cable connections."), ("replace", "The damaged cable was replaced."), ("test", "Playback passed the settings check."), ("ready", "The room is ready again.")];
    view! {
        <div class="grid w-full max-w-md gap-2">
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || controller.at_start().get())
                on:click=move |_| controller.jump_to_start()>"First message"</Button>
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || controller.at_latest().get())
                    on:click=move |_| controller.jump_to_latest()>"Latest message"</Button>
                <span class="text-xs text-muted-foreground" aria-live="polite">{move || match (controller.at_start().get(), controller.at_latest().get()) {
                    (true, true) => "Whole thread visible",
                    (true, false) => "At the start",
                    (false, true) => "At the latest message",
                    (false, false) => "Reading history",
                }}</span>
            </div>
            <MessageScroller controller=controller start_at=MessageScrollStart::Top class="h-36">
                {rows.into_iter().map(|(id, text)| view! {
                    <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                }).collect_view()}
            </MessageScroller>
        </div>
    }
}
// </scroller-scroll-edges>

// <streaming-conversation>
// <hero>
fn example() -> impl IntoView {
    let controller = MessageScrollController::new();
    let archive = RwSignal::new(false);
    let older = RwSignal::new(false);
    let reply = RwSignal::new(0usize);
    let conversation = Signal::derive(move || if archive.get() { "archive".to_string() } else { "planning".to_string() });
    let current = [
        ("plan", "We’ll review the afternoon sessions first."),
        ("travel", "Three participants will arrive by train around noon."),
        ("room", "Room 204 is booked until 4 pm."),
        ("access", "Check that the ground-floor entrance is unlocked before we start."),
        ("recording", "We can share a written summary afterward."),
        ("break", "Let’s leave ten minutes between sessions."),
        ("confirm", "Please send an updated copy of the schedule."),
    ];
    let saved = [
        ("start", "The March workshop is complete."),
        ("photos", "The photographer has sent the approved images."),
        ("survey", "We received 17 survey responses."),
        ("close", "The final notes are in the shared folder."),
    ];
    let history = [
        ("older-a", "Planning began on Tuesday."),
        ("older-b", "We received a list of room options."),
        ("older-c", "I’ll post the proposed schedule next."),
    ];
    let text = ["", "I’m updating the schedule.", "I’m updating the schedule. The room is confirmed for 2 pm, and I’ll send the revised copy this afternoon."];
    view! {
        <div class="grid w-full max-w-lg gap-2">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| {
                    archive.update(|archived| *archived = !*archived);
                }>
                    {move || if archive.get() { "Open current thread" } else { "Open saved thread" }}
                </Button>
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || archive.get() || older.get()) on:click=move |_| older.set(true)>
                    "Load older messages"
                </Button>
                <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || archive.get() || reply.get() >= 2) on:click=move |_| reply.update(|part| *part += 1)>
                    "Stream next part"
                </Button>
            </div>
            <MessageScroller controller=controller conversation=conversation>
                <Show when=move || !archive.get() && older.get()>
                    {history.into_iter().map(|(id, text)| view! {
                        <MessageScrollItem id=id><Bubble>{text}</Bubble></MessageScrollItem>
                    }).collect_view()}
                </Show>
                <For
                    each=move || if archive.get() { saved.to_vec() } else { current.to_vec() }
                    key=|(id, _)| *id
                    children=|(id, line)| view! {
                        <MessageScrollItem id=id><Bubble>{line}</Bubble></MessageScrollItem>
                    }
                />
            <Show when=move || !archive.get() && reply.get() != 0>
                    <MessageScrollItem id="reply">
                        <Message align=MessageAlign::End>
                            <MessageContent>
                                <Bubble variant=BubbleVariant::Outgoing>{move || text[reply.get().min(2)]}</Bubble>
                            </MessageContent>
                        </Message>
                    </MessageScrollItem>
                </Show>
            </MessageScroller>
            <div class="flex flex-wrap items-center gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| {
                    controller.focus_message(if archive.get_untracked() { "start" } else { "plan" });
                }>"Jump to first topic"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| controller.jump_to_latest()>"Latest"</Button>
                <span class="text-xs text-muted-foreground">
                    {move || if controller.at_latest().get() { "At latest" } else { "Reading history" }}
                </span>
            </div>
        </div>
    }
}
// </hero>
// </streaming-conversation>
