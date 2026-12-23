//! A ring that fills clockwise from the top as work gets done, small enough
//! for a button or a table cell, with the percent inside when you want it.

use super::class::merge;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Where the work stands. `CircularProgressView` shows its words for one of
/// them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProgressState {
    Loading,
    Complete,
    Indeterminate,
}

impl ProgressState {
    fn name(self) -> &'static str {
        match self {
            Self::Loading => "loading",
            Self::Complete => "complete",
            Self::Indeterminate => "indeterminate",
        }
    }
}

#[derive(Clone)]
struct Ctx {
    value: Signal<Option<f64>>,
    min: f64,
    max: f64,
    label_id: String,
    has_label: RwSignal<bool>,
}

impl Ctx {
    fn state(&self) -> ProgressState {
        match self.value.get() {
            None => ProgressState::Indeterminate,
            Some(v) if v >= self.max => ProgressState::Complete,
            Some(_) => ProgressState::Loading,
        }
    }

    /// The share of the range done, 0 to 100.
    fn percent(&self) -> Option<f64> {
        let (min, max) = (self.min, self.max);
        self.value.get().map(|v| (v - min) / (max - min) * 100.0)
    }

    fn text(&self) -> String {
        self.percent().map_or("loading...".into(), |p| format!("{}%", p.round()))
    }
}

/// The ring. Children, such as a label or the value, stack above it in a
/// column. `value` runs from `min` to `max`, and `None` or `indeterminate`
/// spins a short arc while the amount is unknown.
#[component]
pub fn CircularProgress(
    #[prop(optional, into)] value: MaybeProp<f64>,
    #[prop(optional, into)] indeterminate: Signal<bool>,
    #[prop(default = 0.0)] min: f64,
    #[prop(default = 100.0)] max: f64,
    /// The ring's width and height, in pixels.
    #[prop(default = 32.0)]
    size: f64,
    /// The stroke's width, in pixels.
    #[prop(default = 4.0)]
    thickness: f64,
    /// Names the ring, in place of its label or its value text.
    #[prop(optional, into)]
    aria_label: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    // Kept inside the range, so a stray 120 still draws a full ring.
    let value = Signal::derive(move || if indeterminate.get() { None } else { value.get().map(|v| v.clamp(min, max)) });
    let ctx = Ctx { value, min, max, label_id: format!("progress-label-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)), has_label: RwSignal::new(false) };
    provide_context(ctx.clone());
    let (c, r) = (size / 2.0, size / 2.0 - thickness / 2.0);
    let circumference = 2.0 * std::f64::consts::PI * r;
    let state = {
        let ctx = ctx.clone();
        move || ctx.state().name()
    };
    let svg_state = state.clone();
    let range_style = {
        let ctx = ctx.clone();
        move || match ctx.percent() {
            Some(p) => format!("stroke-dasharray:{circumference};stroke-dashoffset:{}", circumference * (100.0 - p) / 100.0),
            None => format!("stroke-dasharray:{} {circumference};stroke-dashoffset:0", circumference * 0.3),
        }
    };
    let name = {
        let ctx = ctx.clone();
        let aria_label = aria_label.clone();
        move || aria_label.clone().unwrap_or_else(|| ctx.text())
    };
    let labelled_by = {
        let ctx = ctx.clone();
        move || (aria_label.is_none() && ctx.has_label.get()).then(|| ctx.label_id.clone())
    };
    view! {
        <div
            data-slot="circular-progress"
            data-state=state
            class=merge("group/circular-progress relative inline-flex flex-col items-center justify-center", &class)
            style=format!("--size:{size}px;--thickness:{thickness}px")
        >
            {children.map(|children| children())}
            <svg
                role="progressbar"
                aria-valuemin=min
                aria-valuemax=max
                aria-valuenow=move || value.get()
                aria-label=name
                aria-labelledby=labelled_by
                data-state=svg_state
                width=size
                height=size
                data-slot="circular-progress-circle"
                class="pointer-events-none block overflow-visible motion-safe:group-data-[state=indeterminate]/circular-progress:animate-spin"
            >
                <circle data-slot="circular-progress-track" class="stroke-input" cx=c cy=c r=r fill="transparent" stroke-width=thickness />
                <circle
                    data-slot="circular-progress-range"
                    class="stroke-primary transition-[stroke-dashoffset] duration-300 ease-out [stroke-linecap:round] motion-reduce:transition-none"
                    cx=c
                    cy=c
                    r=r
                    fill="transparent"
                    stroke-width=thickness
                    transform=format!("rotate(-90 {c} {c})")
                    style=range_style
                />
            </svg>
        </div>
    }
}

/// The percent, centered in the ring and read out again when it changes.
/// Children replace it, to print a count instead.
#[component]
pub fn CircularProgressValue(#[prop(optional, into)] class: String, #[prop(optional)] children: Option<Children>) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <span
            data-slot="circular-progress-value"
            aria-live="polite"
            class=merge("pointer-events-none absolute bottom-0 flex size-(--size) items-center justify-center text-xs font-medium tabular-nums", &class)
        >
            {match children {
                Some(children) => children().into_any(),
                None => (move || ctx.text()).into_any(),
            }}
        </span>
    }
}

/// A caption above the ring, which also names it for screen readers.
#[component]
pub fn CircularProgressLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let has_label = ctx.has_label;
    has_label.set(true);
    on_cleanup(move || has_label.set(false));
    view! {
        <span id=ctx.label_id.clone() data-slot="circular-progress-label" class=merge("text-sm font-medium", &class)>
            {children()}
        </span>
    }
}

/// Words shown only while the ring is in `state`.
#[component]
pub fn CircularProgressView(state: ProgressState, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <span
            data-slot="circular-progress-view"
            data-state=state.name()
            hidden=move || ctx.state() != state
            class=merge("text-sm text-muted-foreground", &class)
        >
            {children()}
        </span>
    }
}
