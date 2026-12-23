use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::code_block::*;
use crate::ui::icon::Icon;
use crate::ui::message::{Message, MessageContent};
use crate::ui::text_fx::Trigger;
use crate::ui::trace::{Trace, TraceStatus, TraceStep};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "code-block",
    group: "Typography",
    title: "Code Block",
    icon: crate::icons::NAV_CODE_BLOCK,
    summary: "A code block with a title, a copy button, line numbers, diff markers and synchronous highlighting for code and terminal output.",
    intro: "Code Block shows text that has to be read or copied exactly: a source file, a shell command, a stack trace, a tool's output. A header holds a title and a copy button, and each line can carry a number, a highlight or a diff marker. Colors come from a separate `highlight()` function, so a block of plain output stays light. For code people edit before they copy it, use a Code Editor.",
    file: "src/ui/code_block.rs",
    source: include_str!("../ui/code_block.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/highlight.rs", include_str!("../ui/highlight.rs")),
        ("src/ui/scroll_fade.css", include_str!("../ui/scroll_fade.css")),
        ("src/ui/text_fx.rs", include_str!("../ui/text_fx.rs")),
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::FULL_WEB],
    usage: r#"use crate::ui::code_block::*;

// `code` is shown as it is; CodeBlockCopyButton copies its own `value`,
// so this one copies the command without the prompt.
view! {
    <CodeBlock>
        <CodeBlockHeader>
            <CodeBlockTitle>"Terminal"</CodeBlockTitle>
            <CodeBlockActions>
                <CodeBlockCopyButton value="pnpm dev" />
            </CodeBlockActions>
        </CodeBlockHeader>
        <CodeBlockContent code="$ pnpm dev" />
    </CodeBlock>
}"#,
    a11y: "CodeBlockContent is a `pre` around a `code` element with dir=\"ltr\", so code keeps its order on a right-to-left page. It sits in the tab order, so a keyboard can focus it and scroll a long line or a capped block; set tabindex=\"-1\" on a short block that never scrolls to drop that stop. CodeBlockCopyButton is named Copy, and a polite live region says Copied after a copy, or Couldn't copy when it fails. Line numbers and diff markers are generated content with empty alternative text, so screen readers skip them where the browser supports it. Left to you: an aria-label on each icon button you add, aria-pressed on a toggle, and a title that names what failed on a destructive block.",
    keys: &[
        ("Tab", "Moves through the block in order: the header's buttons, then the content, then the footer's buttons."),
        ("Shift+Tab", "Moves back the same way."),
        ("ArrowDown", "With the content focused and taller than its box, scrolls it down."),
        ("ArrowUp", "With the content focused and taller than its box, scrolls it up."),
        ("ArrowRight", "With the content focused and a line wider than its box, scrolls it right."),
        ("ArrowLeft", "With the content focused and a line wider than its box, scrolls it left."),
        ("Enter", "On the copy button, copies its value."),
        ("Space", "On the copy button, copies its value."),
    ],
    demos: &[
        ("animated", "Animated", "Highlighted Rust starts writing when it scrolls into view. Replay it, toggle the writing and caret, or switch between natural and even typing. Reduced motion reveals the snippet immediately."),
        ("basic", "Basic", "A build log passed to CodeBlockContent as `code`, with no header and no buttons. Plain text renders as one text node, which keeps each update cheap while output streams in. Start here for output that only needs reading, and add a header once people need a title or a copy button."),
        ("header", "Header", "A Terminal title with an icon, and a copy button that copies only the pnpm add command, not the output below it, because CodeBlockCopyButton copies its `value` whatever the block shows. A long title truncates rather than pushing the button out."),
        ("actions", "Actions", "Lint output with wrap, download and copy buttons in CodeBlockActions. The block keeps no wrap state itself, so the demo holds it, starts it on and passes it to `wrap`, and the toggle reports it with aria-pressed. Give each icon button an aria-label."),
        ("floating_actions", "Floating actions", "An install log with no header and a copy button in its top corner. CodeBlockActions placed straight inside CodeBlock floats at the top end, hidden until the block is hovered or holds focus, and always shown on a touch screen. Use it for a short snippet where a header row would be more chrome than code."),
        ("line_numbers", "Line numbers", "A package.json numbered in the gutter. With `line_numbers`, CodeBlockContent splits `code` into lines and counts them with a CSS counter, so the numbers never land in a copied selection. Number a file people discuss line by line, and leave a one-line command bare."),
        ("start_line", "Start line", "Eleven lines from the middle of app/dashboard/page.tsx, numbered 995 to 1005. `start_line` sets the first number, and the gutter widens to fit four digits. Use it when the numbers should match the file, as in a stack trace or a review comment."),
        ("wrap", "Wrap", "The same long model error twice, first scrolling sideways, then wrapped. Lines scroll by default, which keeps the indentation of code intact. Wrap prose-like output such as error messages, where scrolling would hide the end of the sentence."),
        ("highlighted_lines", "Highlighted lines", "A numbered config object with its two experimental flags tinted, by rendering each line as a CodeBlockLine and setting `variant` to Highlighted on those two. Point at the few lines the surrounding text talks about; a block where every line is tinted points at nothing."),
        ("diff", "Diff", "A change to components/greeting.tsx, with one line removed and three added. Removed and Added tint a line and put a − or + in the gutter, outside any selection. The demo reads each marker off the first character of a patch row, and its copy button copies the patch itself."),
        ("height", "Height", "Forty request logs in a block capped by max-h-48 on CodeBlockContent, so they scroll inside its border. The scroll-fade utility fades the edges that have more to show: sideways by default, and up and down too with scroll-fade-y, as here."),
        ("show_more", "Show more", "A 34-line components/chat.tsx cut off at max-h-64, with a Show more button in CodeBlockFooter. The demo holds `expanded`, drops the cap once it's set, and gives the button aria-expanded and aria-controls pointing at the content's id. Use it for a long file in a chat message."),
        ("max_height", "Max height", "The same file, but Show more raises the cap to max-h-96 instead of removing it, and the content scrolls inside the block with faded edges. Raise the cap when the whole file could take over the page, such as in a narrow chat column."),
        ("size", "Size", "The same install output at both sizes. Sm tightens the padding and sets the code in text-xs, for tool output that sits beside other content. Keep the default size when the code is the point of the page."),
        ("destructive", "Destructive", "A stack trace for a failed render, titled Error. The Destructive variant draws the edge, the title and the text in the destructive color, so a failure reads as one at a glance. Still name what failed in the title, since color says nothing to a screen reader."),
        ("trace", "Trace output", "Expand an activity step to inspect and copy a bounded terminal log."),
        ("message", "Code in a message", "Place a highlighted Rust snippet between two paragraphs of a message."),
        ("markdown", "Markdown code fences", "Render fenced code as a CodeBlock and keep inline code inside the surrounding text."),
        ("tabs", "Tabs", "Three files of one change in Tabs, with a CodeBlock in each panel. The tab shows the file name and the block's title its full path. Use tabs when people read the files one at a time, and stack the blocks when they need to compare two."),
        ("typeset", "Typeset", "A heading, two paragraphs and a numbered block inside a Prose article, where the block keeps its own styles and gets the same space above as a paragraph. Prose's rules skip the code inside the block, so it needs no class to opt out."),
        ("rtl", "RTL", "Compare the Arabic and Hebrew prose and terminal heading. The highlighted source stays in left-to-right code order."),
        ("syntax_highlighting", "Syntax highlighting", "A weather tool's JSON result, colored. `highlight(code, lang)` returns one view per line, and each goes inside a CodeBlockLine. Every token is a span with a class on a CSS variable, such as text-(--th-string), so the colors come from your theme."),
        ("languages", "Languages", "A CSS file, a Python function and a plain-text note, each through its own call to `highlight()`. text isn't a language the highlighter knows, so the note comes back as plain lines with no error."),
        ("terminal_output", "Terminal output", "A test run with green passes, a red failure and dim test counts. Passing \"ansi\" turns escape codes into classes: the 16 terminal colors as text or background, 256-color and RGB codes mapped to the nearest of those, plus bold, dim, italic, underline, strikethrough and inverse. Colors don't carry over to the next line, and the copy button copies the text through `strip_ansi`."),
        ("streaming", "Streaming", "Press Replay to watch five blocks written three characters at a time: a hook, an install command, a diff, a route with highlighted lines and an env file. Each copy button stays disabled until its block is complete, and the lines are colored again on every update."),
    ],
    demo_source: include_str!("code_block.rs"),
    render,
    api: &[
        (
            "CodeBlock",
            &[
                ("size", "CodeBlockSize", "Default", "Default or Sm: tighter padding and text-xs."),
                ("variant", "CodeBlockVariant", "Default", "Default or Destructive."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("CodeBlockWriting", &[
            ("code", "String", "required", "Highlighted source to write."),
            ("language", "String", "rust", "Syntax highlighting language."),
            ("replay", "Option<Signal<u32>>", "None", "Increment to replay."),
            ("on_done", "Option<Callback<()>>", "None", "Runs when the text is complete."),
            ("delay_ms", "u32", "0", "Waits this long before each run."),
            ("duration_ms", "Option<u32>", "None", "Fits the typing into this duration."),
            ("writing", "Signal<bool>", "true", "Types the source when enabled and reveals it immediately when disabled."),
            ("cursor", "Signal<bool>", "true", "Shows the typing caret."),
            ("cadence", "Signal<WritingCadence>", "Natural", "Uses punctuation pauses or evenly spaced characters."),
            ("trigger", "Trigger", "Mount", "Optionally waits for the writing area to scroll into view."),
        ]),
        ("CodeBlockHeader / CodeBlockTitle / CodeBlockActions / CodeBlockFooter", &[("class", "String", "\"\"", "Extra classes.")]),
        (
            "CodeBlockCopyButton",
            &[
                ("value", "Signal<String>", "—", "What it copies."),
                ("disabled", "MaybeProp<bool>", "false", "Blocks it, such as while the code streams in."),
                ("animated", "bool", "false", "Crossfades the copy, success and failure icons."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "CodeBlockContent",
            &[
                ("code", "Option<Signal<String>>", "None", "Plain text, instead of CodeBlockLine children."),
                ("line_numbers", "bool", "false", "Numbers each line."),
                ("start_line", "i32", "1", "The first line's number."),
                ("wrap", "Signal<bool>", "false", "Wraps long lines instead of scrolling."),
                ("id", "Option<String>", "None", "For aria-controls on a Show more button."),
                ("class", "Signal<String>", "\"\"", "Extra classes, such as a max height."),
            ],
        ),
        ("CodeBlockLine", &[("variant", "LineVariant", "Default", "Default, Highlighted, Added or Removed."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "highlight / lines_of / strip_ansi",
            &[
                ("highlight(code, lang)", "Vec<AnyView>", "—", "One colored line per line; lang is a name, an extension or \"ansi\"."),
                ("lines_of(code)", "Vec<String>", "—", "The plain lines, blank ones kept as \"\\n\"."),
                ("strip_ansi(src)", "String", "—", "The text without escape codes."),
            ],
        ),
    ],
};

demos!(
    hero, animated, basic, header, actions, floating_actions, line_numbers, start_line, wrap, highlighted_lines, diff, height, show_more, max_height, size,
    destructive, trace, tabs, message, typeset, rtl, syntax_highlighting, languages, terminal_output, streaming, markdown
);

// <trace>
fn trace() -> impl IntoView {
    const LOG: &str = "Checking asset manifest\n48 filenames validated\nTwo optional previews skipped\nReport ready: output/asset-check.txt";
    view! {
        <Trace label="Asset verification" class="max-w-lg">
            <TraceStep title="Check asset manifest" status=TraceStatus::Completed>
                <CodeBlock size=CodeBlockSize::Sm>
                    <CodeBlockHeader>
                        <CodeBlockTitle>"Asset check output"</CodeBlockTitle>
                        <CodeBlockActions><CodeBlockCopyButton value=LOG /></CodeBlockActions>
                    </CodeBlockHeader>
                    <CodeBlockContent code=LOG wrap=true class="max-h-48" />
                </CodeBlock>
            </TraceStep>
        </Trace>
    }
}
// </trace>

// <message>
fn message() -> impl IntoView {
    const CODE: &str = "fn minutes(hours: u32) -> u32 {\n    hours * 60\n}";
    view! {
        <Message class="w-full max-w-lg">
            <MessageContent>
                <div class="grid min-w-0 gap-3 rounded-xl border bg-card p-3 text-sm">
                    <p>"Use a small conversion function so the duration stays consistent."</p>
                    <CodeBlock size=CodeBlockSize::Sm>
                        <CodeBlockHeader>
                            <CodeBlockTitle>"duration.rs"</CodeBlockTitle>
                            <CodeBlockActions><CodeBlockCopyButton value=CODE /></CodeBlockActions>
                        </CodeBlockHeader>
                        <CodeBlockContent>
                            {highlight(CODE, "rust").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                        </CodeBlockContent>
                    </CodeBlock>
                    <p>"Pass the returned minutes to your time picker."</p>
                </div>
            </MessageContent>
        </Message>
    }
}
// </message>

// <markdown>
fn markdown() -> impl IntoView {
    const MARKDOWN: &str = "The `workshop` profile sets the room and capacity.\n```json\n{\n  \"room\": \"studio\",\n  \"capacity\": 12\n}\n```\nSave the file as `schedule.json`.";
    view! {
        <article class="grid w-full max-w-lg gap-3 text-sm">
            {MARKDOWN.split("\n```").enumerate().filter_map(|(index, section)| {
                if index % 2 == 0 {
                    let prose = section.trim();
                    (!prose.is_empty()).then(|| view! {
                        <p>
                            {prose.split('`').enumerate().map(|(index, text)| {
                                if index % 2 == 0 { text.into_any() }
                                else { view! { <code class="rounded bg-muted px-1 font-mono">{text}</code> }.into_any() }
                            }).collect_view()}
                        </p>
                    }.into_any())
                } else {
                    let (language, code) = section.split_once('\n')?;
                    Some(view! {
                        <CodeBlock size=CodeBlockSize::Sm>
                            <CodeBlockHeader>
                                <CodeBlockTitle>{language}</CodeBlockTitle>
                                <CodeBlockActions><CodeBlockCopyButton value=code /></CodeBlockActions>
                            </CodeBlockHeader>
                            <CodeBlockContent>
                                {highlight(code, language).into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                            </CodeBlockContent>
                        </CodeBlock>
                    }.into_any())
                }
            }).collect_view()}
        </article>
    }
}
// </markdown>

/// An inline icon for a title or a button.
fn glyph(d: &'static str) -> impl IntoView {
    view! { <Icon d=d /> }
}

/// Saves `value` as a file, through a link the browser clicks.
fn download(value: &str, filename: &str) {
    use leptos::wasm_bindgen::JsCast;
    let parts = web_sys::js_sys::Array::of1(&value.into());
    let props = web_sys::BlobPropertyBag::new();
    props.set_type("text/plain");
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &props) else { return };
    let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob) else { return };
    if let Some(link) = document().create_element("a").ok().and_then(|a| a.dyn_into::<web_sys::HtmlAnchorElement>().ok()) {
        link.set_href(&url);
        link.set_download(filename);
        link.click();
    }
    let _ = web_sys::Url::revoke_object_url(&url);
}

/// A ghost icon button for the header.
fn tool(label: &'static str, d: &'static str, on: impl Fn() + 'static) -> impl IntoView {
    view! {
        <Button attr:aria-label=label on:click=move |_| on() size=Size::IconXs variant=Variant::Ghost>
            {glyph(d)}
        </Button>
    }
}

// <hero>
const ROUTE: &str = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()

  const result = streamText({
    model: "anthropic/claude-sonnet-4.5",
    system: "You are a helpful assistant. Answer in one short paragraph.",
    messages,
  })

  return result.toUIMessageStreamResponse()
}"#;

fn hero() -> impl IntoView {
    let wrap = RwSignal::new(false);
    view! {
        <div class="w-full max-w-lg">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>{glyph(crate::icons::FILE_CODE)}"app/api/chat/route.ts"</CodeBlockTitle>
                    <CodeBlockActions>
                        <Button
                            attr:aria-label="Wrap lines"
                            attr:aria-pressed=move || wrap.get().to_string()
                            class="aria-pressed:text-foreground"
                            on:click=move |_| wrap.update(|w| *w = !*w)
                            size=Size::IconXs
                            variant=Variant::Ghost
                        >
                            {glyph(crate::icons::WRAP_TEXT)}
                        </Button>
                        {tool("Download", crate::icons::DOWNLOAD, || download(ROUTE, "route.ts"))}
                        <CodeBlockCopyButton value=ROUTE />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent line_numbers=true wrap=wrap>
                    {highlight(ROUTE, "ts")
                        .into_iter()
                        .enumerate()
                        .map(|(i, line)| {
                            let variant = if (5..=9).contains(&i) { LineVariant::Highlighted } else { LineVariant::Default };
                            view! { <CodeBlockLine variant=variant>{line}</CodeBlockLine> }
                        })
                        .collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    let output = "$ pnpm build
> next build

 ✓ Compiled successfully in 4.2s
 ✓ Generating static pages (12/12)

Route (app)                Size  First Load JS
┌ ○ /                    1.9 kB         112 kB
├ ○ /_not-found           993 B         103 kB
└ ƒ /api/chat             141 B         102 kB";
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockContent code=output />
            </CodeBlock>
        </div>
    }
}
// </basic>

// <header>
fn header() -> impl IntoView {
    let command = "pnpm add ai @ai-sdk/react zod";
    let output = format!("$ {command}\nPackages: +14\nProgress: resolved 412, reused 398, downloaded 14, added 14, done\nDone in 2.8s using pnpm v10.18.0");
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>{glyph(crate::icons::TERMINAL)}"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=command />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent code=output />
            </CodeBlock>
        </div>
    }
}
// </header>

// <actions>
const LINT: &str = "$ pnpm lint
apps/web/components/message-list.tsx
  18:22  error  'messages' is possibly 'undefined'. Add a guard before calling map  @typescript-eslint/no-unsafe-call
  42:7   warning  React Hook React.useEffect has a missing dependency: 'scrollToBottom'  react-hooks/exhaustive-deps

✖ 2 problems (1 error, 1 warning)";

fn actions() -> impl IntoView {
    let wrap = RwSignal::new(true);
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>{glyph(crate::icons::TERMINAL)}"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <Button
                            attr:aria-label="Wrap lines"
                            attr:aria-pressed=move || wrap.get().to_string()
                            class="aria-pressed:text-foreground"
                            on:click=move |_| wrap.update(|w| *w = !*w)
                            size=Size::IconXs
                            variant=Variant::Ghost
                        >
                            {glyph(crate::icons::WRAP_TEXT)}
                        </Button>
                        {tool("Download", crate::icons::DOWNLOAD, || download(LINT, "lint.log"))}
                        <CodeBlockCopyButton value=LINT />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent code=LINT wrap=wrap />
            </CodeBlock>
        </div>
    }
}
// </actions>

// <floating_actions>
fn floating_actions() -> impl IntoView {
    let output = "$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
dependencies:
+ @ai-sdk/react 3.0.12
+ ai 6.0.12
+ zod 4.1.12
Done in 2.8s using pnpm v10.18.0";
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockActions>
                    <CodeBlockCopyButton value=output />
                </CodeBlockActions>
                <CodeBlockContent code=output />
            </CodeBlock>
        </div>
    }
}
// </floating_actions>

// <line_numbers>
fn line_numbers() -> impl IntoView {
    let code = r#"{
  "name": "chat",
  "private": true,
  "scripts": {
    "dev": "next dev",
    "build": "next build"
  }
}"#;
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockContent code=code line_numbers=true />
            </CodeBlock>
        </div>
    }
}
// </line_numbers>

// <start_line>
fn start_line() -> impl IntoView {
    let code = r#"  if (!session) {
    redirect("/login")
  }

  const projects = await db.project.findMany({
    where: { ownerId: session.user.id },
    orderBy: { updatedAt: "desc" },
  })

  return <ProjectList projects={projects} />
}"#;
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"app/dashboard/page.tsx"</CodeBlockTitle>
                </CodeBlockHeader>
                <CodeBlockContent line_numbers=true start_line=995>
                    {highlight(code, "tsx").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </start_line>

// <wrap>
fn wrap() -> impl IntoView {
    let output = r#"Error: The model "anthropic/claude-sonnet-4.5" returned an error: Request too large. The prompt is 212,431 tokens and the context window is 200,000 tokens. Remove some messages or summarize the conversation and try again."#;
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            <CodeBlock>
                <CodeBlockContent code=output />
            </CodeBlock>
            <CodeBlock>
                <CodeBlockContent code=output wrap=true />
            </CodeBlock>
        </div>
    }
}
// </wrap>

