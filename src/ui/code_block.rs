//! Text to read or copy exactly as written: a file, a command, a stack
//! trace, tool output. A header holds a title and actions, and each line
//! can carry a number, a highlight or a diff marker. Numbers and markers
//! are CSS generated content, so they never land in a copied selection.
//! Colors come from `highlight()`, which is separate, so plain output stays
//! one cheap text node.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::highlight::{lines_for, Lang};
use super::text_fx::{in_view, Trigger};
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::time::Duration;
use wasm_bindgen_futures::JsFuture;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CodeBlockSize {
    #[default]
    Default,
    /// Tighter padding and `text-xs`, for output beside other content.
    Sm,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum CodeBlockVariant {
    #[default]
    Default,
    /// The edge, title and text in the destructive color, for failed output.
    Destructive,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum LineVariant {
    #[default]
    Default,
    /// Tinted, to point at it.
    Highlighted,
    /// Tinted, with a + in the gutter.
    Added,
    /// Tinted red, with a − in the gutter.
    Removed,
}

/// The frame. Its ring shows while the content has keyboard focus.
#[component]
pub fn CodeBlock(
    #[prop(optional)] size: CodeBlockSize,
    #[prop(optional)] variant: CodeBlockVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let tone = match variant {
        CodeBlockVariant::Default => "border border-input text-foreground dark:bg-input/30 has-[>[data-slot=code-block-content]:focus-visible]:border-ring",
        CodeBlockVariant::Destructive => "border border-destructive/30 text-destructive dark:border-destructive/40",
    };
    view! {
        <div
            class=merge(
                &format!("group/code-block relative flex w-full min-w-0 flex-col overflow-hidden rounded-[10px] text-sm data-[size=sm]:text-xs has-[>[data-slot=code-block-content]:focus-visible]:ring-3 has-[>[data-slot=code-block-content]:focus-visible]:ring-ring/50 {tone}"),
                &class,
            )
            data-size=if size == CodeBlockSize::Sm { "sm" } else { "default" }
            data-slot="code-block"
            data-variant=if variant == CodeBlockVariant::Destructive { "destructive" } else { "default" }
        >
            {children()}
        </div>
    }
}

/// The row above the code: a title, then actions at the end.
#[component]
pub fn CodeBlockHeader(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "flex min-w-0 shrink-0 items-center gap-2 px-3 pt-3 text-muted-foreground group-data-[size=sm]/code-block:px-2.5 group-data-[size=sm]/code-block:pt-2.5 group-data-[variant=destructive]/code-block:text-destructive *:has-[>[data-slot=code-block-title]]:min-w-0",
                &class,
            )
            data-slot="code-block-header"
        >
            {children()}
        </div>
    }
}

/// A file name or a label, with an optional icon first. Truncates.
#[component]
pub fn CodeBlockTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "min-w-0 truncate font-sans text-sm font-medium text-foreground group-data-[size=sm]/code-block:text-xs group-data-[variant=destructive]/code-block:text-destructive *:[svg]:me-1.5 [&_svg]:pointer-events-none [&_svg]:inline-block [&_svg]:align-middle [&_svg:not([class*='size-'])]:size-3.5",
                &class,
            )
            data-slot="code-block-title"
        >
            {children()}
        </div>
    }
}

/// Buttons at the end of the header. Placed straight inside CodeBlock, they
/// float in its top corner instead, shown on hover, focus or touch.
#[component]
pub fn CodeBlockActions(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "-my-1 -me-1.5 ms-auto flex shrink-0 items-center gap-1 [[data-slot=code-block]>&]:absolute [[data-slot=code-block]>&]:end-2 [[data-slot=code-block]>&]:top-2 [[data-slot=code-block]>&]:z-10 [[data-slot=code-block]>&]:m-0 [[data-slot=code-block]>&]:opacity-0 [[data-slot=code-block]>&]:transition-opacity [[data-slot=code-block]>&]:group-hover/code-block:opacity-100 [[data-slot=code-block]>&]:group-focus-within/code-block:opacity-100 [[data-slot=code-block]>&]:pointer-coarse:opacity-100 group-data-[size=sm]/code-block:[[data-slot=code-block]>&]:end-1.5 group-data-[size=sm]/code-block:[[data-slot=code-block]>&]:top-1.5 [[data-slot=code-block]>&]:*:[button]:bg-background [[data-slot=code-block]>&]:*:[button]:ring-1 [[data-slot=code-block]>&]:*:[button]:ring-foreground/10",
                &class,
            )
            data-slot="code-block-actions"
        >
            {children()}
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CopyStatus {
    Idle,
    Copied,
    Failed,
}

