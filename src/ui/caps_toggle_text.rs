//! A line that cycles through lowercase, capitals and title case, each
//! change sweeping through it letter by letter. A timer walks the line.
//! With reduced motion the whole line changes at once.

use super::text_fx::{every, reduced_motion};
use leptos::prelude::*;

/// A way of capitalizing a line.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Caps {
    Lower,
    Upper,
    Title,
}

const ORDER: [Caps; 3] = [Caps::Lower, Caps::Upper, Caps::Title];

/// `text` written in `caps`, a character for a character.
///
/// ponytail: one character in, one out, so a letter whose capital is two
/// letters (ß) stays as it is.
pub fn in_caps(text: &str, caps: Caps) -> Vec<char> {
    let mut starts_word = true;
    text.chars()
        .map(|ch| {
            let upper = caps == Caps::Upper || (caps == Caps::Title && starts_word);
            starts_word = !ch.is_alphanumeric();
            let mut cased = if upper { ch.to_uppercase().collect::<Vec<_>>() } else { ch.to_lowercase().collect() };
            if cased.len() == 1 { cased.remove(0) } else { ch }
        })
        .collect()
}

#[component]
pub fn CapsToggleText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The time per letter, in milliseconds.
    #[prop(default = 55)]
    speed: u32,
    /// How long each form rests, in milliseconds.
    #[prop(default = 1400)]
    hold: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let length = text.chars().count();
    let hold = hold / speed.max(1);
    let whole = reduced_motion();
    // Which form it is in, how many letters have changed to the next, ticks left to wait.
    let state = RwSignal::new((0_usize, 0_usize, hold));
    every(speed, move || {
        state.update(|(form, changed, wait)| {
            if *wait > 0 {
                *wait -= 1;
            } else if *changed < length {
                *changed = if whole { length } else { *changed + 1 };
            } else {
                (*form, *changed, *wait) = (*form + 1, 0, hold);
            }
        })
    });
    let spoken = text.clone();
    view! {
        <span class=class data-slot="caps-toggle-text">
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true">
                {move || state.with(|&(form, changed, _)| {
                    let (now, next) = (in_caps(&text, ORDER[form % 3]), in_caps(&text, ORDER[(form + 1) % 3]));
                    next.iter().take(changed).chain(now.iter().skip(changed)).collect::<String>()
                })}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::{in_caps, Caps};

    #[test]
    fn each_form_is_written_letter_for_letter() {
        let written = |caps| in_caps("hello big-world", caps).into_iter().collect::<String>();
        assert_eq!(written(Caps::Upper), "HELLO BIG-WORLD");
        assert_eq!(written(Caps::Title), "Hello Big-World");
        assert_eq!(in_caps("Straße", Caps::Upper).into_iter().collect::<String>(), "STRAßE");
    }
}
