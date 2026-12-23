//! A line typed out a character at a time behind a caret. The untyped rest
//! keeps its place, invisible, so nothing re-wraps as the words arrive. A
//! timer adds the characters once the line is in view. With reduced motion
//! the line is simply there.

use super::text_fx::{every, in_view, reduced_motion, Trigger};
use leptos::html::Span;
use leptos::prelude::*;

const STYLE: &str = "@keyframes typing-text-caret{50%{opacity:0}}";

#[component]
pub fn TypingText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The time per character, in milliseconds.
    #[prop(default = 55)]
    speed: u32,
    /// The wait before the first character, in milliseconds.
    #[prop(optional)]
    delay: u32,
    /// Whether the caret shows.
    #[prop(default = true)]
    cursor: bool,
    #[prop(default = Trigger::View)] trigger: Trigger,
    /// Called once the last character is typed.
    #[prop(optional, into)]
    on_complete: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let root = NodeRef::<Span>::new();
    let seen = in_view(root, trigger == Trigger::Mount);
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    // Steps taken: the first few wait out the delay, the rest are characters.
    let wait = (delay / speed.max(1)) as usize;
    let step = RwSignal::new(0_usize);
    let typed = Memo::new(move |_| step.get().saturating_sub(wait).min(total));
    Effect::new(move |_| {
        if !seen.get() {
            return;
        }
        if reduced_motion() {
            step.set(wait + total);
            return;
        }
        every(speed, move || step.update(|step| *step = (*step + 1).min(wait + total)));
    });
    Effect::new(move |_| {
        if let (true, Some(on_complete)) = (typed.get() == total, on_complete) {
            on_complete.run(());
        }
    });
    let (done, rest) = (chars.clone(), chars);
    view! {
        <span class=class data-slot="typing-text" node_ref=root>
            <style>{STYLE}</style>
            <span class="sr-only">{text}</span>
            <span aria-hidden="true">
                <span>{move || done.iter().take(typed.get()).collect::<String>()}</span>
                // Two pixels wide, with its margins taking them back: it never pushes the text.
                {cursor.then(|| view! {
                    <span
                        class="-mx-px inline-block h-[1.05em] w-0.5 translate-y-[0.16em] bg-current motion-safe:data-[resting]:animate-[typing-text-caret_1s_steps(1)_infinite]"
                        data-resting=move || (typed.get() == 0 || typed.get() == total).then_some("")
                        data-slot="typing-text-caret"
                    ></span>
                })}
                <span class="invisible">{move || rest.iter().skip(typed.get()).collect::<String>()}</span>
            </span>
        </span>
    }
}
