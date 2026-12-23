//! Voice indicator examples for the AI Elements gallery.

use crate::site::Gallery;
use crate::ui::select::Select;
use crate::ui::voice_indicators::{VoiceGlow, VoiceGlowPlacement, VoiceRing, VoiceRingVariant, VoiceState};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "voice-indicators",
    title: "Voice Indicators",
    summary: "Level-driven effects for voice interfaces.",
    examples: &[
        ("ai-voice-glow", "Voice Glow", "Voice", "Try a level-driven glow on a composer, a compact pill, or a mobile surface."),
        ("ai-voice-ring", "Voice Ring", "Voice", "Bend a spectrum ribbon or open a pair of monochrome loops with a sample level and direction."),
    ],
    source: include_str!("voice_indicators.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "ai-voice-glow" => glow().into_any(),
        "ai-voice-ring" => ring().into_any(),
        _ => ().into_any(),
    }
}

// <voice-demo-range>
#[component]
fn VoiceDemoRange(label: &'static str, value: RwSignal<i16>, min: i16, max: i16) -> impl IntoView {
    view! {
        <label class="grid min-w-0 gap-1 text-sm">
            <span class="flex items-center justify-between gap-2">
                {label}<span class="text-xs tabular-nums text-muted-foreground" aria-hidden="true">{value}</span>
            </span>
            <input class="w-full accent-primary" type="range" min=min max=max prop:value=value
                on:input=move |event| {
                    if let Ok(next) = event_target_value(&event).parse::<i16>() {
                        value.set(next);
                    }
                } />
        </label>
    }
}
// </voice-demo-range>

// <voice-demo-state>
#[component]
fn VoiceDemoState(state: RwSignal<VoiceState>) -> impl IntoView {
    view! {
        <div class="grid min-w-0 gap-1 text-sm">
            <span>"Voice state"</span>
            <Select label="Voice state" class="w-full min-w-0 bg-background"
                value=Signal::derive(move || state.get().key().to_owned())
                on_change=move |value: String| state.set(match value.as_str() {
                    "idle" => VoiceState::Idle,
                    "speaking" => VoiceState::Speaking,
                    "processing" => VoiceState::Processing,
                    _ => VoiceState::Listening,
                })>
                <option value="listening">"Listening"</option>
                <option value="speaking">"Speaking"</option>
                <option value="processing">"Processing"</option>
                <option value="idle">"Idle"</option>
            </Select>
        </div>
    }
}
// </voice-demo-state>

// <voice-demo-pause>
#[component]
fn VoiceDemoPause(paused: RwSignal<bool>) -> impl IntoView {
    view! {
        <label class="flex w-fit items-center gap-2 text-sm">
            <input class="accent-primary" type="checkbox" prop:checked=paused
                on:change=move |event| paused.set(event_target_checked(&event)) />
            "Pause animation"
        </label>
    }
}
// </voice-demo-pause>

// <ai-voice-glow>
// Include demo: voice-demo-range
// Include demo: voice-demo-state
// Include demo: voice-demo-pause
fn glow() -> impl IntoView {
    let sample = RwSignal::new(60i16);
    let state = RwSignal::new(VoiceState::Listening);
    let placement = RwSignal::new(VoiceGlowPlacement::Composer);
    let paused = RwSignal::new(false);
    let level = Signal::derive(move || f32::from(sample.get()) / 100.0);
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <div class="grid min-h-56 place-items-center rounded-xl border border-border bg-muted/30 p-4">
                <div class=move || match placement.get() {
                    VoiceGlowPlacement::Composer => "w-full max-w-72 rounded-xl",
                    VoiceGlowPlacement::Pill => "w-full max-w-40 rounded-full",
                    VoiceGlowPlacement::Mobile => "w-full max-w-36 rounded-[1.5rem]",
                }>
                    <VoiceGlow level=level state=state placement=placement paused=paused
                        class="w-full rounded-[inherit] border border-border bg-card">
                        <div class=move || match placement.get() {
                            VoiceGlowPlacement::Composer => "flex h-24 items-center justify-center gap-2 p-3 text-sm font-medium",
                            VoiceGlowPlacement::Pill => "flex h-10 items-center justify-center gap-2 px-4 text-sm font-medium",
                            VoiceGlowPlacement::Mobile => "flex h-44 items-center justify-center gap-2 p-3 text-sm font-medium",
                        }>
                            <span class="size-1.5 rounded-full bg-primary" aria-hidden="true"></span>
                            <span role="status">{move || state.get().label()}</span>
                        </div>
                    </VoiceGlow>
                </div>
            </div>
            <div class="grid grid-cols-2 gap-3">
                <VoiceDemoState state=state />
                <div class="grid min-w-0 gap-1 text-sm">
                    <span>"Placement"</span>
                    <Select label="Placement" class="w-full min-w-0 bg-background"
                        on_change=move |value: String| placement.set(match value.as_str() {
                            "pill" => VoiceGlowPlacement::Pill,
                            "mobile" => VoiceGlowPlacement::Mobile,
                            _ => VoiceGlowPlacement::Composer,
                        })>
                        <option value="composer">"Composer"</option>
                        <option value="pill">"Compact pill"</option>
                        <option value="mobile">"Mobile"</option>
                    </Select>
                </div>
            </div>
            <VoiceDemoRange label="Sample level" value=sample min=0 max=100 />
            <VoiceDemoPause paused=paused />
        </div>
    }
}
// </ai-voice-glow>

// <ai-voice-ring>
// Include demo: voice-demo-range
// Include demo: voice-demo-state
// Include demo: voice-demo-pause
fn ring() -> impl IntoView {
    let sample = RwSignal::new(55i16);
    let pan = RwSignal::new(0i16);
    let state = RwSignal::new(VoiceState::Listening);
    let variant = RwSignal::new(VoiceRingVariant::Spectrum);
    let paused = RwSignal::new(false);
    let level = Signal::derive(move || f32::from(sample.get()) / 100.0);
    let direction = Signal::derive(move || f32::from(pan.get()) / 100.0);
    view! {
        <div class="grid w-full max-w-sm gap-4">
            <div class="grid min-h-56 place-items-center rounded-xl border border-border bg-muted/30 p-4">
                <div class="grid w-full max-w-44 justify-items-center gap-2">
                    <VoiceRing level=level direction=direction state=state variant=variant paused=paused class="w-full" />
                    <span role="status" class="text-sm font-medium">{move || state.get().label()}</span>
                </div>
            </div>
            <div class="grid grid-cols-2 gap-3">
                <VoiceDemoState state=state />
                <div class="grid min-w-0 gap-1 text-sm">
                    <span>"Appearance"</span>
                    <Select label="Appearance" class="w-full min-w-0 bg-background"
                        on_change=move |value: String| variant.set(if value == "mono" {
                            VoiceRingVariant::Mono
                        } else {
                            VoiceRingVariant::Spectrum
                        })>
                        <option value="spectrum">"Spectrum"</option>
                        <option value="mono">"Mono"</option>
                    </Select>
                </div>
                <VoiceDemoRange label="Sample level" value=sample min=0 max=100 />
                <VoiceDemoRange label="Direction" value=pan min=-100 max=100 />
            </div>
            <VoiceDemoPause paused=paused />
        </div>
    }
}
// </ai-voice-ring>
