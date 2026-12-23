//! Marks every match of one or more search terms inside a string, to show
//! why a result matched. (Named apart from `highlight.rs`, the code lexer.)

use super::class::merge;
use leptos::prelude::*;

/// A run of the text, and whether it's a match.
#[derive(Clone, PartialEq, Debug)]
pub struct Chunk {
    pub text: String,
    pub matched: bool,
}

/// `text` cut into runs, each match of any term its own run. At each place
/// the first term that matches wins, as in a regex alternation.
///
/// ponytail: case folding is ASCII only, so `ignore_case` leaves accented
/// capitals as they are; switch to a Unicode fold if that matters.
pub fn chunks(text: &str, terms: &[String], ignore_case: bool) -> Vec<Chunk> {
    let terms: Vec<&String> = terms.iter().filter(|t| !t.is_empty()).collect();
    if terms.is_empty() {
        return vec![Chunk { text: text.to_string(), matched: false }];
    }
    let fold = |s: &str| if ignore_case { s.to_ascii_lowercase() } else { s.to_string() };
    let hay = fold(text);
    let needles: Vec<String> = terms.iter().map(|t| fold(t)).collect();
    let mut out: Vec<Chunk> = Vec::new();
    let (mut i, mut plain_from) = (0, 0);
    while i < text.len() {
        if let Some(n) = needles.iter().find(|n| hay[i..].starts_with(n.as_str())) {
            if plain_from < i {
                out.push(Chunk { text: text[plain_from..i].to_string(), matched: false });
            }
            out.push(Chunk { text: text[i..i + n.len()].to_string(), matched: true });
            i += n.len();
            plain_from = i;
        } else {
            i += text[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    if plain_from < text.len() {
        out.push(Chunk { text: text[plain_from..].to_string(), matched: false });
    }
    out
}

/// The search terms: one string, or several.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Query(pub Vec<String>);

impl From<&str> for Query {
    fn from(term: &str) -> Self {
        Query(vec![term.to_string()])
    }
}

impl From<String> for Query {
    fn from(term: String) -> Self {
        Query(vec![term])
    }
}

impl<const N: usize> From<[&str; N]> for Query {
    fn from(terms: [&str; N]) -> Self {
        Query(terms.iter().map(|t| t.to_string()).collect())
    }
}

/// `text`, with each match of `query` in a `mark`. A screen reader reads
/// the text whole; the mark is visual.
#[component]
pub fn Highlight(
    /// The word or words to mark.
    #[prop(into)]
    query: Query,
    /// The text to show.
    #[prop(into)]
    text: String,
    /// Matches regardless of letter case.
    #[prop(optional)]
    ignore_case: bool,
    /// Classes for each mark, which replace its look.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let mark = merge("box-decoration-clone rounded-[8px] bg-primary/20 px-1 text-primary", &class);
    chunks(&text, &query.0, ignore_case)
        .into_iter()
        .map(|chunk| {
            if chunk.matched {
                view! { <mark class=mark.clone() data-slot="highlight">{chunk.text}</mark> }.into_any()
            } else {
                view! { <span>{chunk.text}</span> }.into_any()
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_every_term_and_keeps_the_rest() {
        let got = chunks("Spot cleaner spot", &["spot".to_string()], true);
        assert_eq!(got.iter().map(|c| (c.text.as_str(), c.matched)).collect::<Vec<_>>(), vec![("Spot", true), (" cleaner ", false), ("spot", true)]);
        assert_eq!(chunks("abc", &[], false), vec![Chunk { text: "abc".into(), matched: false }]);
    }
}
