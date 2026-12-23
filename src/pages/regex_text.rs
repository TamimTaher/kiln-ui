use crate::site::Doc;
use crate::ui::regex_text::RegexText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "regex-text",
    group: "Decorative",
    title: "Regex Text",
    icon: crate::icons::NAV_PROSE,
    summary: "Text with every match of a regular expression marked, each mark drawing in after the last.",
    intro: "Regex Text takes a text and a pattern and shows what the pattern finds: every match gets a mark that draws across it, one after another in reading order. The pattern can be a signal, so the marks follow as someone types an expression. Use it to teach or test a regex, to pick the dates or the prices out of a paragraph, or to show what a filter will catch. To mark plain search words, use Highlight; for one phrase you choose yourself, Highlight Text. Matching is the browser's own RegExp, so the syntax is JavaScript's; a pattern that doesn't compile marks nothing. With reduced motion the marks are simply there.",
    file: "src/ui/regex_text.rs",
    source: include_str!("../ui/regex_text.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: "use crate::ui::regex_text::RegexText;

view! { <p><RegexText pattern=r\"\\d+\" text=\"Order 66 shipped in 3 boxes\" /></p> }",
    a11y: "The text stays real, in order, and each match is a `<mark>` element, which screen readers can announce as highlighted. The root carries `data-invalid` when the pattern doesn't compile, for you to style or explain.",
    keys: &[],
    demos: &[
        ("live", "A Live Pattern", "`pattern` takes a signal: the marks follow it as it changes. `flags` are RegExp flags, such as `i` to ignore case; matching is always global."),
    ],
    demo_source: include_str!("regex_text.rs"),
    render,
    api: &[
        (
            "RegexText",
            &[
                ("text", "String", "required", "The text."),
                ("pattern", "Signal<String>", "required", "The regular expression, in JavaScript syntax."),
                ("flags", "String", "\"\"", "RegExp flags, such as `i`. Matching is always global."),
                ("highlight_color", "Option<String>", "primary at 25%", "The marks' color, any CSS color."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
        (
            "byte_at",
            &[
                ("text, unit", "&str, usize", "required", "Converts a UTF-16 index, as JavaScript counts, to a byte index."),
            ],
        ),
    ],
};

demos!(hero, live);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <p class="max-w-md text-center text-lg leading-relaxed">
            <RegexText pattern=r"\$\d+(\.\d{2})?" text="The basic plan is $9, the team plan $29.50 a seat, and enterprise starts at $499." />
        </p>
    }
}
// </hero>

// <live>
fn live() -> impl IntoView {
    let pattern = RwSignal::new("[A-Z]\\w+".to_string());
    view! {
        <div class="flex w-full max-w-md flex-col gap-3">
            <input
                aria-label="Regular expression"
                class="h-9 rounded-md border border-border bg-background px-3 font-mono text-sm outline-none focus-visible:ring-2 focus-visible:ring-ring"
                prop:value=move || pattern.get()
                spellcheck="false"
                on:input=move |ev| pattern.set(event_target_value(&ev))
            />
            <p class="leading-relaxed">
                <RegexText pattern=pattern text="Ada Lovelace wrote to Charles Babbage in 1843, from London, about the Analytical Engine." />
            </p>
        </div>
    }
}
// </live>
