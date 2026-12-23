use crate::icons::{Icon, REFRESH};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::code_editor::*;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "code-editor",
    group: "Inputs",
    title: "Code Editor",
    icon: crate::icons::NAV_CODE,
    summary: "A text box that colors code as people type, with Tab indenting, line numbers and a copy button. No editor library.",
    intro: "A code editor is a window of code that people can type in, colored as they type, with an optional title and copy button above it. Reach for it when the code is meant to be changed: a snippet to tweak before copying, a config to fill in. Under the colors is a real `<textarea>`, so typing, selecting, undo and pasting are the browser's own. The colored copy of the text sits beneath it, drawn by a small built-in highlighter.",
    file: "src/ui/code_editor.rs",
    source: include_str!("../ui/code_editor.rs"),
    depends: &["clipboard"],
    extra_files: &[("src/ui/highlight.rs", include_str!("../ui/highlight.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r##"use crate::ui::code_editor::{
    CodeEditor, CodeEditorContent, CodeEditorCopyButton, CodeEditorDots,
    CodeEditorHeader, CodeEditorTitle,
};

view! {
    <CodeEditor default_value=r#"fn main() { println!("hi"); }"# language="rs">
        <CodeEditorHeader>
            <CodeEditorDots />
            <CodeEditorTitle>"main.rs"</CodeEditorTitle>
            <CodeEditorCopyButton />
        </CodeEditorHeader>
        <CodeEditorContent label="main.rs" />
    </CodeEditor>
}"##,
    a11y: "The text box is a real textarea named by `label`, Code unless you set it, so a screen reader reads and edits the code as plain text. The colored layer under it is hidden from assistive technology, line numbers included. Tab indents instead of leaving, and a hidden hint on the text box says how to get out: Escape, then Tab or Shift + Tab. With `read_only` set, Tab moves focus as usual and the hint goes. The copy button names itself, Copy to clipboard, and changes to Copied to clipboard after a copy.",
    keys: &[
        ("Tab", "Inserts spaces up to the next tab stop, or indents every line in the selection."),
        ("Shift + Tab", "Outdents the line the caret is on, or every line in the selection."),
        ("Enter", "Starts a new line at the same indentation, one step deeper after an opening bracket. Between a pair of brackets, the closing one moves to a line of its own."),
        ("Escape", "Lets the next Tab or Shift + Tab move focus out of the editor instead of indenting. Any other key typed in between sets Tab back to indenting."),
    ],
    demos: &[
        ("languages", "Languages", "One editor switches between five files, TSX, HTML, CSS, JSON and Python, with the buttons in its header. The demo holds each file's code in a signal and passes the current one as `value` with the matching `language`, so an edit survives a switch. The current button is marked with `aria-pressed`."),
        ("line_numbers", "Line numbers", "A longer file in an editor with a fixed height, so it scrolls. `line_numbers` adds a gutter as wide as the last line's number needs, and since CSS draws the numbers, they never get selected or copied with the code. Turn them on when someone will point at line 12, and leave them off on a five-line snippet."),
        ("wrap", "Wrap", "A Markdown changelog whose lines are whole sentences. With `wrap` and line numbers on, a long line folds onto several rows and keeps one number. Wrap prose, long strings and log output. Leave code unwrapped, where a statement broken across rows is easy to misread."),
        ("typing", "Typing", "The code types itself out at about 70 characters a second, then Replay runs it again. The editor is held and read-only: the demo grows `value` on a timer and never takes input, and with reduced motion turned on the whole file appears at once. Keep this for a landing page."),
        ("theme", "Theme", "Three color themes for one file: GitHub, the default, then Accent and Mono, built from the page's own tokens. Each is a class on `CodeEditor` that sets the `--th-*` color variables, so only the colors change. Use tokens like these when the code should match the site rather than look like an editor."),
    ],
    demo_source: include_str!("code_editor.rs"),
    render,
    api: &[
        (
            "CodeEditor",
            &[
                ("value", "Option<Signal<String>>", "None", "The code, when you hold it. Pair it with `on_change`."),
                ("default_value", "String", "\"\"", "The starting code, when the editor holds it."),
                ("on_change", "Option<Callback<String>>", "None", "Runs with the new code after every edit."),
                ("language", "Signal<String>", "\"rs\"", "`rs`, `tsx`, `ts`, `js`, `html`, `css`, `json`, `python`, `md`. Anything else is plain text."),
                ("class", "Signal<String>", "\"\"", "Classes for the outer box: a height such as `h-80`, a width, or a theme."),
            ],
        ),
        ("CodeEditorHeader", &[("children", "Children", "required", "Dots, a title, a copy button, or your own buttons.")]),
        ("CodeEditorDots", &[("(none)", "", "", "Takes no props. Three window dots.")]),
        ("CodeEditorTitle", &[("children", "Children", "required", "The file name or a short title.")]),
        ("CodeEditorCopyButton", &[("(none)", "", "", "Takes no props. Copies the current code.")]),
        (
            "CodeEditorContent",
            &[
                ("label", "Signal<String>", "\"Code\"", "Names the text box for screen readers."),
                ("line_numbers", "bool", "false", "A number before each line."),
                ("wrap", "bool", "false", "Fold long lines instead of scrolling sideways."),
                ("read_only", "bool", "false", "No typing. Tab moves focus as usual."),
                ("tab_size", "usize", "2", "Spaces per indent step."),
                ("name", "Option<String>", "None", "Submitted with a form under this name."),
            ],
        ),
    ],
};

demos!(hero, languages, line_numbers, wrap, typing, theme);

// <hero>
const COUNTER: &str = r#"use leptos::prelude::*;

#[component]
pub fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);
    view! {
        <button on:click=move |_| *set_count.write() += 1>
            "Count: " {count}
        </button>
    }
}"#;