/// Copies `value`, which can differ from what the block shows, such as a
/// command without its output. A polite live region says Copied, or
/// Couldn't copy where the page has no clipboard (plain http).
#[component]
pub fn CodeBlockCopyButton(
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Crossfades the copy, success and failure icons.
    #[prop(optional)] animated: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let status = RwSignal::new(CopyStatus::Idle);
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let settle = move |next: CopyStatus| {
        let _ = status.try_set(next);
        if let Some(t) = timer.try_get_value().flatten() {
            t.clear();
        }
        let reset = set_timeout_with_handle(move || {
            let _ = status.try_set(CopyStatus::Idle);
        }, std::time::Duration::from_secs(2));
        let _ = timer.try_set_value(reset.ok());
    };
    let copy = move |_| {
        let clipboard = window().navigator().clipboard();
        if clipboard.is_undefined() {
            settle(CopyStatus::Failed);
            return;
        }
        let write = clipboard.write_text(&value.get_untracked());
        spawn_local(async move {
            settle(if JsFuture::from(write).await.is_ok() { CopyStatus::Copied } else { CopyStatus::Failed });
        });
    };
    let icon = move || match status.get() {
        CopyStatus::Idle => crate::icons::COPY,
        CopyStatus::Copied => crate::icons::CHECK,
        CopyStatus::Failed => crate::icons::X,
    };
    view! {
        <Button
            attr:aria-label=move || if status.get() == CopyStatus::Copied { "Copied" } else { "Copy" }
            attr:data-copied=move || (status.get() == CopyStatus::Copied).then_some("")
            attr:data-failed=move || (status.get() == CopyStatus::Failed).then_some("")
            attr:data-slot="code-block-copy-button"
            class=if animated { merge("motion-safe:active:scale-[.97]", &class) } else { class }
            disabled=disabled
            on:click=copy
            size=Size::IconXs
            variant=Variant::Ghost
        >
            {if animated {
                view! {
                    <span class="grid size-4 place-items-center" aria-hidden="true">
                        {[(CopyStatus::Idle, crate::icons::COPY), (CopyStatus::Copied, crate::icons::CHECK), (CopyStatus::Failed, crate::icons::X)].into_iter().map(|(state, path)| view! {
                            <svg data-slot="code-block-copy-icon" data-active=move || (status.get() == state).then_some("")
                                class="col-start-1 row-start-1 opacity-0 data-active:opacity-100 motion-safe:scale-50 motion-safe:blur-[2px] motion-safe:transition-[opacity,scale,filter] motion-safe:duration-150 motion-safe:data-active:scale-100 motion-safe:data-active:blur-none"
                                viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d=path /></svg>
                        }).collect_view()}
                    </span>
                }.into_any()
            } else {
                view! {
                    <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d=icon /></svg>
                }.into_any()
            }}
        </Button>
        <span aria-live="polite" class="sr-only">
            {move || match status.get() {
                CopyStatus::Idle => "",
                CopyStatus::Copied => "Copied",
                CopyStatus::Failed => "Couldn't copy",
            }}
        </span>
    }
}