// <highlighted_lines>
fn highlighted_lines() -> impl IntoView {
    let code = r#"export default {
  experimental: {
    reactCompiler: true,
    viewTransition: true,
  },
  images: {
    remotePatterns: [{ hostname: "avatars.githubusercontent.com" }],
  },
}"#;
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockContent line_numbers=true>
                    {lines_of(code)
                        .into_iter()
                        .enumerate()
                        .map(|(i, line)| {
                            let variant = if [2, 3].contains(&i) { LineVariant::Highlighted } else { LineVariant::Default };
                            view! { <CodeBlockLine variant=variant>{line}</CodeBlockLine> }
                        })
                        .collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </highlighted_lines>

// <diff>
/// A patch row's marker: + added, - removed, a space for context.
fn marker(row: &str) -> LineVariant {
    match row.chars().next() {
        Some('+') => LineVariant::Added,
        Some('-') => LineVariant::Removed,
        _ => LineVariant::Default,
    }
}

fn diff() -> impl IntoView {
    let patch = r#" export function Greeting({ name }: { name: string }) {
-  return <p>Hello, {name}</p>
+  return <p className="text-sm text-muted-foreground">
+    Hello, {name}!
+  </p>
 }"#;
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"components/greeting.tsx"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=patch />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent>
                    {patch.split('\n').map(|row| view! { <CodeBlockLine variant=marker(row)>{row.get(1..).unwrap_or("").to_string()}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </diff>

// <height>
fn height() -> impl IntoView {
    let logs = (0..40).map(|i| format!("[{:02}] GET /api/chat 200 in {}ms", i + 1, 12 + (i * 7) % 40)).collect::<Vec<_>>().join("\n");
    let copy = logs.clone();
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"Logs"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=copy />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent class="scroll-fade-y max-h-48" code=logs />
            </CodeBlock>
        </div>
    }
}
// </height>

// <show_more>
const CHAT: &str = r#""use client"

import * as React from "react"
import { useChat } from "@ai-sdk/react"

import { Button } from "@/components/ui/button"
import { Input } from "@/components/ui/input"

export function Chat() {
  const [input, setInput] = React.useState("")
  const { messages, sendMessage, status } = useChat()

  return (
    <div className="flex flex-col gap-4">
      {messages.map((message) => (
        <div key={message.id}>
          {message.parts.map((part, index) =>
            part.type === "text" ? <p key={index}>{part.text}</p> : null
          )}
        </div>
      ))}
      <form
        onSubmit={(event) => {
          event.preventDefault()
          sendMessage({ text: input })
          setInput("")
        }}
      >
        <Input value={input} onChange={(event) => setInput(event.target.value)} />
        <Button disabled={status !== "ready"}>Send</Button>
      </form>
    </div>
  )
}"#;

/// The file, capped by `class` until `expanded` swaps in `open`.
fn capped(id: &'static str, open: &'static str) -> impl IntoView {
    let expanded = RwSignal::new(false);
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"components/chat.tsx"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=CHAT />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent
                    class=Signal::derive(move || if expanded.get() { open.to_string() } else { "scroll-fade-y max-h-64 overflow-y-hidden".to_string() })
                    id=id
                    line_numbers=true
                >
                    {highlight(CHAT, "tsx").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
                <CodeBlockFooter class="justify-center">
                    <Button
                        attr:aria-controls=id
                        attr:aria-expanded=move || expanded.get().to_string()
                        on:click=move |_| expanded.update(|e| *e = !*e)
                        size=Size::Xs
                        variant=Variant::Ghost
                    >
                        <span class="flex transition-transform in-aria-expanded:rotate-180 [&_svg]:size-3.5">{glyph(crate::icons::CHEVRON_DOWN)}</span>
                        {move || if expanded.get() { "Show less" } else { "Show more" }}
                    </Button>
                </CodeBlockFooter>
            </CodeBlock>
        </div>
    }
}

fn show_more() -> impl IntoView {
    capped("code-block-show-more", "")
}
// </show_more>

// <max_height>
fn max_height() -> impl IntoView {
    let expanded = RwSignal::new(false);
    let id = "code-block-max-height";
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"components/chat.tsx"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=CHAT />
                    </CodeBlockActions>
                </CodeBlockHeader>
                // Show more raises the cap instead of removing it.
                <CodeBlockContent
                    class=Signal::derive(move || if expanded.get() { "scroll-fade-y max-h-96".to_string() } else { "scroll-fade-y max-h-64 overflow-y-hidden".to_string() })
                    id=id
                    line_numbers=true
                >
                    {highlight(CHAT, "tsx").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
                <CodeBlockFooter class="justify-center">
                    <Button
                        attr:aria-controls=id
                        attr:aria-expanded=move || expanded.get().to_string()
                        on:click=move |_| expanded.update(|e| *e = !*e)
                        size=Size::Xs
                        variant=Variant::Ghost
                    >
                        <span class="flex transition-transform in-aria-expanded:rotate-180 [&_svg]:size-3.5">{glyph(crate::icons::CHEVRON_DOWN)}</span>
                        {move || if expanded.get() { "Show less" } else { "Show more" }}
                    </Button>
                </CodeBlockFooter>
            </CodeBlock>
        </div>
    }
}
// </max_height>

// <size>
fn size() -> impl IntoView {
    let output = "$ pnpm add ai @ai-sdk/react zod
Progress: resolved 412, reused 398, downloaded 14, added 14, done
Done in 2.8s using pnpm v10.18.0";
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            {[CodeBlockSize::Default, CodeBlockSize::Sm]
                .map(|size| view! {
                    <CodeBlock size=size>
                        <CodeBlockHeader>
                            <CodeBlockTitle>{glyph(crate::icons::TERMINAL)}"Terminal"</CodeBlockTitle>
                            <CodeBlockActions>
                                <CodeBlockCopyButton value=output />
                            </CodeBlockActions>
                        </CodeBlockHeader>
                        <CodeBlockContent code=output wrap=true />
                    </CodeBlock>
                })
                .collect_view()}
        </div>
    }
}
// </size>

// <destructive>
fn destructive() -> impl IntoView {
    let error = "TypeError: Cannot read properties of undefined (reading 'map')
    at MessageList (components/message-list.tsx:18:22)
    at renderWithHooks (react-dom.development.js:16305:18)";
    view! {
        <div class="w-full max-w-md">
            <CodeBlock variant=CodeBlockVariant::Destructive>
                <CodeBlockHeader>
                    <CodeBlockTitle>"Error"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=error />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent code=error wrap=true />
            </CodeBlock>
        </div>
    }
}
// </destructive>

// <tabs>
fn tabs() -> impl IntoView {
    use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
    let files = [
        (
            "route",
            "ts",
            "app/api/chat/route.ts",
            r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()
  const result = streamText({ model: "anthropic/claude-sonnet-4.5", messages })

  return result.toUIMessageStreamResponse()
}"#,
        ),
        (
            "chat",
            "tsx",
            "components/chat.tsx",
            r#""use client"

import { useChat } from "@ai-sdk/react"

export function Chat() {
  const { messages } = useChat()

  return <MessageList messages={messages} />
}"#,
        ),
        ("env", "bash", ".env.local", "AI_GATEWAY_API_KEY=your-api-key"),
    ];
    view! {
        <Tabs class="w-full max-w-md" default_value="route">
            <TabsList>
                {files.map(|(id, _, title, _)| view! { <TabsTrigger value=id>{title.rsplit('/').next().unwrap_or(title)}</TabsTrigger> }).collect_view()}
            </TabsList>
            {files
                .map(|(id, lang, title, code)| view! {
                    <TabsContent value=id>
                        <CodeBlock>
                            <CodeBlockHeader>
                                <CodeBlockTitle>{title}</CodeBlockTitle>
                                <CodeBlockActions>
                                    <CodeBlockCopyButton value=code />
                                </CodeBlockActions>
                            </CodeBlockHeader>
                            <CodeBlockContent line_numbers=true>
                                {highlight(code, lang).into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                            </CodeBlockContent>
                        </CodeBlock>
                    </TabsContent>
                })
                .collect_view()}
        </Tabs>
    }
}
// </tabs>

// <typeset>
fn typeset() -> impl IntoView {
    use crate::ui::prose::Prose;
    let code = r#"import { streamText } from "ai"

export async function POST(request: Request) {
  const { messages } = await request.json()
  const result = streamText({ model: "anthropic/claude-sonnet-4.5", messages })

  return result.toUIMessageStreamResponse()
}"#;
    view! {
        <Prose class="w-full max-w-md">
            <h3>"Stream a response"</h3>
            <p>"Create a route handler that calls "<code>"streamText"</code>" and returns the stream to the client."</p>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>{glyph(crate::icons::FILE_CODE)}"app/api/chat/route.ts"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=code />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent line_numbers=true>
                    {highlight(code, "ts").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
            <p>"The "<code>"useChat"</code>" hook reads the stream on the client and renders the answer while it is written."</p>
        </Prose>
    }
}
// </typeset>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    let code = "trunk build --locked\ntrunk serve --locked";
    view! {
        <div class="flex w-full max-w-md flex-col gap-3 text-sm" dir="rtl">
            <p>{lang.text("ابنِ حزمة الويب، ثم شغّل خادم التطوير.", "בנו את חבילת הווב, ואז הפעילו את שרת הפיתוח.")}</p>
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>
                        <Icon d=crate::icons::TERMINAL attr:class="size-4" />
                        {lang.text("الطرفية", "מסוף")}
                    </CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=code />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent line_numbers=true>
                    {highlight(code, "bash").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </rtl>

// <syntax_highlighting>
fn syntax_highlighting() -> impl IntoView {
    let code = r#"{
  "location": "San Francisco",
  "temperature": 18,
  "unit": "celsius",
  "conditions": ["fog", "wind"]
}"#;
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>"getWeather output"</CodeBlockTitle>
                </CodeBlockHeader>
                <CodeBlockContent>
                    {highlight(code, "json").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </syntax_highlighting>

// <languages>
fn languages() -> impl IntoView {
    let samples = [
        ("css", "app/globals.css", "@import \"tailwindcss\";\n\n:root {\n  --radius: 0.625rem;\n}"),
        ("python", "main.py", "def greet(name: str) -> str:\n    return f\"Hello, {name}!\""),
        ("text", "notes.txt", "A language that is not in the list renders as plain text."),
    ];
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            {samples
                .map(|(lang, title, code)| view! {
                    <CodeBlock>
                        <CodeBlockHeader>
                            <CodeBlockTitle>{title}</CodeBlockTitle>
                        </CodeBlockHeader>
                        <CodeBlockContent>
                            {highlight(code, lang).into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                        </CodeBlockContent>
                    </CodeBlock>
                })
                .collect_view()}
        </div>
    }
}
// </languages>

// <terminal_output>
fn terminal_output() -> impl IntoView {
    let output = "$ pnpm test
\x1b[32m✓\x1b[39m src/format.test.ts \x1b[2m(4 tests)\x1b[22m
\x1b[32m✓\x1b[39m src/parse.test.ts \x1b[2m(7 tests)\x1b[22m
\x1b[31m✗\x1b[39m src/stream.test.ts \x1b[2m(3 tests | 1 failed)\x1b[22m

\x1b[31mAssertionError: expected 'hello' to be 'hello world'\x1b[39m

Tests  \x1b[31m1 failed\x1b[39m | \x1b[32m13 passed\x1b[39m (14)";
    view! {
        <div class="w-full max-w-md">
            <CodeBlock>
                <CodeBlockHeader>
                    <CodeBlockTitle>{glyph(crate::icons::TERMINAL)}"Terminal"</CodeBlockTitle>
                    <CodeBlockActions>
                        <CodeBlockCopyButton value=strip_ansi(output) />
                    </CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockContent wrap=true>
                    {highlight(output, "ansi").into_iter().map(|line| view! { <CodeBlockLine>{line}</CodeBlockLine> }).collect_view()}
                </CodeBlockContent>
            </CodeBlock>
        </div>
    }
}
// </terminal_output>

// <streaming>
/// One block of the stream: its code, language, title, and how its lines are marked.
struct Streamed {
    code: &'static str,
    lang: &'static str,
    title: Option<&'static str>,
    numbered: bool,
    diff: bool,
    highlight: &'static [usize],
}

const STREAM: [Streamed; 5] = [
    Streamed {
        code: "export function useDebounce<T>(value: T, delay = 300) {\n  const [debounced, setDebounced] = React.useState(value)\n\n  React.useEffect(() => {\n    const timeout = setTimeout(() => setDebounced(value), delay)\n    return () => clearTimeout(timeout)\n  }, [value, delay])\n\n  return debounced\n}",
        lang: "ts",
        title: Some("hooks/use-debounce.ts"),
        numbered: true,
        diff: false,
        highlight: &[],
    },
    Streamed { code: "pnpm dlx shadcn@latest add code-block", lang: "bash", title: None, numbered: false, diff: false, highlight: &[] },
    Streamed {
        code: " export function Search() {\n   const [query, setQuery] = React.useState(\"\")\n-  const results = useSearch(query)\n+  const debounced = useDebounce(query, 300)\n+  const results = useSearch(debounced)\n\n   return <SearchResults results={results} />\n }",
        lang: "tsx",
        title: Some("components/search.tsx"),
        numbered: true,
        diff: true,
        highlight: &[],
    },
    Streamed {
        code: "import { streamText } from \"ai\"\n\nexport async function POST(request: Request) {\n  const { messages } = await request.json()\n\n  const result = streamText({\n    model: \"anthropic/claude-sonnet-4.5\",\n    messages,\n  })\n\n  return result.toUIMessageStreamResponse()\n}",
        lang: "ts",
        title: Some("app/api/chat/route.ts"),
        numbered: true,
        diff: false,
        highlight: &[5, 6, 7, 8],
    },
    Streamed { code: "AI_GATEWAY_API_KEY=your-api-key", lang: "bash", title: Some(".env.local"), numbered: false, diff: false, highlight: &[] },
];

fn streaming() -> impl IntoView {
    let total: usize = STREAM.iter().map(|b| b.code.len()).sum();
    let length = RwSignal::new(total);
    // Three more characters every frame or so, until the stream is complete.
    Effect::new(move |_| {
        if length.get() < total {
            set_timeout(move || length.update(|l| *l = (*l + 3).min(total)), std::time::Duration::from_millis(16));
        }
    });
    let mut offset = 0;
    let blocks = STREAM
        .iter()
        .map(|block| {
            let start = offset;
            offset += block.code.len();
            // The part of this block streamed so far, cut on a character boundary.
            let shown = Memo::new(move |_| {
                let n = length.get().saturating_sub(start).min(block.code.len());
                let n = (0..=n).rev().find(|&i| block.code.is_char_boundary(i)).unwrap_or(0);
                block.code[..n].to_string()
            });
            let source = Memo::new(move |_| {
                let s = shown.get();
                if block.diff { s.split('\n').map(|row| row.get(1..).unwrap_or("")).collect::<Vec<_>>().join("\n") } else { s }
            });
            move || {
                (!shown.with(String::is_empty)).then(|| {
                    view! {
                        <CodeBlock>
                            {block.title.map(|title| view! {
                                <CodeBlockHeader>
                                    <CodeBlockTitle>{title}</CodeBlockTitle>
                                    <CodeBlockActions>
                                        <CodeBlockCopyButton disabled=Signal::derive(move || shown.with(|s| s.len() < block.code.len())) value=source />
                                    </CodeBlockActions>
                                </CodeBlockHeader>
                            })}
                            <CodeBlockContent line_numbers=block.numbered>
                                {move || {
                                    let rows: Vec<String> = shown.get().split('\n').map(String::from).collect();
                                    highlight(&source.get(), block.lang)
                                        .into_iter()
                                        .enumerate()
                                        .map(|(i, line)| {
                                            let variant = if block.diff {
                                                rows.get(i).map_or(LineVariant::Default, |r| marker(r))
                                            } else if block.highlight.contains(&i) {
                                                LineVariant::Highlighted
                                            } else {
                                                LineVariant::Default
                                            };
                                            view! { <CodeBlockLine variant=variant>{line}</CodeBlockLine> }
                                        })
                                        .collect_view()
                                }}
                            </CodeBlockContent>
                        </CodeBlock>
                    }
                })
            }
        })
        .collect_view();
    view! {
        <div class="flex w-full max-w-md flex-col gap-4">
            {blocks}
            <div class="self-start">
                <Button disabled=Signal::derive(move || length.get() < total) on:click=move |_| length.set(0) size=Size::Sm variant=Variant::Outline>
                    {glyph(crate::icons::ROTATE_CCW)}
                    "Replay"
                </Button>
            </div>
        </div>
    }
}
// </streaming>

// <animated>
fn animated() -> impl IntoView {
    let replay = RwSignal::new(0_u32);
    let finished = RwSignal::new(false);
    let writing = RwSignal::new(true);
    let cursor = RwSignal::new(true);
    let cadence = RwSignal::new(WritingCadence::Natural);
    let code = "fn main() {\n    let projects = [\"Atlas\", \"Harbor\", \"Orbit\"];\n    for project in projects {\n        println!(\"{project} is ready.\");\n    }\n}";
    view! {
        <div class="grid w-full max-w-md justify-items-start gap-3">
            <CodeBlock class="w-full">
                <CodeBlockHeader>
                    <CodeBlockTitle>"main.rs"</CodeBlockTitle>
                    <CodeBlockActions><CodeBlockCopyButton value=code animated=true /></CodeBlockActions>
                </CodeBlockHeader>
                <CodeBlockWriting code=code replay=replay delay_ms=300 duration_ms=1900_u32
                    writing=writing cursor=cursor cadence=cadence trigger=Trigger::View
                    on_done=move |_| finished.set(true) />
            </CodeBlock>
            <div class="flex flex-wrap gap-2">
                <Button size=Size::Sm variant=Variant::Outline disabled=Signal::derive(move || !finished.get() || !writing.get())
                    on:click=move |_| { finished.set(false); replay.update(|run| *run += 1); }>"Replay writing"</Button>
                <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || writing.get().to_string()
                    on:click=move |_| { finished.set(false); writing.update(|value| *value = !*value); }>"Writing"</Button>
                <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || cursor.get().to_string()
                    on:click=move |_| cursor.update(|value| *value = !*value)>"Cursor"</Button>
                <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (cadence.get() == WritingCadence::Even).to_string()
                    on:click=move |_| {
                        finished.set(false);
                        cadence.update(|value| *value = if *value == WritingCadence::Even { WritingCadence::Natural } else { WritingCadence::Even });
                    }>"Even cadence"</Button>
            </div>
        </div>
    }
}
// </animated>