fn hero() -> impl IntoView {
    view! {
        <CodeEditor class="max-w-xl" default_value=COUNTER language="rs">
            <CodeEditorHeader>
                <CodeEditorDots />
                <CodeEditorTitle>"counter.rs"</CodeEditorTitle>
                <CodeEditorCopyButton />
            </CodeEditorHeader>
            <CodeEditorContent label="counter.rs" />
        </CodeEditor>
    }
}
// </hero>

// <languages>
const FILES: [(&str, &str, &str); 5] = [
    ("TSX", "report.tsx", r#"export function Report({ rate }: { rate: number }) {
  return (
    <article className="card">
      <h2>Weekly report</h2>
      <p>Signups rose {rate}% this week.</p>
    </article>
  )
}"#),
    ("HTML", "card.html", r#"<article class="card">
  <h2>Weekly report</h2>
  <p>Signups rose <strong>12%</strong> this week.</p>
  <a href="/reports/42">Read the report</a>
</article>"#),
    ("CSS", "card.css", r#".card {
  display: grid;
  gap: 0.75rem;
  padding: 1.5rem;
  border-radius: 0.75rem;
}

.card:hover {
  box-shadow: 0 4px 12px rgb(0 0 0 / 0.08);
}"#),
    ("JSON", "package.json", r#"{
  "name": "weekly-report",
  "version": "1.4.0",
  "private": true,
  "scripts": {
    "build": "vite build",
    "test": "vitest"
  }
}"#),
    ("Python", "growth.py", r#"def growth(before: int, after: int) -> float:
    """Percent change from one week to the next."""
    if before == 0:
        return 0.0
    return (after - before) / before * 100

print(f"{growth(250, 280):.1f}%")"#),
];

fn languages() -> impl IntoView {
    let (current, set_current) = signal(0);
    let codes = RwSignal::new(FILES.map(|file| file.2.to_string()));
    let extension = |name: &str| name.rsplit('.').next().unwrap_or_default().to_string();
    view! {
        <CodeEditor
            class="max-w-xl"
            value=Signal::derive(move || codes.with(|codes| codes[current.get()].clone()))
            on_change=move |code: String| codes.update(|codes| codes[current.get_untracked()] = code)
            language=Signal::derive(move || extension(FILES[current.get()].1))
        >
            <CodeEditorHeader>
                <CodeEditorTitle>{move || FILES[current.get()].1}</CodeEditorTitle>
                <div role="group" aria-label="Language" class="flex shrink-0 gap-0.5">
                    {FILES
                        .iter()
                        .enumerate()
                        .map(|(n, file)| {
                            view! {
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::Xs
                                    class="aria-pressed:bg-muted aria-pressed:text-foreground text-muted-foreground"
                                    attr:aria-pressed=move || (current.get() == n).to_string()
                                    on:click=move |_| set_current.set(n)
                                >
                                    {file.0}
                                </Button>
                            }
                        })
                        .collect_view()}
                </div>
            </CodeEditorHeader>
            <CodeEditorContent label=Signal::derive(move || FILES[current.get()].1.to_string()) />
        </CodeEditor>
    }
}
// </languages>

// <line_numbers>
const DEBOUNCE: &str = r#"use leptos::prelude::*;
use std::time::Duration;

/// The value, once it has stopped changing for `delay`.
pub fn debounced<T>(value: Signal<T>, delay: Duration) -> ReadSignal<T>
where
    T: Clone + Send + Sync + 'static,
{
    let (settled, set_settled) = signal(value.get_untracked());
    let timer = StoredValue::new(None::<TimeoutHandle>);

    Effect::new(move |_| {
        let next = value.get();
        // A new value cancels the one still waiting.
        if let Some(previous) = timer.get_value() {
            previous.clear();
        }
        let handle = set_timeout_with_handle(
            move || set_settled.set(next),
            delay,
        );
        timer.set_value(handle.ok());
    });

    settled
}

// In a search box: query the server once typing pauses.
pub fn search(query: Signal<String>) -> ReadSignal<String> {
    debounced(query, Duration::from_millis(250))
}"#;

fn line_numbers() -> impl IntoView {
    view! {
        <CodeEditor class="h-80 max-w-xl" default_value=DEBOUNCE language="rs">
            <CodeEditorHeader>
                <CodeEditorDots />
                <CodeEditorTitle>"debounce.rs"</CodeEditorTitle>
                <CodeEditorCopyButton />
            </CodeEditorHeader>
            <CodeEditorContent label="debounce.rs" line_numbers=true />
        </CodeEditor>
    }
}
// </line_numbers>

// <wrap>
const NOTES: &str = r#"# Release notes

## 1.4.0

- Reports now load in about half the time, because the weekly totals are computed once when the week closes instead of on every page view.
- The export button writes a CSV with one row per signup, including the referrer, so the numbers can be checked in a spreadsheet.

> Upgrading from 1.3 needs no migration. Clear the report cache once after deploying, or the first page view of each week recomputes it."#;

fn wrap() -> impl IntoView {
    view! {
        <CodeEditor class="max-w-md" default_value=NOTES language="md">
            <CodeEditorHeader>
                <CodeEditorTitle>"CHANGELOG.md"</CodeEditorTitle>
            </CodeEditorHeader>
            <CodeEditorContent label="CHANGELOG.md" line_numbers=true wrap=true />
        </CodeEditor>
    }
}
// </wrap>

// <typing>
const TYPED: &str = r#"use leptos::prelude::*;

#[component]
pub fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);
    view! {
        <button on:click=move |_| *set_count.write() += 1>
            "Count: " {count}
        </button>
    }
}"#;

