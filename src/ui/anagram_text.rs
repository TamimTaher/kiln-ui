//! One set of letters that rearranges itself into each anagram in turn.
//! The letters of the first word are the only ones there are: a timer
//! picks the next word, each letter is matched to a slot in it, and a CSS
//! transition slides it there by whole character widths, which is why the
//! face is monospace. With reduced motion the letters change places at once.

use super::text_fx::every;
use leptos::prelude::*;

/// Where each of `letters` goes to spell `word`: letter `k` moves to slot
/// `out[k]`. Letters are matched ignoring case, each to the first free
/// slot that wants it; any the word has no place for take the slots left.
pub fn arrange(letters: &[char], word: &str) -> Vec<usize> {
    let target: Vec<char> = word.chars().collect();
    let mut taken = vec![false; letters.len().max(target.len())];
    let matched: Vec<Option<usize>> = letters
        .iter()
        .map(|letter| {
            let slot = target.iter().enumerate().position(|(slot, ch)| !taken[slot] && ch.eq_ignore_ascii_case(letter))?;
            taken[slot] = true;
            Some(slot)
        })
        .collect();
    let mut free = (0..taken.len()).filter(|&slot| !taken[slot]).collect::<Vec<_>>().into_iter();
    matched.into_iter().map(|slot| slot.or_else(|| free.next()).unwrap_or(0)).collect()
}

#[component]
pub fn AnagramText(
    /// Anagrams of one another, shown in turn from the first.
    words: Vec<&'static str>,
    /// How long each word stays, in milliseconds.
    #[prop(default = 2600)]
    duration: u32,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let home: Vec<char> = words.first().map(|word| word.chars().collect()).unwrap_or_default();
    let count = words.len().max(1);
    let turn = RwSignal::new(0_usize);
    every(duration, move || turn.update(|turn| *turn += 1));
    let spoken = words.join(", ");
    let letters = home.clone();
    let slots = Memo::new(move |_| arrange(&letters, words.get(turn.get() % count).copied().unwrap_or_default()));
    view! {
        <span class=format!("font-mono {class}") data-slot="anagram-text">
            <span class="sr-only">{spoken}</span>
            <span aria-hidden="true" class="inline-flex whitespace-pre" dir="ltr">
                {home
                    .into_iter()
                    .enumerate()
                    .map(|(k, letter)| view! {
                        <span
                            class="inline-block w-[1ch] text-center transition-[translate] duration-700 ease-[cubic-bezier(0.5,0,0.2,1)] motion-reduce:transition-none"
                            style=move || format!("translate:calc({} * 1ch) 0;transition-delay:{}ms", slots.with(|slots| slots[k] as i32 - k as i32), k * 35)
                        >
                            {letter.to_string()}
                        </span>
                    })
                    .collect_view()}
            </span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::arrange;

    #[test]
    fn every_letter_finds_a_slot() {
        let letters: Vec<char> = "listen".chars().collect();
        assert_eq!(arrange(&letters, "silent"), [2, 1, 0, 5, 3, 4]);
        assert_eq!(arrange(&letters, "listen"), [0, 1, 2, 3, 4, 5]);
        // Not an anagram: the letters without a match share what's left.
        let mut odd = arrange(&letters, "lisbon");
        odd.sort();
        assert_eq!(odd, [0, 1, 2, 3, 4, 5]);
    }
}
