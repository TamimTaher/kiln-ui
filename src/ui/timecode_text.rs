//! A position in time as a timecode, HH:MM:SS:FF: the seconds you give it,
//! or, with `running`, those seconds plus the time since it mounted, read
//! from the clock a frame at a time. With reduced motion a running code
//! updates once a second.

use super::text_fx::{every, reduced_motion};
use leptos::prelude::*;
use web_sys::js_sys::Date;

/// `seconds` as hours, minutes, seconds and frames at `fps` frames a second.
pub fn timecode(seconds: f64, fps: u32) -> String {
    let fps = u64::from(fps.max(1));
    let frames = (seconds.max(0.0) * fps as f64).floor() as u64;
    let whole = frames / fps;
    format!("{:02}:{:02}:{:02}:{:02}", whole / 3600, whole / 60 % 60, whole % 60, frames % fps)
}

#[component]
pub fn TimecodeText(
    /// The position, in seconds. With `running`, where it starts from.
    #[prop(optional, into)]
    seconds: Option<Signal<f64>>,
    /// How many frames make a second.
    #[prop(default = 24)]
    fps: u32,
    /// Runs on from `seconds` by itself.
    #[prop(optional)]
    running: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let elapsed = RwSignal::new(0.0);
    if running {
        let started = Date::now();
        let frame = if reduced_motion() { 1000 } else { 1000 / fps.clamp(1, 60) };
        every(frame, move || elapsed.set((Date::now() - started) / 1000.0));
    }
    view! {
        <time class=format!("font-mono tabular-nums {class}") data-slot="timecode-text">
            {move || timecode(seconds.map(|seconds| seconds.get()).unwrap_or(0.0) + elapsed.get(), fps)}
        </time>
    }
}

#[cfg(test)]
mod tests {
    use super::timecode;

    #[test]
    fn seconds_become_hours_minutes_seconds_and_frames() {
        assert_eq!(timecode(0.0, 30), "00:00:00:00");
        assert_eq!(timecode(3661.5, 24), "01:01:01:12");
        assert_eq!(timecode(59.99, 25), "00:00:59:24");
        assert_eq!(timecode(-4.0, 24), "00:00:00:00");
    }
}
