//! Level-driven visuals for voice interfaces.

use leptos::prelude::*;
use std::f32::consts::TAU;
use std::fmt::Write;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_RING: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum VoiceState {
    #[default]
    Idle,
    Listening,
    Speaking,
    Processing,
}

impl VoiceState {
    pub const fn key(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Listening => "listening",
            Self::Speaking => "speaking",
            Self::Processing => "processing",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "Idle",
            Self::Listening => "Listening",
            Self::Speaking => "Speaking",
            Self::Processing => "Processing",
        }
    }

    fn activity(self, level: f32) -> f32 {
        match self {
            Self::Listening | Self::Speaking => finite_clamped(level, 0.0, 1.0),
            Self::Processing => 0.16,
            Self::Idle => 0.0,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum VoiceGlowPlacement {
    #[default]
    Composer,
    Pill,
    Mobile,
}

impl VoiceGlowPlacement {
    fn key(self) -> &'static str {
        match self {
            Self::Composer => "composer",
            Self::Pill => "pill",
            Self::Mobile => "mobile",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum VoiceRingVariant {
    #[default]
    Spectrum,
    Mono,
}

impl VoiceRingVariant {
    fn key(self) -> &'static str {
        match self {
            Self::Spectrum => "spectrum",
            Self::Mono => "mono",
        }
    }
}

fn finite_clamped(value: f32, min: f32, max: f32) -> f32 {
    if value.is_finite() { value.clamp(min, max) } else { 0.0 }
}

/// Wraps a voice interface with a decorative glow along its lower edge.
#[component]
pub fn VoiceGlow(
    /// A caller-provided audio level from 0 to 1.
    #[prop(default = Signal::stored(0.0), into)] level: Signal<f32>,
    #[prop(default = Signal::stored(VoiceState::Idle), into)] state: Signal<VoiceState>,
    #[prop(default = Signal::stored(VoiceGlowPlacement::Composer), into)] placement: Signal<VoiceGlowPlacement>,
    /// Holds the processing sweep in place. Level changes still update the glow.
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let visual = Memo::new(move |_| {
        let state = state.get();
        let activity = state.activity(level.get());
        let opacity = if state == VoiceState::Idle { 0.0 } else { 0.20 + 0.78 * activity };
        format!("--voice-rise:{:.3};--voice-spread:{:.3};--voice-opacity:{opacity:.3}",
            0.24 + activity * 0.76, 0.64 + activity * 0.58)
    });
    view! {
        <div data-slot="voice-glow" data-state=move || state.get().key()
            data-placement=move || placement.get().key() data-paused=move || paused.get().then_some("")
            class=class>
            <div class="voice-glow__effect" aria-hidden="true" style=move || visual.get()>
                <span class="voice-glow__sweep"><span class="voice-glow__light"></span></span>
            </div>
            <div class="voice-glow__content">{children()}</div>
        </div>
    }
}

fn ring_path(radius: f32, wave: f32, phase: f32, flatten: f32, tilt: f32) -> String {
    const STEPS: usize = 72;
    let mut path = String::with_capacity(960);
    let (tilt_sin, tilt_cos) = tilt.sin_cos();
    for step in 0..STEPS {
        let angle = step as f32 * TAU / STEPS as f32;
        let (sin, cos) = angle.sin_cos();
        let distance = radius + wave * ((angle * 3.0 + phase).sin() + 0.34 * (angle * 5.0 - phase).cos());
        let x = cos * distance;
        let y = sin * distance * flatten;
        let command = if step == 0 { 'M' } else { 'L' };
        let _ = write!(path, "{command}{:.1},{:.1}",
            120.0 + x * tilt_cos - y * tilt_sin, 120.0 + x * tilt_sin + y * tilt_cos);
    }
    path.push('Z');
    path
}

/// An audio indicator with a spectrum ribbon or two monochrome loops.
#[component]
pub fn VoiceRing(
    /// A caller-provided audio level from 0 to 1.
    #[prop(default = Signal::stored(0.0), into)] level: Signal<f32>,
    #[prop(default = Signal::stored(VoiceState::Idle), into)] state: Signal<VoiceState>,
    #[prop(default = Signal::stored(VoiceRingVariant::Spectrum), into)] variant: Signal<VoiceRingVariant>,
    /// Optional pan from −1 (left) to 1 (right).
    #[prop(default = Signal::stored(0.0), into)] direction: Signal<f32>,
    #[prop(default = Signal::stored(false), into)] paused: Signal<bool>,
    /// A description when this visual conveys information on its own.
    #[prop(optional, into)] label: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let gradient_id = format!("voice-ring-gradient-{}", NEXT_RING.fetch_add(1, Ordering::Relaxed));
    let gradient = format!("url(#{gradient_id})");
    let activity = Memo::new(move |_| state.get().activity(level.get()));
    let paths = Memo::new(move |_| {
        let active = activity.get();
        let phase = if state.get() == VoiceState::Speaking { 1.1 } else { 0.0 };
        match variant.get() {
            VoiceRingVariant::Spectrum => [
                ring_path(77.0, 1.8 + active * 11.0, phase, 1.0, 0.0),
                ring_path(84.0, 1.8 + active * 12.0, phase + 0.23, 1.0, 0.0),
                ring_path(91.0, 1.5 + active * 12.0, phase + 0.44, 1.0, 0.0),
            ],
            VoiceRingVariant::Mono => [
                ring_path(87.0, active * 5.0, phase, 0.23 + active * 0.55, -0.24 - active * 0.65),
                ring_path(87.0, active * 5.0, phase + 0.7, 0.23 + active * 0.55, 0.24 + active * 0.65),
                String::new(),
            ],
        }
    });
    let decorative = label.is_none();
    view! {
        <div data-slot="voice-ring" data-state=move || state.get().key()
            data-variant=move || variant.get().key() data-paused=move || paused.get().then_some("")
            aria-hidden=decorative.then_some("true") aria-label=label role=(!decorative).then_some("img") class=class>
            <svg class="voice-ring__body" viewBox="0 0 240 240" aria-hidden="true"
                style:--voice-pan=move || format!("{:.2}%", finite_clamped(direction.get(), -1.0, 1.0) * activity.get() * 12.0)>
                <defs>
                    <linearGradient id=gradient_id gradientUnits="userSpaceOnUse" x1="32" y1="30" x2="195" y2="218">
                        {[(0.0, "#fcb987"), (0.33, "#f17cb6"), (0.68, "#947af7"), (1.0, "#5ddfcd")]
                            .into_iter().map(|(offset, color)| view! { <stop offset=offset stop-color=color /> })
                            .collect_view()}
                    </linearGradient>
                </defs>
                <g class="voice-ring__rotor" fill="none" stroke=gradient stroke-linejoin="round">
                    <path class="voice-ring__halo" stroke-width="14" d=move || paths.with(|p| p[1].clone()) />
                    <path class="voice-ring__inner" stroke-width="1.6" d=move || paths.with(|p| p[0].clone()) />
                    <path class="voice-ring__main" stroke-width="4.2" d=move || paths.with(|p| p[1].clone()) />
                    <path class="voice-ring__outer" stroke-width="1.6" d=move || paths.with(|p| p[2].clone()) />
                </g>
            </svg>
        </div>
    }
}