fn typing() -> impl IntoView {
    // Characters per tick, and the tick: about 70 characters a second.
    const STEP: usize = 2;
    const TICK: Duration = Duration::from_millis(30);

    // Under reduced motion the code is all there at once.
    let reduced = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|query| query.matches());
    let (length, set_length) = signal(if reduced { TYPED.len() } else { 0 });
    let timer = set_interval_with_handle(
        // Only grow while there is more to type, so a finished editor stays still.
        move || {
            let n = length.get_untracked();
            if n < TYPED.len() {
                set_length.set((n + STEP).min(TYPED.len()));
            }
        },
        TICK,
    );
    on_cleanup(move || {
        if let Ok(timer) = timer {
            timer.clear();
        }
    });
    let typing = move || length.get() < TYPED.len();

    view! {
        <CodeEditor
            class="h-80 max-w-xl"
            language="rs"
            value=Signal::derive(move || TYPED[..length.get()].to_string())
        >
            <CodeEditorHeader>
                <CodeEditorDots />
                <CodeEditorTitle>"counter.rs"</CodeEditorTitle>
                <Button
                    variant=Variant::Ghost
                    size=Size::Xs
                    disabled=Signal::derive(typing)
                    on:click=move |_| set_length.set(0)
                >
                    <Icon d=REFRESH />
                    "Replay"
                </Button>
            </CodeEditorHeader>
            <CodeEditorContent label="counter.rs" read_only=true />
        </CodeEditor>
    }
}
// </typing>

// <theme>
/// Each theme sets the highlighter's color variables on the editor: GitHub
/// keeps the defaults, the others map them to the site's own tokens.
const THEMES: [(&str, &str); 3] = [
    ("GitHub", ""),
    ("Accent", "[--th-attr:var(--foreground)] [--th-comment:var(--muted-foreground)] [--th-function:var(--accent)] [--th-keyword:var(--accent)] [--th-number:var(--foreground)] [--th-string:var(--muted-foreground)] [--th-tag:var(--accent)] [--th-type:var(--foreground)]"),
    ("Mono", "[--th-attr:var(--foreground)] [--th-comment:var(--muted-foreground)] [--th-function:var(--foreground)] [--th-keyword:var(--foreground)] [--th-number:var(--foreground)] [--th-string:var(--muted-foreground)] [--th-tag:var(--foreground)] [--th-type:var(--foreground)]"),
];

const GREET: &str = r#"// Greets each person once, in the order they joined.
fn main() {
    let people = ["Ada", "Grace", "Linus"];
    for (index, name) in people.iter().enumerate() {
        println!("{}. Hello, {name}!", index + 1);
    }
}"#;

fn theme() -> impl IntoView {
    let (current, set_current) = signal(0);
    view! {
        <CodeEditor
            class=Signal::derive(move || format!("max-w-xl {}", THEMES[current.get()].1))
            default_value=GREET
            language="rs"
        >
            <CodeEditorHeader>
                <CodeEditorTitle>"greet.rs"</CodeEditorTitle>
                <div role="group" aria-label="Theme" class="flex shrink-0 gap-0.5">
                    {THEMES
                        .iter()
                        .enumerate()
                        .map(|(n, theme)| {
                            view! {
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::Xs
                                    class="aria-pressed:bg-muted aria-pressed:text-foreground text-muted-foreground"
                                    attr:aria-pressed=move || (current.get() == n).to_string()
                                    on:click=move |_| set_current.set(n)
                                >
                                    {theme.0}
                                </Button>
                            }
                        })
                        .collect_view()}
                </div>
                <CodeEditorCopyButton />
            </CodeEditorHeader>
            <CodeEditorContent label="greet.rs" />
        </CodeEditor>
    }
}
// </theme>
