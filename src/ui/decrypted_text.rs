//! Text that starts as changing symbols and settles on its letters, in
//! reading order, backward or in no order. A timer redraws the symbols and
//! settles one character per tick once the text is in view; with `hover`
//! it plays again whenever the pointer enters. With reduced motion the
//! text is simply there.

use super::text_fx::{in_view, random_below, random_char, steps, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

/// Redraws before the first character settles.
const LEAD: usize = 8;

/// Which characters settle first.
#[derive(Clone, Copy, PartialEq, Default)]
pub enum DecryptOrder {
    #[default]
    Start,
    End,
    Random,
}

#[component]
pub fn DecryptedText(
    /// The text.
    #[prop(into)]
    text: String,
    #[prop(optional)] order: DecryptOrder,
    /// The time between redraws, one character settling on each, in milliseconds.
    #[prop(default = 40)]
    speed: u32,
    /// The characters the ciphertext is drawn from.
    #[prop(default = "!<>-_\\/[]{}=+*^?#%&".to_string(), into)]
    pool: String,
    /// Plays again each time the pointer enters.
    #[prop(optional)]
    hover: bool,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    // Each character's turn to settle.
    let mut turns: Vec<usize> = (0..total).collect();
    match order {
        DecryptOrder::Start => {}
        DecryptOrder::End => turns.reverse(),
        DecryptOrder::Random => (1..total).rev().for_each(|last| turns.swap(last, random_below(last + 1))),
    }
    let again = RwSignal::new(0);
    let step = steps(seen, again, speed, LEAD + total);
    view! {
        <span class=class data-slot="decrypted-text" node_ref=root on:pointerenter=move |_| if hover { again.update(|again| *again += 1) }>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                {move || {
                    let settled = step.get().saturating_sub(LEAD);
                    chars.iter().zip(&turns).map(|(ch, turn)| if *turn < settled || ch.is_whitespace() { *ch } else { random_char(&pool) }).collect::<String>()
                }}
            </span>
        </span>
    }
}
