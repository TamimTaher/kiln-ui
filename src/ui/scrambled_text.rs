//! Text that scrambles where the pointer passes. Moving over the line
//! marks the letters within reach with a time to stay scrambled until; a
//! timer redraws the marked ones as random symbols and puts each back once
//! its time is up, stopping when none are left. Nothing happens with
//! reduced motion.

use super::text_fx::{chars_of, every, for_each_char, parts, random_char, reduced_motion};
use leptos::prelude::*;
use web_sys::js_sys::Date;

#[component]
pub fn ScrambledText(
    /// The text.
    #[prop(into)]
    text: String,
    /// How far from the pointer letters scramble, in pixels.
    #[prop(default = 70.0)]
    radius: f64,
    /// How long a letter stays scrambled once the pointer has passed, in milliseconds.
    #[prop(default = 450)]
    duration: u32,
    /// The characters letters scramble into.
    #[prop(default = "!@#$%&*+=?<>/[]{}".to_string(), into)]
    pool: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<leptos::html::Span>::new();
    let busy = RwSignal::new(false);
    let pool = StoredValue::new(pool);
    let still = reduced_motion();
    let mark = move |ev: web_sys::PointerEvent| {
        let Some(root) = root.get_untracked() else { return };
        if still {
            return;
        }
        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
        let until = (Date::now() + f64::from(duration)).to_string();
        for_each_char(&root, |letter| {
            let rect = letter.get_bounding_client_rect();
            if (rect.left() + rect.width() / 2.0 - x).hypot(rect.top() + rect.height() / 2.0 - y) < radius {
                let _ = letter.set_attribute("data-until", &until);
                busy.set(true);
            }
        });
    };
    Effect::new(move |_| {
        if !busy.get() {
            return;
        }
        every(55, move || {
            let Some(root) = root.get_untracked() else { return };
            let left = std::cell::Cell::new(0);
            for_each_char(&root, |letter| {
                let Some(until) = letter.get_attribute("data-until").and_then(|until| until.parse::<f64>().ok()) else { return };
                if Date::now() < until {
                    letter.set_text_content(Some(&pool.with_value(|pool| random_char(pool)).to_string()));
                    left.set(left.get() + 1);
                } else {
                    letter.set_text_content(letter.get_attribute("data-char").as_deref());
                    let _ = letter.remove_attribute("data-until");
                }
            });
            if left.get() == 0 {
                busy.set(false);
            }
        });
    });
    view! {
        <span class=class data-slot="scrambled-text" node_ref=root on:pointermove=mark>
            <span class="sr-only">{text.clone()}</span>
            <span aria-hidden="true">
                {parts(&text)
                    .into_iter()
                    .map(|part| match part.word {
                        None => part.text.into_any(),
                        Some(_) => view! {
                            <span class="inline-block whitespace-nowrap">
                                {chars_of(&part.text).into_iter().map(|ch| {
                                    let original = ch.clone();
                                    view! { <span data-char=original>{ch}</span> }
                                }).collect_view()}
                            </span>
                        }
                        .into_any(),
                    })
                    .collect_view()}
            </span>
        </span>
    }
}