/// The code: a `pre` that keeps left-to-right order on any page, and takes
/// focus so a keyboard can scroll it. Give it `code` for plain text, or one
/// CodeBlockLine per line as children when lines need a variant or colors.
#[component]
pub fn CodeBlockContent(
    /// Plain text. Rendered as one text node, or split into numbered lines
    /// with `line_numbers`.
    #[prop(optional, into)]
    code: Option<Signal<String>>,
    /// Numbers each line with a CSS counter.
    #[prop(optional)]
    line_numbers: bool,
    /// The first line's number.
    #[prop(default = 1)]
    start_line: i32,
    /// Wraps long lines instead of scrolling.
    #[prop(optional, into)]
    wrap: Signal<bool>,
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let body = match (code, children) {
        (Some(code), _) if line_numbers => Some(
            (move || {
                lines_of(&code.get())
                    .into_iter()
                    .map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> })
                    .collect_view()
            })
            .into_any(),
        ),
        (Some(code), _) => Some((move || code.get()).into_any()),
        (None, children) => children.map(|c| c()),
    };
    view! {
        <pre
            class=move || merge(
                "scrollbar-thin scroll-fade-x min-h-0 min-w-0 overflow-auto px-3 py-3 text-start font-mono leading-relaxed outline-none group-has-data-[slot=code-block-header]/code-block:pt-2 group-has-data-[slot=code-block-footer]/code-block:pb-2 group-data-[size=sm]/code-block:px-2.5 group-data-[size=sm]/code-block:py-2.5 group-data-[size=sm]/code-block:group-has-data-[slot=code-block-header]/code-block:pt-1.5 data-wrap:scroll-fade-y data-wrap:wrap-break-word data-wrap:whitespace-pre-wrap",
                &class.get(),
            )
            data-numbered=line_numbers.then_some("")
            data-slot="code-block-content"
            data-wrap=move || wrap.get().then_some("")
            dir="ltr"
            id=id
            style=format!("counter-reset:line {}", start_line - 1)
            tabindex="0"
        >
            <code
                class="grid min-h-lh min-w-max content-start [font-variant-ligatures:none] in-data-numbered:grid-cols-[auto_1fr] in-data-wrap:min-w-0"
                data-slot="code-block-code"
            >
                {body}
            </code>
        </pre>
    }
}

/// One line. Empty lines should hold "\n" (`lines_of` and `highlight` do
/// that), so a copied selection keeps them.
#[component]
pub fn CodeBlockLine(#[prop(optional)] variant: LineVariant, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let (tone, name) = match variant {
        LineVariant::Default => ("", "default"),
        LineVariant::Highlighted => ("bg-muted", "highlighted"),
        LineVariant::Added => ("bg-muted after:content-['+']", "added"),
        LineVariant::Removed => ("bg-destructive/10 after:text-destructive after:content-['−']", "removed"),
    };
    view! {
        <span
            class=merge(
                &format!("relative -mx-3 block min-h-lh px-3 before:min-w-6 before:text-end before:text-muted-foreground after:absolute after:start-1 after:top-0 after:select-none after:text-muted-foreground group-data-[size=sm]/code-block:-mx-2.5 group-data-[size=sm]/code-block:px-2.5 in-data-numbered:col-span-2 in-data-numbered:grid in-data-numbered:grid-cols-subgrid in-data-numbered:gap-x-3 in-data-numbered:[counter-increment:line] in-data-numbered:before:select-none in-data-numbered:before:content-[counter(line)] in-data-numbered:supports-[content:counter(line)_/_'']:before:content-[counter(line)_/_''] {tone}"),
                &class,
            )
            data-slot="code-block-line"
            data-variant=name
        >
            <span class="min-w-0" data-slot="code-block-line-content">{children()}</span>
        </span>
    }
}

/// The row under the code, such as a Show more button.
#[component]
pub fn CodeBlockFooter(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "flex min-w-0 shrink-0 items-center gap-2 px-3 pb-3 text-muted-foreground group-data-[size=sm]/code-block:px-2.5 group-data-[size=sm]/code-block:pb-2.5",
                &class,
            )
            data-slot="code-block-footer"
        >
            {children()}
        </div>
    }
}

/// The lines of `code`, without a trailing newline, empty ones as "\n".
pub fn lines_of(code: &str) -> Vec<String> {
    code.strip_suffix('\n')
        .unwrap_or(code)
        .split('\n')
        .map(|line| if line.is_empty() { "\n".to_string() } else { line.to_string() })
        .collect()
}

/// One colored line per line of `code`, to put inside CodeBlockLine.
/// `lang` is a name or extension (`"ts"`, `"python"`, `"json"`...) or
/// `"ansi"` for terminal output; an unknown one comes back plain.
pub fn highlight(code: &str, lang: &str) -> Vec<AnyView> {
    let code = code.strip_suffix('\n').unwrap_or(code);
    if lang == "ansi" {
        return ansi_lines(code)
            .into_iter()
            .map(|runs| {
                if runs.is_empty() {
                    return "\n".into_any();
                }
                runs.into_iter()
                    .map(|(class, text)| if class.is_empty() { text.into_any() } else { view! { <span class=class>{text}</span> }.into_any() })
                    .collect_view()
                    .into_any()
            })
            .collect();
    }
    lines_for(Lang::from_name(lang), code)
        .into_iter()
        .map(|runs| {
            if runs.is_empty() {
                return "\n".into_any();
            }
            runs.into_iter()
                .map(|(kind, text)| {
                    let text = text.to_string();
                    match kind.class() {
                        "" => text.into_any(),
                        class => view! { <span class=class>{text}</span> }.into_any(),
                    }
                })
                .collect_view()
                .into_any()
        })
        .collect()
}

