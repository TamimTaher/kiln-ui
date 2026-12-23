//! A number that counts to its value through every number on the way,
//! racing off and slowing into it like a ticker. A timer moves the count on
//! every 30 ms; each step's number comes from how far along the count is,
//! eased out, written with Intl.NumberFormat in tabular figures so the
//! digits never jostle. A new value counts on from wherever the number is.
//! Screen readers read the value, never the count; with reduced motion the
//! value shows at once.

use super::text_fx::{in_view, reduced_motion, write_number, Trigger};
use leptos::html::Span;
use leptos::prelude::*;
use std::time::Duration;

/// The time between one number and the next, in milliseconds.
const TICK: u32 = 30;

/// Where a count is at `step` of `steps`: eased out, so it races off and
/// slows into the value, the last digits ticking over one by one.
pub fn count_at(from: f64, to: f64, step: f64, steps: f64) -> f64 {
    let t = (step / steps).min(1.0);
    let eased = if t >= 1.0 { 1.0 } else { 1.0 - 2f64.powf(-10.0 * t) };
    from + (to - from) * eased
}

#[component]
pub fn CountingNumber(
    /// The number. Each new value counts on from wherever the number is.
    #[prop(into)]
    value: Signal<f64>,
    /// How many digits after the decimal point, always shown.
    #[prop(optional)]
    decimals: u32,
    /// How long a count takes from start to finish, in milliseconds.
    #[prop(default = 2000)]
    duration: u32,
    /// Where the first count starts.
    #[prop(optional)]
    from: f64,
    /// Thousands separators (12,480).
    #[prop(optional)]
    grouping: bool,
    /// The locale the number is written in.
    #[prop(default = "en-US".to_string(), into)]
    locale: String,
    /// At least this many digits before the decimal point (05).
    #[prop(default = 1)]
    pad: u32,
    /// When the count starts: on mount, or once it scrolls into view.
    #[prop(default = Trigger::Mount)]
    trigger: Trigger,
    /// Called each time a count reaches its value.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let steps = (f64::from(duration) / f64::from(TICK)).round().max(1.0);
    // The count under way: where it started, how far along, where it's going.
    let count = RwSignal::new((from, 0.0_f64, value.get_untracked()));
    let shown = move || count.with(|&(from, step, to)| count_at(from, to, step, steps));
    let timer = StoredValue::new(None::<IntervalHandle>);
    let stop = move || {
        if let Some(handle) = timer.try_update_value(Option::take).flatten() {
            handle.clear();
        }
    };
    // One step at a time; with reduced motion, straight to the value.
    let tick = move || {
        let reduced = reduced_motion();
        count.update(|count| count.1 = if reduced { steps } else { (count.1 + 1.0).min(steps) });
        if count.with_untracked(|count| count.1 >= steps) {
            stop();
            if let Some(on_complete) = on_complete {
                on_complete.run(());
            }
        }
    };
    Effect::new(move |_| {
        // A new value: count on to it from the number showing now.
        let to = value.get();
        let (from, step, old) = count.get_untracked();
        if old != to {
            count.set((count_at(from, old, step, steps), 0.0, to));
        }
        if seen.get() && count.with_untracked(|count| count.1 < steps) && timer.with_value(Option::is_none) {
            timer.set_value(set_interval_with_handle(tick, Duration::from_millis(u64::from(TICK))).ok());
        }
    });
    on_cleanup(stop);
    let written = move |number: f64| write_number(number, decimals, grouping, &locale, pad);
    let (value_text, count_text) = (written.clone(), written);
    view! {
        <span class=format!("tabular-nums {class}") data-slot="counting-number" node_ref=root>
            <span class="sr-only">{move || value_text(value.get())}</span>
            <span aria-hidden="true">{move || count_text(shown())}</span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::count_at;

    #[test]
    fn a_count_starts_at_from_and_lands_on_the_value() {
        assert_eq!(count_at(10.0, 110.0, 0.0, 50.0), 10.0);
        assert_eq!(count_at(10.0, 110.0, 50.0, 50.0), 110.0);
        // Eased out: most of the way there by a third of the time.
        assert!(count_at(0.0, 100.0, 17.0, 50.0) > 85.0);
    }
}
