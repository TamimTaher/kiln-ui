use crate::site::Doc;
use crate::ui::search_highlight_text::SearchHighlightText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "search-highlight-text",
    group: "Interactive",
    title: "Search Highlight Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text that marks what you're searching for as you type, each match's highlight sweeping in.",
    intro: "Search Highlight Text pairs a text with a live query. As the query changes, every place a word of it occurs is marked, the mark drawn across the match from its start, and it can tell you how many it found. Use it under a search box for results, in a find-in-page panel, or over a list being filtered, so people see why each row is still there. It finds matches with the same helper as Highlight, which is the plain, unanimated version; for patterns instead of words, use Regex Text. Matching ignores case unless you say otherwise. With reduced motion the marks are simply there.",
    file: "src/ui/search_highlight_text.rs",
    source: include_str!("../ui/search_highlight_text.rs"),
    depends: &["highlight"],
    extra_files: &[("src/ui/text_highlight.rs", include_str!("../ui/text_highlight.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::search_highlight_text::SearchHighlightText;

let query = RwSignal::new(String::new());
view! { <p><SearchHighlightText query=query text=\"Find the needle in this haystack.\" /></p> }",
    a11y: "The text stays real, in order, and each match is a `<mark>` element. It doesn't announce the count itself: put the number `on_matches` gives you in a polite status if people should hear it, as the demo does.",
    keys: &[],
    demos: &[
        ("case", "Case and Color", "Several words in the query are each marked. `ignore_case` false matches capitals exactly, and `highlight_color` sets the marks' color."),
    ],
    demo_source: include_str!("search_highlight_text.rs"),
    render,
    api: &[
        (
            "SearchHighlightText",
            &[
                ("text", "String", "required", "The text."),
                ("query", "Signal<String>", "required", "What to look for. Each word of it is marked wherever it occurs."),
                ("ignore_case", "bool", "true", "Whether capitals and small letters match each other."),
                ("highlight_color", "Option<String>", "primary at 25%", "The marks' color, any CSS color."),
                ("on_matches", "Option<Callback<usize>>", "None", "Called with the number of matches each time it changes."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, case);

// <hero>
fn hero() -> impl IntoView {
    let query = RwSignal::new("light".to_string());
    let found = RwSignal::new(0);
    view! {
        <div class="flex w-full max-w-md flex-col gap-3">
            <div class="flex items-center gap-3">
                <input
                    aria-label="Search the text"
                    class="h-9 min-w-0 flex-1 rounded-md border border-border bg-background px-3 text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
                    placeholder="Search"
                    prop:value=move || query.get()
                    type="search"
                    on:input=move |ev| query.set(event_target_value(&ev))
                />
                <p class="shrink-0 text-sm tabular-nums text-muted-foreground" role="status">{move || format!("{} found", found.get())}</p>
            </div>
            <p class="leading-relaxed">
                <SearchHighlightText
                    query=query
                    text="Highlights should be light on the eye: a light wash of color behind the word, never a spotlight that blinds the reader to the sentence around it."
                    on_matches=move |count| found.set(count)
                />
            </p>
        </div>
    }
}
// </hero>

// <case>
fn case() -> impl IntoView {
    view! {
        <p class="max-w-md leading-relaxed">
            <SearchHighlightText
                highlight_color="color-mix(in oklab, var(--warning) 40%, transparent)"
                ignore_case=false
                query="Rust rust"
                text="Rust is a language; rust is what happens to iron. Only the capital one compiles."
            />
        </p>
    }
}
// </case>