// Every class as a whole literal, so Tailwind finds them.
const FG: [&str; 16] = [
    "text-(--th-ansi-black)", "text-(--th-ansi-red)", "text-(--th-ansi-green)", "text-(--th-ansi-yellow)",
    "text-(--th-ansi-blue)", "text-(--th-ansi-magenta)", "text-(--th-ansi-cyan)", "text-(--th-ansi-white)",
    "text-(--th-ansi-bright-black)", "text-(--th-ansi-bright-red)", "text-(--th-ansi-bright-green)", "text-(--th-ansi-bright-yellow)",
    "text-(--th-ansi-bright-blue)", "text-(--th-ansi-bright-magenta)", "text-(--th-ansi-bright-cyan)", "text-(--th-ansi-bright-white)",
];
const BG: [&str; 16] = [
    "bg-(--th-ansi-black)", "bg-(--th-ansi-red)", "bg-(--th-ansi-green)", "bg-(--th-ansi-yellow)",
    "bg-(--th-ansi-blue)", "bg-(--th-ansi-magenta)", "bg-(--th-ansi-cyan)", "bg-(--th-ansi-white)",
    "bg-(--th-ansi-bright-black)", "bg-(--th-ansi-bright-red)", "bg-(--th-ansi-bright-green)", "bg-(--th-ansi-bright-yellow)",
    "bg-(--th-ansi-bright-blue)", "bg-(--th-ansi-bright-magenta)", "bg-(--th-ansi-bright-cyan)", "bg-(--th-ansi-bright-white)",
];
/// The xterm defaults, to map 256-color and RGB codes to the nearest of the 16.
const XTERM: [(u8, u8, u8); 16] = [
    (0, 0, 0), (205, 0, 0), (0, 205, 0), (205, 205, 0), (0, 0, 238), (205, 0, 205), (0, 205, 205), (229, 229, 229),
    (127, 127, 127), (255, 0, 0), (0, 255, 0), (255, 255, 0), (92, 92, 255), (255, 0, 255), (0, 255, 255), (255, 255, 255),
];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum WritingCadence {
    #[default]
    Natural,
    Even,
}

