//! Assistant activity and avatar examples for the existing Kiln galleries.

use crate::site::Gallery;
use crate::ui::assistant_indicators::{BotAvatar, BotShape, BotState, ThinkingOrb, ThinkingState};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::select::Select;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "assistant-indicators",
    title: "Assistant Indicators",
    summary: "Show assistant activity and identity with state-driven artwork.",
    examples: &[
        ("thinking-orb-states", "Thinking Orb", "Conversation", "Choose an assistant activity and compare the inline and avatar sizes."),
        ("bot-avatar-states", "Bot Avatar", "Interactive", "Choose a bot shape and preview its idle, working, and sleeping expressions."),
    ],
    source: include_str!("assistant_indicators.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "thinking-orb-states" => thinking_orb().into_any(),
        "bot-avatar-states" => bot_avatar().into_any(),
        _ => ().into_any(),
    }
}

// <thinking-orb-states>
fn thinking_orb() -> impl IntoView {
    let state = RwSignal::new(ThinkingState::Working);
    let paused = RwSignal::new(true);
    let options = ThinkingState::ALL.into_iter().enumerate().map(|(index, item)| {
        view! { <option value=index>{item.label()}</option> }
    }).collect_view();
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <div class="flex min-h-32 flex-wrap items-center justify-center gap-x-5 gap-y-2 rounded-xl border bg-muted/35 p-4">
                <ThinkingOrb state=state paused=paused />
                <div class="flex items-center gap-1.5 rounded-full border bg-background px-2.5 py-1 text-sm">
                    <ThinkingOrb state=state paused=paused size=20 />
                    <span>{move || state.get().label()}</span>
                </div>
            </div>
            <div class="flex flex-wrap items-end gap-2">
                <div class="grid flex-1 gap-1.5 text-sm font-medium">
                    <span>"Activity"</span>
                    <Select label="Activity" class="min-w-32 bg-background"
                        on_change=move |value: String| {
                            if let Some(choice) = value.parse::<usize>().ok().and_then(|n| ThinkingState::ALL.get(n)) {
                                state.set(*choice);
                            }
                        }>{options}</Select>
                </div>
                <Button size=Size::Md variant=Variant::Outline on:click=move |_| paused.update(|value| *value = !*value)>
                    {move || if paused.get() { "Play motion" } else { "Pause motion" }}
                </Button>
            </div>
        </div>
    }
}
// </thinking-orb-states>

// <bot-avatar-states>
fn bot_avatar() -> impl IntoView {
    let shape = RwSignal::new(BotShape::Clover);
    let state = RwSignal::new(BotState::Idle);
    let paused = RwSignal::new(true);
    let shapes = BotShape::ALL.into_iter().enumerate().map(|(index, item)| {
        view! { <option value=index>{item.label()}</option> }
    }).collect_view();
    let states = BotState::ALL.into_iter().enumerate().map(|(index, item)| {
        view! { <option value=index>{item.label()}</option> }
    }).collect_view();
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <div class="flex min-h-32 items-center justify-center rounded-xl border bg-muted/35 p-3">
                <BotAvatar shape=shape state=state paused=paused size=112 mouth=true />
            </div>
            <div class="flex flex-wrap items-end gap-2">
                <div class="grid flex-1 gap-1.5 text-sm font-medium">
                    <span>"Shape"</span>
                    <Select label="Shape" class="min-w-24 bg-background"
                        on_change=move |value: String| {
                            if let Some(choice) = value.parse::<usize>().ok().and_then(|n| BotShape::ALL.get(n)) {
                                shape.set(*choice);
                            }
                        }>{shapes}</Select>
                </div>
                <div class="grid flex-1 gap-1.5 text-sm font-medium">
                    <span>"Activity"</span>
                    <Select label="Activity" class="min-w-24 bg-background"
                        on_change=move |value: String| {
                            if let Some(choice) = value.parse::<usize>().ok().and_then(|n| BotState::ALL.get(n)) {
                                state.set(*choice);
                            }
                        }>{states}</Select>
                </div>
                <Button variant=Variant::Outline on:click=move |_| paused.update(|value| *value = !*value)>
                    {move || if paused.get() { "Play motion" } else { "Pause motion" }}
                </Button>
            </div>
        </div>
    }
}
// </bot-avatar-states>
