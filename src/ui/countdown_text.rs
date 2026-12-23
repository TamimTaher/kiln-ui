//! Time left, counted down in text to a moment: so many seconds from mount,
//! or a timestamp. A timer compares the clock with that moment, so the
//! count is right even after the tab has slept. At zero it calls back and
//! can swap itself for a word.

use super::text_fx::every;
use leptos::prelude::*;
use web_sys::js_sys::Date;

/// Seconds left, written as compactly as they allow: `04:05`, then
/// `03:04:05` from an hour, then `2d 03:04:05` from a day.
pub fn left(seconds: u64) -> String {
    let (days, hours, minutes, seconds) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60, seconds % 60);
    match (days, hours) {
        (0, 0) => format!("{minutes:02}:{seconds:02}"),
        (0, _) => format!("{hours:02}:{minutes:02}:{seconds:02}"),
        _ => format!("{days}d {hours:02}:{minutes:02}:{seconds:02}"),
    }
}

#[component]
pub fn CountdownText(
    /// How many seconds to count down, from when it mounts.
    #[prop(optional)]
    seconds: u32,
    /// A moment to count down to instead, in milliseconds since 1970.
    #[prop(optional, into)]
    until: Option<f64>,
    /// What to show at zero, in place of the zeros.
    #[prop(optional, into)]
    done_label: Option<String>,
    /// Called once when it reaches zero.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let end = until.unwrap_or_else(|| Date::now() + f64::from(seconds) * 1000.0);
    let read = move || ((end - Date::now()) / 1000.0).ceil().max(0.0) as u64;
    let remaining = RwSignal::new(read());
    every(250, move || {
        let now = read();
        if remaining.get_untracked() != now {
            remaining.set(now);
            if let (0, Some(on_complete)) = (now, on_complete) {
                on_complete.run(());
            }
        }
    });
    view! {
        <span aria-atomic="true" class=format!("tabular-nums {class}") data-done=move || (remaining.get() == 0).then_some("") data-slot="countdown-text" role="timer">
            {move || match (remaining.get(), done_label.clone()) {
                (0, Some(label)) => label,
                (seconds, _) => left(seconds),
            }}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::left;

    #[test]
    fn time_left_grows_fields_as_it_needs_them() {
        assert_eq!(left(0), "00:00");
        assert_eq!(left(245), "04:05");
        assert_eq!(left(3 * 3600 + 245), "03:04:05");
        assert_eq!(left(2 * 86_400 + 3 * 3600 + 245), "2d 03:04:05");
    }
}