/// A code block body that writes its highlighted source.
#[component]
pub fn CodeBlockWriting(
    #[prop(into)] code: String,
    #[prop(default = "rust".to_owned(), into)] language: String,
    /// Increment this signal to replay the writing.
    #[prop(optional, into)] replay: Option<Signal<u32>>,
    #[prop(optional, into)] on_done: Option<Callback<()>>,
    /// Wait this many milliseconds before each run.
    #[prop(optional)] delay_ms: u32,
    /// Fit the typing into this many milliseconds.
    #[prop(optional, into)] duration_ms: Option<u32>,
    #[prop(default = Signal::stored(true), into)] writing: Signal<bool>,
    #[prop(default = Signal::stored(true), into)] cursor: Signal<bool>,
    #[prop(default = Signal::stored(WritingCadence::Natural), into)] cadence: Signal<WritingCadence>,
    /// Starts at mount or the first time the writing area scrolls into view.
    #[prop(default = Trigger::Mount)] trigger: Trigger,
) -> impl IntoView {
    let mut schedule = vec![(0usize, 0.0_f64)];
    let mut time = 0.0;
    let mut indentation = false;
    for (offset, character) in code.char_indices() {
        time += match character {
            '\n' => 90.0,
            ';' | ',' | '{' | '}' => 45.0,
            ' ' if indentation => 0.0,
            _ => 17.0,
        };
        indentation = character == '\n' || (character == ' ' && indentation);
        schedule.push((offset + character.len_utf8(), time));
    }
    let schedule = StoredValue::new(schedule);
    let source = StoredValue::new(code);
    let language = StoredValue::new(language);
    let visible = RwSignal::new(0usize);
    let typing = RwSignal::new(false);
    let timer = StoredValue::new(None::<IntervalHandle>);
    let stop = move || if let Some(handle) = timer.try_update_value(Option::take).flatten() { handle.clear(); };
    let viewport = NodeRef::<leptos::html::Div>::new();
    let marker = NodeRef::<leptos::html::Span>::new();
    let seen = in_view(marker, trigger == Trigger::Mount);
    Effect::new(move |_| {
        if let Some(replay) = replay { replay.track(); }
        let enabled = writing.get();
        let cadence = cadence.get();
        stop();
        let full = source.with_value(String::len);
        let still = window().match_media("(prefers-reduced-motion: reduce)").ok().flatten().is_some_and(|media| media.matches());
        typing.set(false);
        if still || !enabled || full == 0 || duration_ms == Some(0) {
            visible.set(full);
            if let Some(done) = on_done { done.run(()); }
            return;
        }
        visible.set(0);
        if !seen.get() { return; }
        let start = web_sys::js_sys::Date::now();
        let tick = move || {
            let elapsed = web_sys::js_sys::Date::now() - start - f64::from(delay_ms);
            if elapsed < 0.0 { return; }
            let limit = schedule.with_value(|steps| {
                let duration = duration_ms.map_or(time, f64::from);
                let progress = (elapsed / duration).clamp(0.0, 1.0);
                let index = match cadence {
                    WritingCadence::Natural => steps.partition_point(|&(_, at)| at <= time * progress).saturating_sub(1),
                    WritingCadence::Even => ((steps.len() - 1) as f64 * progress).floor() as usize,
                };
                steps[index].0
            });
            if typing.get_untracked() != (limit < full) { typing.set(limit < full); }
            if visible.get_untracked() != limit { visible.set(limit); }
            if limit == full {
                stop();
                if let Some(done) = on_done { done.run(()); }
            }
        };
        match set_interval_with_handle(tick, Duration::from_millis(16)) {
            Ok(handle) => timer.set_value(Some(handle)),
            Err(_) => {
                visible.set(full);
                if let Some(done) = on_done { done.run(()); }
            }
        }
    });
    on_cleanup(stop);
    Effect::new(move |_| {
        visible.track();
        if let Some(viewport) = viewport.get() { viewport.set_scroll_top(viewport.scroll_height()); }
    });
    view! {
        <div node_ref=viewport data-slot="code-block-writing" class="relative max-h-56 overflow-auto">
            <span node_ref=marker class="pointer-events-none absolute start-0 top-0 size-px" aria-hidden="true" />
            <CodeBlockContent>
                {move || {
                    let shown = visible.get();
                    let lines = source.with_value(|code| language.with_value(|lang| highlight(&code[..shown], lang)));
                    let show_cursor = cursor.get() && typing.get();
                    let last = lines.len().saturating_sub(1);
                    lines.into_iter().enumerate().map(|(index, line)| view! {
                        <CodeBlockLine>{line}
                            {(show_cursor && index == last).then(|| view! {
                                <span aria-hidden="true" data-slot="code-block-writing-caret" class="inline-block h-[1em] w-px animate-pulse bg-foreground align-text-bottom motion-reduce:hidden" />
                            })}
                        </CodeBlockLine>
                    }).collect_view()
                }}
            </CodeBlockContent>
        </div>
    }
}

fn nearest(r: u8, g: u8, b: u8) -> usize {
    let d = |&(x, y, z): &(u8, u8, u8)| (x as i32 - r as i32).pow(2) + (y as i32 - g as i32).pow(2) + (z as i32 - b as i32).pow(2);
    (0..16).min_by_key(|&i| d(&XTERM[i])).unwrap_or(0)
}

