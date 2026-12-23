use super::button::{Size, Variant};
use super::clipboard::CopyButton;
use super::highlight::{lines_for, Lang};
use leptos::html::Textarea;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use leptos::wasm_bindgen::JsCast;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// What the parts of one editor share.
#[derive(Clone, Copy)]
struct Editor {
    text: RwSignal<String>,
    lang: Signal<Lang>,
    on_change: Option<Callback<String>>,
}

impl Editor {
    /// Takes the textarea's text as the new value, if it changed.
    fn sync(self, value: String) {
        if self.text.get_untracked() != value {
            self.text.set(value.clone());
            if let Some(on_change) = self.on_change {
                on_change.run(value);
            }
        }
    }
}

/// A box of code that people can type in, colored as they type.
///
/// Hold the code yourself with `value` and `on_change`, or let the editor
/// hold it with `default_value`. Put a `CodeEditorHeader` (optional) and a
/// `CodeEditorContent` inside.
#[component]
pub fn CodeEditor(
    /// The code, when you hold it. Pair it with `on_change`.
    #[prop(optional, into)]
    value: Option<Signal<String>>,
    /// The starting code, when the editor holds it.
    #[prop(optional, into)]
    default_value: String,
    /// Runs with the new code after every edit.
    #[prop(optional, into)]
    on_change: Option<Callback<String>>,
    /// `"rs"`, `"tsx"`, `"html"`, `"css"`, `"json"`, `"python"`, `"md"`, ...
    /// Anything else shows as plain text.
    #[prop(into, default = Signal::stored("rs".to_string()))]
    language: Signal<String>,
    /// Classes for the outer box, such as a height or a theme.
    #[prop(into, default = Signal::stored(String::new()))]
    class: Signal<String>,
    children: Children,
) -> impl IntoView {
    let start = value.map(|value| value.get_untracked()).unwrap_or(default_value);
    let text = RwSignal::new(start);
    if let Some(value) = value {
        Effect::new(move |_| text.set(value.get()));
    }
    let lang = Signal::derive(move || language.with(|name| Lang::from_name(name)));
    provide_context(Editor { text, lang, on_change });
    view! {
        <div
            data-slot="code-editor"
            class=move || {
                format!(
                    "flex w-full min-w-0 flex-col overflow-hidden rounded-[0.875rem] border border-border bg-card has-[textarea:focus-visible]:border-ring has-[textarea:focus-visible]:ring-3 has-[textarea:focus-visible]:ring-ring/50 {}",
                    class.get(),
                )
            }
        >
            {children()}
        </div>
    }
}

/// The bar above the code: dots, a title, a copy button, or your own buttons.
#[component]
pub fn CodeEditorHeader(children: Children) -> impl IntoView {
    view! {
        <div class="flex h-10 shrink-0 items-center gap-2 border-b border-border bg-muted/50 px-3">
            {children()}
        </div>
    }
}

/// Three window dots, for decoration.
#[component]
pub fn CodeEditorDots() -> impl IntoView {
    view! {
        <div aria-hidden="true" class="flex shrink-0 gap-1.5 pe-1">
            <span class="size-2.5 rounded-full bg-muted-foreground/25"></span>
            <span class="size-2.5 rounded-full bg-muted-foreground/25"></span>
            <span class="size-2.5 rounded-full bg-muted-foreground/25"></span>
        </div>
    }
}

/// The file name or a short title. Takes the spare width.
#[component]
pub fn CodeEditorTitle(children: Children) -> impl IntoView {
    view! { <div class="min-w-0 flex-1 truncate text-sm text-muted-foreground">{children()}</div> }
}

/// Copies the current code.
#[component]
pub fn CodeEditorCopyButton() -> impl IntoView {
    let editor = expect_context::<Editor>();
    view! { <CopyButton value=editor.text variant=Variant::Ghost size=Size::IconSm /> }
}

// Both layers must lay text out identically, or the caret drifts from the
// colors: same font, size, line height, padding, tab size and wrapping, and
// no ligatures (the colored layer is split into spans, which breaks them).
const LAYER: &str = "m-0 border-0 py-3 pe-4 font-mono text-[13px] leading-5 tracking-normal \
    [font-variant-ligatures:none] [grid-area:1/1] [tab-size:var(--code-editor-tab)]";

