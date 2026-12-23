//! A sentence that plays its own edit. The two versions are compared word
//! by word (longest common subsequence); shared words stay, removed ones
//! are struck through and close up, added ones open in on a mark that
//! fades. With reduced motion only the new sentence shows.

use super::text_fx::{entrance, Trigger};
use leptos::prelude::*;

const STYLE: &str = "@keyframes diff-text-out{0%,45%{max-width:24em;opacity:1}100%{max-width:0;opacity:0}}\
@keyframes diff-text-in{0%,45%{max-width:0;opacity:0}100%{max-width:24em;opacity:1}}\
@keyframes diff-text-mark{to{background-color:transparent}}\
[data-slot=diff-text] :is(del,ins){display:inline-block;overflow:hidden;vertical-align:bottom;white-space:pre;text-decoration:none;--at:calc(var(--i) * var(--diff-text-stagger,250ms))}\
[data-slot=diff-text] del{color:var(--destructive);text-decoration:line-through;animation:diff-text-out var(--diff-text-duration,1200ms) ease-in-out var(--at) both}\
[data-slot=diff-text] ins{background-color:color-mix(in oklab,var(--success) 30%,transparent);border-radius:.2em;animation:diff-text-in var(--diff-text-duration,1200ms) ease-in-out var(--at) both,diff-text-mark 600ms ease-out calc(var(--at) + var(--diff-text-duration,1200ms)) forwards}\
[data-slot=diff-text][data-view=out] :is(del,ins){animation-play-state:paused}\
@media (prefers-reduced-motion:reduce){[data-slot=diff-text] del{display:none}[data-slot=diff-text] ins{animation:none;background:none}}";

/// What happened to a word between the two versions.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Edit {
    Keep,
    Remove,
    Add,
}

/// The words of `from` and `to` in reading order, each marked kept, removed
/// or added. A replaced word comes out as its removal, then its addition.
pub fn diff(from: &str, to: &str) -> Vec<(Edit, String)> {
    let (a, b): (Vec<&str>, Vec<&str>) = (from.split_whitespace().collect(), to.split_whitespace().collect());
    // shared[i][j]: how many words a[i..] and b[j..] have in common, in order.
    let mut shared = vec![vec![0_usize; b.len() + 1]; a.len() + 1];
    for i in (0..a.len()).rev() {
        for j in (0..b.len()).rev() {
            shared[i][j] = if a[i] == b[j] { shared[i + 1][j + 1] + 1 } else { shared[i + 1][j].max(shared[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < a.len() || j < b.len() {
        if i < a.len() && j < b.len() && a[i] == b[j] {
            out.push((Edit::Keep, a[i].to_string()));
            (i, j) = (i + 1, j + 1);
        } else if i < a.len() && (j == b.len() || shared[i + 1][j] >= shared[i][j + 1]) {
            out.push((Edit::Remove, a[i].to_string()));
            i += 1;
        } else {
            out.push((Edit::Add, b[j].to_string()));
            j += 1;
        }
    }
    out
}

#[component]
pub fn DiffText(
    /// The sentence before the edit.
    #[prop(into)]
    from: String,
    /// The sentence after it.
    #[prop(into)]
    to: String,
    /// How long one word takes to leave or arrive, in milliseconds (1200).
    #[prop(optional, into)]
    duration: Option<u32>,
    /// The time between one change and the next, in milliseconds (250).
    #[prop(optional, into)]
    stagger: Option<u32>,
    #[prop(default = Trigger::View)] trigger: Trigger,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let (root, view) = entrance(trigger);
    let vars = [duration.map(|d| format!("--diff-text-duration:{d}ms")), stagger.map(|s| format!("--diff-text-stagger:{s}ms"))].into_iter().flatten().collect::<Vec<_>>().join(";");
    // Changes are numbered, so each waits for the one before it.
    let mut change = 0;
    let words = diff(&from, &to)
        .into_iter()
        .map(|(edit, word)| {
            // A word keeps its space, so a removed one takes it along.
            let word = format!("{word} ");
            if edit == Edit::Keep {
                return word.into_any();
            }
            let style = format!("--i:{change}");
            change += 1;
            if edit == Edit::Remove { view! { <del style=style>{word}</del> }.into_any() } else { view! { <ins style=style>{word}</ins> }.into_any() }
        })
        .collect_view();
    view! {
        <span class=class data-slot="diff-text" data-view=view node_ref=root style=vars>
            <style>{STYLE}</style>
            <span class="sr-only">{to}</span>
            <span aria-hidden="true">{words}</span>
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::{diff, Edit::*};

    #[test]
    fn shared_words_stay_and_changes_are_marked() {
        let got = diff("the quick brown fox", "the slow brown fox jumps");
        let want = [(Keep, "the"), (Remove, "quick"), (Add, "slow"), (Keep, "brown"), (Keep, "fox"), (Add, "jumps")];
        assert_eq!(got, want.map(|(edit, word)| (edit, word.to_string())));
        assert!(diff("", "").is_empty());
    }
}
