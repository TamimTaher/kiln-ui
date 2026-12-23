//! A live clock set as text. A timer reads the browser's clock four times
//! a second and the text changes only when the time does. It shows the
//! visitor's zone, or any other given as hours from UTC.

use super::text_fx::every;
use leptos::prelude::*;
use web_sys::js_sys::Date;

const STYLE: &str = "@keyframes clock-text{50%{opacity:.2}}";

/// A time of day written out: `13:05:09`, or `1:05:09 PM` on a 12-hour face.
pub fn clock(hours: u32, minutes: u32, seconds: Option<u32>, hour12: bool) -> String {
    let mut text = if hour12 { format!("{}:{minutes:02}", (hours + 11) % 12 + 1) } else { format!("{hours:02}:{minutes:02}") };
    if let Some(seconds) = seconds {
        text.push_str(&format!(":{seconds:02}"));
    }
    if hour12 {
        text.push_str(if hours < 12 { " AM" } else { " PM" });
    }
    text
}

#[component]
pub fn ClockText(
    /// Whether the seconds show.
    #[prop(default = true)]
    seconds: bool,
    /// A 12-hour face with AM and PM.
    #[prop(optional)]
    hour12: bool,
    /// The zone to show, in hours from UTC. The visitor's own zone by default.
    #[prop(optional, into)]
    utc_offset: Option<f64>,
    /// Blinks the colons once a second.
    #[prop(optional)]
    blink: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let read = move || match utc_offset {
        // A zone's wall clock is UTC's, read from a moment shifted by its offset.
        Some(offset) => {
            let there = Date::new(&(Date::now() + offset * 3_600_000.0).into());
            (there.get_utc_hours(), there.get_utc_minutes(), there.get_utc_seconds())
        }
        None => {
            let here = Date::new_0();
            (here.get_hours(), here.get_minutes(), here.get_seconds())
        }
    };
    let now = RwSignal::new(read());
    every(250, move || {
        let time = read();
        if now.get_untracked() != time {
            now.set(time);
        }
    });
    view! {
        <time
            class=format!("tabular-nums {class}")
            data-slot="clock-text"
            datetime=move || {
                let (hours, minutes, seconds) = now.get();
                format!("{hours:02}:{minutes:02}:{seconds:02}")
            }
        >
            <style>{STYLE}</style>
            {move || {
                let (hours, minutes, secs) = now.get();
                let text = clock(hours, minutes, seconds.then_some(secs), hour12);
                // The colons are their own elements, so they can blink.
                let mut pieces = text.split(':').map(str::to_string);
                let first = pieces.next().unwrap_or_default();
                let rest = pieces
                    .map(|piece| view! {
                        <span class=if blink { "motion-safe:animate-[clock-text_1s_steps(1)_infinite]" } else { "" }>":"</span>
                        {piece}
                    })
                    .collect_view();
                (first, rest)
            }}
        </time>
    }
}

#[cfg(test)]
mod tests {
    use super::clock;

    #[test]
    fn both_faces_are_written() {
        assert_eq!(clock(13, 5, Some(9), false), "13:05:09");
        assert_eq!(clock(13, 5, None, true), "1:05 PM");
        assert_eq!(clock(0, 0, Some(0), true), "12:00:00 AM");
        assert_eq!(clock(12, 30, None, true), "12:30 PM");
    }
}