/// The code itself: a real textarea over a colored copy of its text.
#[component]
pub fn CodeEditorContent(
    /// Names the text box for screen readers. "Code" when left out.
    #[prop(into, default = Signal::stored("Code".to_string()))]
    label: Signal<String>,
    /// A number before each line.
    #[prop(optional)]
    line_numbers: bool,
    /// Fold long lines instead of scrolling sideways.
    #[prop(optional)]
    wrap: bool,
    /// No typing; Tab moves focus as usual.
    #[prop(optional)]
    read_only: bool,
    /// Spaces per indent step.
    #[prop(default = 2)]
    tab_size: usize,
    /// Submitted with a form under this name.
    #[prop(optional, into)]
    name: Option<String>,
) -> impl IntoView {
    let editor = expect_context::<Editor>();
    let hint_id = format!("code-editor-hint-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let textarea = NodeRef::<Textarea>::new();
    // Escape lets the next Tab leave the editor instead of indenting.
    let released = StoredValue::new(false);

    // Write the value into the textarea only when it differs, so typing
    // never moves the caret.
    Effect::new(move |_| {
        let text = editor.text.get();
        if let Some(element) = textarea.get() {
            if element.value() != text {
                element.set_value(&text);
            }
        }
    });

    let digits = move || editor.text.with(|text| text.split('\n').count().to_string().len());
    let start_padding = if line_numbers { "ps-[calc(var(--code-editor-digits)*1ch+2.5rem)]" } else { "ps-4" };
    let flow = if wrap { "whitespace-pre-wrap break-words" } else { "whitespace-pre" };
    let number = if line_numbers {
        "before:absolute before:right-full before:me-5 before:select-none before:text-muted-foreground/50 before:content-[counter(line)] [counter-increment:line]"
    } else {
        ""
    };

    let colored = move || {
        let lang = editor.lang.get();
        editor.text.with(|text| {
            lines_for(lang, text)
                .into_iter()
                .map(|line| {
                    view! {
                        <span class=format!("relative block min-h-5 {number}")>
                            {line
                                .into_iter()
                                .map(|(kind, part)| {
                                    view! { <span class=kind.class()>{part.to_string()}</span> }
                                })
                                .collect_view()}
                        </span>
                    }
                })
                .collect_view()
        })
    };

    let on_keydown = move |ev: leptos::ev::KeyboardEvent| {
        if read_only {
            return;
        }
        let key = ev.key();
        if key == "Escape" {
            released.set_value(true);
            // Escape is the editor's; it should not also close a dialog around it.
            ev.stop_propagation();
            return;
        }
        if key == "Tab" && released.get_value() {
            released.set_value(false);
            return; // let the browser move focus
        }
        if !matches!(key.as_str(), "Shift" | "Control" | "Alt" | "Meta") {
            released.set_value(false);
        }
        let Some(element) = textarea.get() else { return };
        let handled = match key.as_str() {
            "Tab" if ev.shift_key() => outdent(&element, tab_size),
            "Tab" => indent(&element, tab_size),
            "Enter" if !ev.shift_key() && !ev.ctrl_key() && !ev.meta_key() => new_line(&element, tab_size),
            _ => false,
        };
        if handled {
            ev.prevent_default();
            editor.sync(element.value());
        }
    };

    view! {
        <div class="relative min-h-0 flex-1 overflow-auto">
            <div
                class="grid min-w-full"
                class:w-max=!wrap
                style=move || {
                    format!("--code-editor-digits: {}; --code-editor-tab: {tab_size}", digits())
                }
            >
                <pre
                    aria-hidden="true"
                    class=format!("{LAYER} {start_padding} {flow} pointer-events-none [counter-reset:line]")
                >
                    {colored}
                </pre>
                <textarea
                    node_ref=textarea
                    aria-label=label
                    aria-describedby=(!read_only).then(|| hint_id.clone())
                    name=name
                    readonly=read_only
                    wrap=if wrap { "soft" } else { "off" }
                    spellcheck="false"
                    autocomplete="off"
                    autocapitalize="off"
                    class=format!(
                        "{LAYER} {start_padding} {flow} size-full resize-none overflow-hidden bg-transparent text-transparent caret-foreground outline-none selection:bg-foreground/20",
                    )
                    on:input=move |ev| editor.sync(event_target_value(&ev))
                    on:keydown=on_keydown
                ></textarea>
            </div>
            {(!read_only)
                .then(|| {
                    view! {
                        <span id=hint_id class="sr-only">
                            "Tab indents. Press Escape, then Tab or Shift+Tab, to move focus out of the editor."
                        </span>
                    }
                })}
        </div>
    }
}

// --- Key handling -----------------------------------------------------------
//
// The textarea counts positions in UTF-16 units, so the helpers below work on
// the value as UTF-16 too.

const NEWLINE: u16 = b'\n' as u16;
const SPACE: u16 = b' ' as u16;

fn units(element: &web_sys::HtmlTextAreaElement) -> Vec<u16> {
    element.value().encode_utf16().collect()
}

fn selection(element: &web_sys::HtmlTextAreaElement) -> (usize, usize) {
    let start = element.selection_start().ok().flatten().unwrap_or(0) as usize;
    let end = element.selection_end().ok().flatten().unwrap_or(start as u32) as usize;
    (start, end)
}

fn line_start(text: &[u16], at: usize) -> usize {
    text[..at].iter().rposition(|&unit| unit == NEWLINE).map_or(0, |n| n + 1)
}

fn line_end(text: &[u16], at: usize) -> usize {
    text[at..].iter().position(|&unit| unit == NEWLINE).map_or(text.len(), |n| at + n)
}

/// Replaces `start..end` with `insert` the way typing would, so the browser's
/// undo still works, then selects `select` (relative to `start`).
fn replace(
    element: &web_sys::HtmlTextAreaElement,
    start: usize,
    end: usize,
    insert: &str,
    select: (usize, usize),
) {
    let _ = element.set_selection_range(start as u32, end as u32);
    let typed = document()
        .dyn_into::<web_sys::HtmlDocument>()
        .ok()
        .and_then(|doc| doc.exec_command_with_show_ui_and_value("insertText", false, insert).ok())
        .unwrap_or(false);
    if !typed {
        let _ = element.set_range_text_with_start_and_end(insert, start as u32, end as u32);
    }
    let _ = element.set_selection_range((start + select.0) as u32, (start + select.1) as u32);
}

/// The lines touched by the selection, as `line_start..line_end`.
fn selected_lines(text: &[u16], start: usize, end: usize) -> (usize, usize) {
    // A selection ending at the very start of a line does not include it.
    let last = if end > start && end > 0 && text[end - 1] == NEWLINE { end - 1 } else { end };
    (line_start(text, start), line_end(text, last))
}

fn indent(element: &web_sys::HtmlTextAreaElement, tab: usize) -> bool {
    let text = units(element);
    let (start, end) = selection(element);
    if !text[start..end].contains(&NEWLINE) {
        // Spaces up to the next tab stop.
        let column = start - line_start(&text, start);
        let pad = " ".repeat(tab - column % tab);
        replace(element, start, end, &pad, (pad.len(), pad.len()));
        return true;
    }
    let (from, to) = selected_lines(&text, start, end);
    let pad = " ".repeat(tab);
    let block = String::from_utf16_lossy(&text[from..to])
        .split('\n')
        .map(|line| format!("{pad}{line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let len = block.encode_utf16().count();
    replace(element, from, to, &block, (0, len));
    true
}

fn outdent(element: &web_sys::HtmlTextAreaElement, tab: usize) -> bool {
    let text = units(element);
    let (start, end) = selection(element);
    let (from, to) = selected_lines(&text, start, end);
    let block = String::from_utf16_lossy(&text[from..to]);
    let trimmed = block
        .split('\n')
        .map(|line| {
            let spaces = line.bytes().take(tab).take_while(|&b| b == b' ').count();
            &line[spaces..]
        })
        .collect::<Vec<_>>()
        .join("\n");
    if trimmed == block {
        return true; // nothing to remove, but Tab still stays in the editor
    }
    // The caret moves left by what was removed before it on its own line.
    let removed_first = block.bytes().take(tab).take_while(|&b| b == b' ').count();
    let len = trimmed.encode_utf16().count();
    let caret = (start - from) - removed_first.min(start - from);
    if start == end {
        replace(element, from, to, &trimmed, (caret, caret));
    } else {
        replace(element, from, to, &trimmed, (0, len));
    }
    true
}

fn new_line(element: &web_sys::HtmlTextAreaElement, tab: usize) -> bool {
    let text = units(element);
    let (start, end) = selection(element);
    let from = line_start(&text, start);
    let indent = text[from..start].iter().take_while(|&&unit| unit == SPACE).count();
    let before = start.checked_sub(1).and_then(|at| text.get(at)).copied();
    let after = text.get(end).copied();
    let opens = before.and_then(|unit| char::from_u32(unit as u32)).filter(|c| "{[(".contains(*c));
    let pad = " ".repeat(indent);
    let deeper = " ".repeat(indent + tab);
    let insert = match opens {
        // Between a pair, the closing bracket gets a line of its own.
        Some(open) if after == Some(match open { '{' => '}', '[' => ']', _ => ')' } as u16) => {
            let first = format!("\n{deeper}");
            let caret = first.len();
            replace(element, start, end, &format!("{first}\n{pad}"), (caret, caret));
            return true;
        }
        Some(_) => format!("\n{deeper}"),
        None => format!("\n{pad}"),
    };
    let caret = insert.len();
    replace(element, start, end, &insert, (caret, caret));
    true
}
