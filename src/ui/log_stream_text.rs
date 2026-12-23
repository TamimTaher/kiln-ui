//! A window onto a running log. A timer appends the next line at the
//! bottom, stamped with the clock, and drops the oldest; the window is as
//! tall as its rows, with lines stacked from the bottom and a fade at the
//! top, and each new line slides up into place. A line's first word, if
//! it is a level, picks its color. The stream pauses under the pointer.
//! With reduced motion it shows one screenful and doesn't stream.

use super::text_fx::{every, reduced_motion};
use leptos::prelude::*;
use web_sys::js_sys::Date;

const STYLE: &str = "@keyframes log-stream-text{from{opacity:0;translate:0 1lh}}";

/// The color for a line's level, read from its first word.
pub fn level_class(line: &str) -> &'static str {
    match line.split_whitespace().next().unwrap_or_default().to_ascii_uppercase().as_str() {
        "ERROR" | "FATAL" => "text-destructive",
        "WARN" | "WARNING" => "text-warning-foreground",
        "DEBUG" | "TRACE" => "text-muted-foreground",
        _ => "",
    }
}

/// The clock, as HH:MM:SS.
fn stamp() -> String {
    let now = Date::new_0();
    format!("{:02}:{:02}:{:02}", now.get_hours(), now.get_minutes(), now.get_seconds())
}

#[component]
pub fn LogStreamText(
    /// The log lines, streamed in order and then again from the first.
    lines: Vec<&'static str>,
    /// How many lines the window shows.
    #[prop(default = 6)]
    rows: usize,
    /// The time between one line and the next, in milliseconds.
    #[prop(default = 900)]
    interval: u32,
    /// Whether each line starts with the time it arrived.
    #[prop(default = true)]
    timestamps: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let total = lines.len().max(1);
    let line = move |index: usize| lines.get(index % total).copied().unwrap_or_default();
    // What the window holds: each line's number in the stream, and when it arrived.
    let still = reduced_motion();
    let first = if still { rows.min(total) } else { 1 };
    let shown = RwSignal::new((0..first).map(|index| (index, stamp())).collect::<Vec<_>>());
    let paused = RwSignal::new(false);
    if !still {
        every(interval, move || {
            if paused.get_untracked() {
                return;
            }
            shown.update(|shown| {
                let next = shown.last().map_or(0, |last| last.0 + 1);
                shown.push((next, stamp()));
                if shown.len() > rows {
                    shown.remove(0);
                }
            });
        });
    }
    view! {
        <span
            aria-label="Log"
            aria-live="off"
            class=format!("flex flex-col justify-end overflow-hidden rounded-lg border border-border bg-card px-3 py-2 text-start font-mono text-xs leading-relaxed text-card-foreground [mask-image:linear-gradient(transparent,#000_2lh)] {class}")
            data-slot="log-stream-text"
            role="log"
            style=format!("height:calc({rows}lh + 1rem)")
            on:pointerenter=move |_| paused.set(true)
            on:pointerleave=move |_| paused.set(false)
        >
            <style>{STYLE}</style>
            <For
                each=move || shown.get()
                key=|entry| entry.0
                children=move |(index, time)| {
                    let text = line(index);
                    view! {
                        <span class="block shrink-0 truncate motion-safe:animate-[log-stream-text_300ms_ease-out]">
                            {timestamps.then(|| view! { <span class="text-muted-foreground">{time} " "</span> })}
                            <span class=level_class(text)>{text}</span>
                        </span>
                    }
                }
            />
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::level_class;

    #[test]
    fn a_level_at_the_start_picks_the_color() {
        assert_eq!(level_class("ERROR disk full"), "text-destructive");
        assert_eq!(level_class("warn  slow query"), "text-warning-foreground");
        assert_eq!(level_class("INFO started"), "");
        assert_eq!(level_class(""), "");
    }
}