fn from_256(n: u16) -> usize {
    match n {
        0..=15 => n as usize,
        16..=231 => {
            let n = n - 16;
            let level = |v: u16| if v == 0 { 0 } else { (55 + v * 40) as u8 };
            nearest(level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        _ => {
            let v = (8 + (n.min(255) - 232) * 10) as u8;
            nearest(v, v, v)
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
struct Sgr {
    fg: Option<usize>,
    bg: Option<usize>,
    bold: bool,
    dim: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    inverse: bool,
}

impl Sgr {
    fn apply(&mut self, params: &str) {
        let codes: Vec<u16> = params.split(';').map(|p| p.parse().unwrap_or(0)).collect();
        let mut i = 0;
        while i < codes.len() {
            match codes[i] {
                0 => *self = Sgr::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 => self.underline = true,
                7 => self.inverse = true,
                9 => self.strike = true,
                22 => (self.bold, self.dim) = (false, false),
                23 => self.italic = false,
                24 => self.underline = false,
                27 => self.inverse = false,
                29 => self.strike = false,
                c @ 30..=37 => self.fg = Some((c - 30) as usize),
                c @ 90..=97 => self.fg = Some((c - 82) as usize),
                c @ 40..=47 => self.bg = Some((c - 40) as usize),
                c @ 100..=107 => self.bg = Some((c - 92) as usize),
                39 => self.fg = None,
                49 => self.bg = None,
                c @ (38 | 48) => {
                    let color = match codes.get(i + 1) {
                        Some(5) => {
                            i += 2;
                            codes.get(i).map(|&n| from_256(n))
                        }
                        Some(2) => {
                            i += 4;
                            let at = |k: usize| codes.get(k).copied().unwrap_or(0).min(255) as u8;
                            Some(nearest(at(i - 2), at(i - 1), at(i)))
                        }
                        _ => None,
                    };
                    if c == 38 {
                        self.fg = color;
                    } else {
                        self.bg = color;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }

    fn class(&self) -> String {
        let (fg, bg) = if self.inverse { (self.bg, self.fg) } else { (self.fg, self.bg) };
        let mut out: Vec<&str> = Vec::new();
        match fg {
            Some(c) => out.push(FG[c]),
            None if self.inverse => out.push("text-background"),
            None => {}
        }
        match bg {
            Some(c) => out.push(BG[c]),
            None if self.inverse => out.push("bg-foreground"),
            None => {}
        }
        for (on, class) in [(self.bold, "font-bold"), (self.dim, "opacity-60"), (self.italic, "italic"), (self.underline, "underline"), (self.strike, "line-through")] {
            if on {
                out.push(class);
            }
        }
        out.join(" ")
    }
}

/// Runs of (classes, text) per line. Styles reset at each line break.
fn ansi_lines(src: &str) -> Vec<Vec<(String, String)>> {
    src.split('\n')
        .map(|line| {
            let mut runs: Vec<(String, String)> = Vec::new();
            let mut sgr = Sgr::default();
            let mut rest = line;
            while !rest.is_empty() {
                if let Some(after) = rest.strip_prefix("\x1b[") {
                    let end = after.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(after.len());
                    if after[end..].starts_with('m') {
                        sgr.apply(&after[..end]);
                    }
                    rest = &after[(end + 1).min(after.len())..];
                    continue;
                }
                let end = rest.find('\x1b').filter(|&e| e > 0).unwrap_or(rest.len());
                let class = sgr.class();
                match runs.last_mut() {
                    Some((c, text)) if *c == class => text.push_str(&rest[..end]),
                    _ => runs.push((class, rest[..end].to_string())),
                }
                rest = &rest[end..];
            }
            runs
        })
        .collect()
}

/// `src` without its escape codes, for a copy button.
pub fn strip_ansi(src: &str) -> String {
    ansi_lines(src).into_iter().map(|runs| runs.into_iter().map(|(_, t)| t).collect::<String>()).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ansi_colors_and_resets() {
        let lines = ansi_lines("\x1b[32m✓\x1b[39m a \x1b[2m(4)\x1b[22m\nplain");
        assert_eq!(lines[0], vec![("text-(--th-ansi-green)".into(), "✓".into()), ("".into(), " a ".into()), ("opacity-60".into(), "(4)".into())]);
        assert_eq!(lines[1], vec![("".into(), "plain".into())]);
        assert_eq!(strip_ansi("\x1b[1;31mx\x1b[0m y"), "x y");
        assert_eq!(ansi_lines("\x1b[38;5;196mr")[0][0].0, "text-(--th-ansi-bright-red)");
        assert_eq!(ansi_lines("\x1b[38;2;0;205;0mg")[0][0].0, "text-(--th-ansi-green)");
    }

    #[test]
    fn lines_keep_blanks() {
        assert_eq!(lines_of("a\n\nb\n"), vec!["a", "\n", "b"]);
    }
}
