//! A line of flickering ones and zeros that resolves into the text from
//! its start. A timer redraws the bits and locks in the characters once
//! the text is in view. With reduced motion the text is simply there.

use super::text_fx::{in_view, random_char, steps, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

#[component]
pub fn BinaryText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The time between redraws, in milliseconds.
    #[prop(default = 45)]
    speed: u32,
    /// How many redraws each character takes to lock in.
    #[prop(default = 2)]
    hold: usize,
    /// How many redraws pass before the first character locks in.
    #[prop(default = 12)]
    lead: usize,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let chars: Vec<char> = text.chars().collect();
    let hold = hold.max(1);
    let step = steps(seen, RwSignal::new(0), speed, lead + chars.len() * hold);
    let locked = move || step.get().saturating_sub(lead) / hold;
    let (head, tail) = (chars.clone(), chars);
    view! {
        <span class=class data-slot="binary-text" node_ref=root>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true" class="tabular-nums">
                <span>{move || head.iter().take(locked()).collect::<String>()}</span>
                <span class="opacity-60">
                    {move || tail.iter().skip(locked()).map(|ch| if ch.is_whitespace() { *ch } else { random_char("01") }).collect::<String>()}
                </span>
            </span>
        </span>
    }
}
