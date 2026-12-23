//! A bar that fills from the value you pass, for work with a known end: an
//! upload, an import, the third of five setup steps.

use super::class::merge;
use std::time::Duration;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone)]
struct Ctx {
    shown: Signal<Option<f64>>,
    label_id: String,
    has_label: RwSignal<bool>,
}

fn text(percent: Option<f64>) -> String {
    percent.map_or_else(String::new, |p| format!("{}%", p.round()))
}

/// The bar, with a label and the percent above it when you add them as
/// children. `value` runs from `min` to `max`; `None` fills the bar and pulses,
/// for work whose amount isn't known yet.
#[component]
pub fn Progress(
    #[prop(optional, into)] value: MaybeProp<f64>,
    #[prop(default = 0.0)] min: f64,
    #[prop(default = 100.0)] max: f64,
    /// Eases the fill and counts the visible percentage to each new value.
    #[prop(optional)] animated: bool,
    /// Names the bar when there's no `ProgressLabel`.
    #[prop(optional, into)]
    aria_label: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let value = Signal::derive(move || value.get().map(|v| v.clamp(min, max)));
    let percent = Signal::derive(move || value.get().map(|v| (v - min) / (max - min) * 100.0));
    let shown = if animated {
        let displayed = RwSignal::new(percent.get_untracked().map(|_| 0.0));
        let timer = StoredValue::new(None::<IntervalHandle>);
        let stop = move || {
            if let Some(handle) = timer.try_update_value(Option::take).flatten() { handle.clear(); }
        };
        Effect::new(move |_| {
            let target = percent.get();
            stop();
            let Some(to) = target else { displayed.set(None); return };
            let reduced = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|query| query.matches());
            let from = displayed.get_untracked().unwrap_or(to);
            if reduced || from == to { displayed.set(Some(to)); return; }
            let start = web_sys::js_sys::Date::now();
            let tick = move || {
                let phase = ((web_sys::js_sys::Date::now() - start) / 480.0).clamp(0.0, 1.0);
                displayed.set(Some(from + (to - from) * (1.0 - (1.0 - phase).powi(4))));
                if phase == 1.0 { stop(); }
            };
            timer.set_value(set_interval_with_handle(tick, Duration::from_millis(16)).ok());
        });
        on_cleanup(stop);
        displayed.into()
    } else { percent };
    let ctx = Ctx { shown, label_id: format!("progress-label-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)), has_label: RwSignal::new(false) };
    provide_context(ctx.clone());
    let labelled_by = move || ctx.has_label.get().then(|| ctx.label_id.clone());
    let indeterminate = move || value.get().is_none().then_some("");
    view! {
        <div
            role="progressbar"
            aria-valuemin=min
            aria-valuemax=max
            aria-valuenow=move || value.get()
            aria-valuetext=move || percent.get().map(|p| format!("{}%", p.round()))
            aria-label=aria_label
            aria-labelledby=labelled_by
            data-slot="progress"
            data-indeterminate=indeterminate
            class=merge("flex flex-wrap gap-3", &class)
        >
            {children.map(|children| children())}
            <div data-slot="progress-track" class="relative flex h-1 w-full items-center overflow-x-hidden rounded-full bg-muted">
                // The pulse is a fade, not movement, and the only thing that
                // tells this state from a full bar, so it runs under reduced
                // motion too.
                <div
                    data-slot="progress-indicator"
                    data-indeterminate=indeterminate
                    class=if animated {
                        "h-full bg-primary motion-safe:transition-[width] motion-safe:duration-[480ms] motion-safe:ease-[cubic-bezier(.15,.55,.3,1)] data-indeterminate:w-full data-indeterminate:animate-pulse"
                    } else { "h-full bg-primary transition-all data-indeterminate:w-full data-indeterminate:animate-pulse" }
                    style:width=move || percent.get().map(|p| format!("{p}%"))
                ></div>
            </div>
        </div>
    }
}

/// A caption, which also names the bar for screen readers.
#[component]
pub fn ProgressLabel(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let has_label = ctx.has_label;
    has_label.set(true);
    on_cleanup(move || has_label.set(false));
    view! {
        <span id=ctx.label_id data-slot="progress-label" class=merge("text-sm font-medium", &class)>
            {children()}
        </span>
    }
}

/// The percent at the end of the row. Screen readers skip it, since the bar
/// already says the same.
#[component]
pub fn ProgressValue(#[prop(optional, into)] class: String) -> impl IntoView {
    let percent = expect_context::<Ctx>().shown;
    view! {
        <span aria-hidden="true" data-slot="progress-value" class=merge("ms-auto text-sm tabular-nums text-muted-foreground", &class)>
            {move || text(percent.get())}
        </span>
    }
}
