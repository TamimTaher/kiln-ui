//! Text that marks what is being searched for as the query changes. Each
//! word of the query is found wherever it occurs, with the same `chunks`
//! helper Highlight uses, and each match is a `<mark>` whose background
//! draws across it. With reduced motion the marks are simply there.

use super::text_highlight::chunks;
use leptos::prelude::*;

const STYLE: &str = "@keyframes search-highlight-text{from{background-size:0% 100%}}\
[data-slot=search-highlight-text] mark{color:inherit;border-radius:.2em;padding-inline:.08em;margin-inline:-.08em;--c:var(--search-highlight-text-color,color-mix(in oklab,var(--primary) 25%,transparent));background:linear-gradient(var(--c),var(--c)) 0 0/100% 100% no-repeat;animation:search-highlight-text 260ms ease-out both}\
[data-slot=search-highlight-text] mark:dir(rtl){background-position:100% 0}\
@media (prefers-reduced-motion:reduce){[data-slot=search-highlight-text] mark{animation:none}}";

#[component]
pub fn SearchHighlightText(
    /// The text.
    #[prop(into)]
    text: String,
    /// What to look for. Each word of it is marked wherever it occurs.
    #[prop(into)]
    query: Signal<String>,
    /// Whether capitals and small letters match each other.
    #[prop(default = true)]
    ignore_case: bool,
    /// The marks' color, any CSS color. The theme's primary at a quarter strength by default.
    #[prop(optional, into)]
    highlight_color: Option<String>,
    /// Called with the number of matches each time it changes.
    #[prop(optional, into)]
    on_matches: Option<Callback<usize>>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let found = Memo::new(move |_| {
        let terms: Vec<String> = query.with(|query| query.split_whitespace().map(String::from).collect());
        chunks(&text, &terms, ignore_case)
    });
    Effect::new(move |_| {
        let count = found.with(|chunks| chunks.iter().filter(|chunk| chunk.matched).count());
        if let Some(on_matches) = on_matches {
            on_matches.run(count);
        }
    });
    view! {
        <span class=class data-slot="search-highlight-text" style=highlight_color.map(|c| format!("--search-highlight-text-color:{c}"))>
            <style>{STYLE}</style>
            {move || {
                found
                    .get()
                    .into_iter()
                    .map(|chunk| if chunk.matched { view! { <mark>{chunk.text}</mark> }.into_any() } else { chunk.text.into_any() })
                    .collect_view()
            }}
        </span>
    }
}
