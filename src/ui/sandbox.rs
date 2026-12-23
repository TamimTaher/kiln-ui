//! A small playground: HTML, CSS and JavaScript files in an editor, the
//! page they make in a sandboxed frame, and a console for what its scripts
//! log. It runs the files as the browser does, with no bundler and no
//! packages.

use super::button::{Button, Size, Variant};
use super::class::merge;
use super::code_editor::{CodeEditor, CodeEditorContent};
use super::tabs::{Tabs, TabsContent, TabsList, TabsTrigger, TabsVariant};
use leptos::ev;
use leptos::prelude::*;
use std::time::Duration;

/// The project: each file's path (`/index.html`, `styles.css`) and its
/// code, in order.
pub type SandboxFiles = Vec<(String, String)>;

/// Files from a list of paths and code.
pub fn sandbox_files(list: &[(&str, &str)]) -> SandboxFiles {
    list.iter().map(|(path, code)| (path.to_string(), code.to_string())).collect()
}

/// A `console` method the preview reports.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SandboxLogLevel {
    Debug,
    Error,
    Info,
    Log,
    Warn,
}

impl SandboxLogLevel {
    fn from_name(name: &str) -> Self {
        match name {
            "debug" => Self::Debug,
            "error" => Self::Error,
            "info" => Self::Info,
            "warn" => Self::Warn,
            _ => Self::Log,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Error => "error",
            Self::Info => "info",
            Self::Log => "log",
            Self::Warn => "warn",
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
struct Log {
    id: u32,
    level: SandboxLogLevel,
    text: String,
}

/// The console keeps this many lines, dropping the oldest.
const LOG_LIMIT: usize = 200;

#[derive(Clone, Copy)]
struct Ctx {
    files: RwSignal<SandboxFiles>,
    chosen: RwSignal<String>,
    /// The files as the preview last ran them.
    run_files: RwSignal<SandboxFiles>,
    /// How many times the preview was run by hand: a new document each time.
    run: RwSignal<u32>,
    logs: RwSignal<Vec<Log>>,
    count: StoredValue<u32>,
    on_change: Option<Callback<SandboxFiles>>,
}

impl Ctx {
    /// The file shown: the one chosen while it's there, else the first.
    fn active(self) -> String {
        let chosen = self.chosen.get();
        self.files.with(|files| if files.iter().any(|(p, _)| *p == chosen) { chosen } else { files.first().map(|(p, _)| p.clone()).unwrap_or_default() })
    }

    fn update_file(self, path: &str, code: String) {
        self.files.update(|files| {
            if let Some(file) = files.iter_mut().find(|(p, _)| p == path) {
                file.1 = code;
            }
        });
        if let Some(cb) = self.on_change {
            cb.run(self.files.get_untracked());
        }
    }

    fn add_log(self, level: SandboxLogLevel, text: String) {
        let id = self.count.get_value() + 1;
        self.count.set_value(id);
        self.logs.update(|logs| {
            if logs.len() >= LOG_LIMIT {
                logs.drain(..=logs.len() - LOG_LIMIT);
            }
            logs.push(Log { id, level, text });
        });
    }

    fn refresh(self) {
        self.run_files.set(self.files.get_untracked());
        self.run.update(|r| *r += 1);
        self.logs.set(Vec::new());
    }
}

fn ctx() -> Ctx {
    expect_context::<Ctx>()
}

/// A path without its leading `/` or `./`: how a page links to it.
fn name_of(path: &str) -> &str {
    path.strip_prefix("./").or_else(|| path.strip_prefix('/')).unwrap_or(path)
}

fn ext(path: &str) -> String {
    path.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default()
}

/// Each file's language, by extension: what the editor colors.
fn language_of(path: &str) -> String {
    match ext(path).as_str() {
        "mjs" => "js".into(),
        "htm" | "svg" => "html".into(),
        e => e.into(),
    }
}

/// Runs in the preview before the page's own code: each console call,
/// uncaught error and unhandled rejection is posted to the page around it.
const CONSOLE_BRIDGE: &str = r#"<script>(() => {
  const format = (value) => {
    if (typeof value === "string") return value;
    if (value instanceof Error) return value.name + ": " + value.message;
    try { return JSON.stringify(value) ?? String(value); } catch { return String(value); }
  };
  const send = (level, args) => parent.postMessage({ source: "sandbox-console", level, text: args.map(format).join(" ") }, "*");
  for (const level of ["log", "info", "warn", "error", "debug"]) {
    const original = console[level].bind(console);
    console[level] = (...args) => { send(level, args); original(...args); };
  }
  addEventListener("error", (event) => send("error", [event.message]));
  addEventListener("unhandledrejection", (event) => send("error", ["Uncaught (in promise)", event.reason]));
})();</script>"#;

/// Where `needle` (lowercase) next appears in `hay`, ignoring ASCII case.
fn find_ci(hay: &str, needle: &str, from: usize) -> Option<usize> {
    hay.get(from..)?.to_ascii_lowercase().find(needle).map(|at| at + from)
}

/// `code` with `</tag` escaped, so it can't close the element it's put in.
fn escape_close(code: &str, tag: &str) -> String {
    let close = format!("</{tag}");
    let mut out = String::with_capacity(code.len());
    let mut rest = code;
    while let Some(at) = find_ci(rest, &close, 0) {
        out.push_str(&rest[..at]);
        out.push_str(&format!("<\\/{tag}"));
        rest = &rest[at + close.len()..];
    }
    out.push_str(rest);
    out
}

/// The value of `name="..."` in a tag's attributes.
fn attr<'a>(tag: &'a str, name: &str) -> Option<(usize, usize, &'a str)> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(at) = lower[from..].find(&format!("{name}=")).map(|a| a + from) {
        let starts_word = at == 0 || lower.as_bytes()[at - 1].is_ascii_whitespace();
        let quote = tag.as_bytes().get(at + name.len() + 1).copied();
        if starts_word && matches!(quote, Some(b'"' | b'\'')) {
            let open = at + name.len() + 2;
            let close = tag[open..].find(quote.unwrap() as char)? + open;
            return Some((at, close + 1, &tag[open..close]));
        }
        from = at + 1;
    }
    None
}

/// The preview's document: the first HTML file (or an empty page), with
/// each stylesheet and script it links inlined, the files it doesn't link
/// added (CSS to the head, JavaScript to the end of the body, a `.mjs` file
/// as a module) and the console bridge first. `run` makes each run by hand
/// a new document.
fn document_of(files: &SandboxFiles, run: u32) -> String {
    let code = |name: &str| files.iter().find(|(p, _)| name_of(p) == name_of(name)).map(|(_, c)| c.as_str());
    let mut linked: Vec<String> = Vec::new();
    let style = |name: &str| format!("<style>{}</style>", escape_close(code(name).unwrap_or(""), "style"));
    let script = |attrs: &str, name: &str| format!("<script{attrs}>{}</script>", escape_close(code(name).unwrap_or(""), "script"));
    let page = files.iter().find(|(p, _)| matches!(ext(p).as_str(), "html" | "htm")).map(|(_, c)| c.clone());
    let mut html = page.unwrap_or_else(|| "<!doctype html><head></head><body></body>".to_string());

    // `<link href="x.css">` becomes the stylesheet itself.
    let mut from = 0;
    while let Some(at) = find_ci(&html, "<link", from) {
        let Some(end) = html[at..].find('>').map(|e| at + e + 1) else { break };
        let tag = html[at..end].to_string();
        match attr(&tag, "href").map(|(_, _, href)| href.to_string()) {
            Some(href) if href.to_ascii_lowercase().ends_with(".css") && code(&href).is_some() => {
                let inlined = style(&href);
                linked.push(name_of(&href).to_string());
                html.replace_range(at..end, &inlined);
                from = at + inlined.len();
            }
            _ => from = end,
        }
    }
    // `<script src="x.js"></script>` becomes the script itself.
    let mut from = 0;
    while let Some(at) = find_ci(&html, "<script", from) {
        let Some(open_end) = html[at..].find('>').map(|e| at + e + 1) else { break };
        let tag = html[at..open_end - 1].to_string();
        let after = &html[open_end..];
        let gap = after.len() - after.trim_start().len();
        let closes = after.trim_start().to_ascii_lowercase().starts_with("</script>");
        match attr(&tag, "src") {
            Some((s, e, src)) if closes && code(src).is_some() => {
                let attrs = format!("{}{}", tag["<script".len()..s].trim_end(), &tag[e..]);
                let inlined = script(&attrs, src);
                linked.push(name_of(src).to_string());
                let end = open_end + gap + "</script>".len();
                html.replace_range(at..end, &inlined);
                from = at + inlined.len();
            }
            _ => from = open_end,
        }
    }
    let rest: Vec<&(String, String)> = files.iter().filter(|(p, _)| !linked.iter().any(|l| l == name_of(p))).collect();
    let head = format!(
        "{CONSOLE_BRIDGE}{}",
        rest.iter().filter(|(p, _)| ext(p) == "css").map(|(p, _)| style(p)).collect::<String>()
    );
    let tail = format!(
        "{}<!-- run {run} -->",
        rest.iter()
            .filter(|(p, _)| matches!(ext(p).as_str(), "js" | "mjs"))
            .map(|(p, _)| script(if ext(p) == "mjs" { " type=\"module\"" } else { "" }, p))
            .collect::<String>()
    );
    match find_ci(&html, "<head", 0).and_then(|at| html[at..].find('>').map(|e| at + e + 1)) {
        Some(after) => html.insert_str(after, &head),
        None => html.insert_str(0, &head),
    }
    match find_ci(&html, "</body>", 0) {
        Some(at) => html.insert_str(at, &tail),
        None => html.push_str(&tail),
    }
    html
}

/// Holds the files and draws the bordered box around the parts.
#[component]
pub fn SandboxProvider(
    /// The files, when you hold them.
    #[prop(optional)]
    files: Option<RwSignal<SandboxFiles>>,
    /// The files when it starts, when it holds them.
    #[prop(optional)]
    default_files: SandboxFiles,
    /// Called with every file after each edit.
    #[prop(optional, into)]
    on_files_change: Option<Callback<SandboxFiles>>,
    /// The file the editor opens on; the first when unset.
    #[prop(optional, into)]
    default_active_file: String,
    /// How long the preview waits after the last edit, in milliseconds.
    #[prop(default = 500)]
    delay: u64,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let files = files.unwrap_or_else(|| RwSignal::new(default_files));
    let c = Ctx {
        files,
        chosen: RwSignal::new(default_active_file),
        run_files: RwSignal::new(files.get_untracked()),
        run: RwSignal::new(0),
        logs: RwSignal::new(Vec::new()),
        count: StoredValue::new(0),
        on_change: on_files_change,
    };
    provide_context(c);
    // Edits run once typing pauses; each run starts with a clean console.
    let timer = StoredValue::new(None::<TimeoutHandle>);
    Effect::new(move |_| {
        let current = files.get();
        if let Some(t) = timer.get_value() {
            t.clear();
        }
        if c.run_files.with_untracked(|r| *r == current) {
            return;
        }
        let handle = set_timeout_with_handle(
            move || {
                let _ = c.run_files.try_set(current);
                let _ = c.logs.try_set(Vec::new());
            },
            Duration::from_millis(delay),
        );
        timer.set_value(handle.ok());
    });
    view! {
        <div
            class=merge(
                "@container/sandbox flex min-h-0 w-full min-w-0 flex-col overflow-hidden rounded-[14px] border bg-card text-sm text-foreground shadow-xs",
                &class,
            )
            data-slot="sandbox"
        >
            {children()}
        </div>
    }
}

/// Its parts side by side, stacked when the sandbox is narrower than 42rem.
#[component]
pub fn SandboxLayout(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            class=merge(
                "flex min-h-0 flex-1 flex-col *:not-first:border-t @2xl/sandbox:flex-row @2xl/sandbox:*:not-first:border-s @2xl/sandbox:*:not-first:border-t-0",
                &class,
            )
            data-slot="sandbox-layout"
        >
            {children()}
        </div>
    }
}

/// Tabs for the sandbox's views. Every panel stays mounted, so the preview
/// keeps running, and logging, while another tab shows.
#[component]
pub fn SandboxTabs(
    #[prop(optional)] value: Option<RwSignal<String>>,
    #[prop(optional, into)] default_value: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Tabs attr:data-slot="sandbox-tabs" class=merge("min-h-0 flex-1 gap-0", &class) value=value.unwrap_or_else(|| RwSignal::new(default_value))>
            {children()}
        </Tabs>
    }
}

#[component]
pub fn SandboxTabsList(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <TabsList class=merge("h-10 w-full shrink-0 justify-start gap-2 rounded-none border-b bg-muted/50 px-3", &class) variant=TabsVariant::Line>
            {children()}
        </TabsList>
    }
}

#[component]
pub fn SandboxTabsTrigger(#[prop(into)] value: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <TabsTrigger class=merge("flex-none px-2", &class) value=value>
            {children()}
        </TabsTrigger>
    }
}

#[component]
pub fn SandboxTabsContent(#[prop(into)] value: String, #[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <TabsContent class=merge("flex min-h-0 flex-1 flex-col", &class) value=value>
            {children()}
        </TabsContent>
    }
}

/// The active file in a Code Editor, with a tab per file to switch.
#[component]
pub fn SandboxCodeEditor(
    /// The files can be read and copied, not changed.
    #[prop(optional)]
    read_only: bool,
    #[prop(optional)] show_line_numbers: bool,
    /// A tab per file above the code.
    #[prop(optional)]
    show_tabs: bool,
    /// Wrap long lines instead of scrolling sideways.
    #[prop(optional)]
    wrap_content: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let c = ctx();
    let active = Memo::new(move |_| c.active());
    let value = Signal::derive(move || {
        let path = active.get();
        c.files.with(|files| files.iter().find(|(p, _)| *p == path).map(|(_, code)| code.clone()).unwrap_or_default())
    });
    let tabs = show_tabs.then(|| {
        view! {
            <fieldset aria-label="Open files" class="m-0 flex h-9 min-w-0 shrink-0 overflow-x-auto border-0 border-b p-0" data-slot="sandbox-code-editor-tabs">
                <For each=move || c.files.with(|f| f.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>()) key=|p| p.clone() let:path>
                    {
                        let mine = path.clone();
                        view! {
                            <button
                                type="button"
                                aria-current=move || (active.get() == mine).then_some("true")
                                class="flex shrink-0 items-center border-e px-3 font-mono text-xs text-muted-foreground outline-none transition-colors hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50 aria-[current=true]:bg-background aria-[current=true]:text-foreground motion-reduce:transition-none"
                                on:click={
                                    let path = path.clone();
                                    move |_| c.chosen.set(path.clone())
                                }
                            >
                                {name_of(&path).to_string()}
                            </button>
                        }
                    }
                </For>
            </fieldset>
        }
    });
    view! {
        <div class=merge("flex min-h-0 min-w-0 flex-1 flex-col", &class) data-slot="sandbox-code-editor">
            {tabs}
            <CodeEditor
                class="min-h-0 flex-1 rounded-none! border-0! bg-transparent! shadow-none has-[textarea:focus-visible]:ring-inset"
                language=Signal::derive(move || language_of(&active.get()))
                on_change=move |code: String| c.update_file(&active.get_untracked(), code)
                value=value
            >
                <CodeEditorContent label=Signal::derive(move || name_of(&active.get()).to_string()) line_numbers=show_line_numbers read_only=read_only wrap=wrap_content />
            </CodeEditor>
        </div>
    }
}

/// Every file, as a list: choosing one opens it in the editor.
#[component]
pub fn SandboxFileExplorer(#[prop(optional, into)] class: String) -> impl IntoView {
    let c = ctx();
    let active = Memo::new(move |_| c.active());
    view! {
        <nav
            aria-label="Files"
            class=merge(
                "flex min-h-0 shrink-0 gap-0.5 overflow-x-auto p-2 @2xl/sandbox:w-44 @2xl/sandbox:flex-col @2xl/sandbox:overflow-y-auto @2xl/sandbox:overflow-x-hidden",
                &class,
            )
            data-slot="sandbox-file-explorer"
        >
            <For each=move || c.files.with(|f| f.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>()) key=|p| p.clone() let:path>
                {
                    let mine = path.clone();
                    view! {
                        <button
                            type="button"
                            aria-current=move || (active.get() == mine).then_some("true")
                            class="flex h-7 min-w-0 shrink-0 items-center gap-2 rounded-[8px] px-2 text-start text-xs text-muted-foreground outline-none transition-colors hover:bg-muted hover:text-foreground focus-visible:ring-[3px] focus-visible:ring-ring/50 aria-[current=true]:bg-muted aria-[current=true]:font-medium aria-[current=true]:text-foreground motion-reduce:transition-none [&_svg]:size-3.5 [&_svg]:shrink-0"
                            on:click={
                                let path = path.clone();
                                move |_| c.chosen.set(path.clone())
                            }
                        >
                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d=crate::icons::FILE_CODE />
                            </svg>
                            <span class="truncate">{name_of(&path).to_string()}</span>
                        </button>
                    }
                }
            </For>
        </nav>
    }
}

/// An icon in an outline button in a corner of its pane.
fn corner_button(label: &'static str, d: &'static str, disabled: Signal<bool>, on: impl Fn() + 'static, slot: &'static str) -> impl IntoView {
    view! {
        <span class="absolute bottom-2 end-2 flex">
            <Button attr:aria-label=label attr:data-slot=slot class="bg-background" disabled=disabled on:click=move |_| on() size=Size::IconSm variant=Variant::Outline>
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                    <path d=d />
                </svg>
            </Button>
        </span>
    }
}

/// The files, run in a sandboxed frame: scripts run, with no access to the
/// page around it. It runs again a moment after each edit.
#[component]
pub fn SandboxPreview(
    /// A button that runs the files again.
    #[prop(default = true)]
    show_refresh_button: bool,
    /// The frame's accessible name.
    #[prop(default = "Preview".to_string(), into)]
    title: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let c = ctx();
    let frame = NodeRef::<leptos::html::Iframe>::new();
    let page = Memo::new(move |_| c.run_files.with(|files| document_of(files, c.run.get())));
    // A new document each run: the frame reloads with it, and only then.
    Effect::new(move |_| {
        let page = page.get();
        if let Some(frame) = frame.get() {
            if frame.get_attribute("srcdoc").as_deref() != Some(page.as_str()) {
                let _ = frame.set_attribute("srcdoc", &page);
            }
        }
    });
    // Only this frame's messages: another sandbox on the page has its own.
    let listener = window_event_listener(ev::message, move |event: web_sys::MessageEvent| {
        let Some(frame) = frame.get_untracked() else { return };
        let Ok(own) = web_sys::js_sys::Reflect::get(&frame, &"contentWindow".into()) else { return };
        let from_frame = event.source().is_some_and(|s| web_sys::js_sys::Object::is(&s, &own));
        let data = event.data();
        let get = |key: &str| web_sys::js_sys::Reflect::get(&data, &key.into()).ok().and_then(|v| v.as_string());
        if !from_frame || get("source").as_deref() != Some("sandbox-console") {
            return;
        }
        c.add_log(SandboxLogLevel::from_name(&get("level").unwrap_or_default()), get("text").unwrap_or_default());
    });
    on_cleanup(move || listener.remove());
    view! {
        <div class=merge("relative flex min-h-0 min-w-0 flex-1 flex-col", &class) data-slot="sandbox-preview">
            <iframe
                class="block min-h-0 w-full flex-1 border-0"
                data-slot="sandbox-preview-frame"
                node_ref=frame
                sandbox="allow-scripts allow-modals allow-forms"
                title=title
            ></iframe>
            {show_refresh_button.then(|| corner_button("Run again", crate::icons::ROTATE_CW, Signal::stored(false), move || c.refresh(), "sandbox-preview-refresh"))}
        </div>
    }
}

/// What the preview logged: console calls and uncaught errors, newest last.
#[component]
pub fn SandboxConsole(#[prop(optional, into)] class: String) -> impl IntoView {
    let c = ctx();
    let empty = Signal::derive(move || c.logs.with(Vec::is_empty));
    view! {
        <div class=merge("relative flex min-h-0 min-w-0 flex-1 flex-col", &class) data-slot="sandbox-console">
            <div aria-label="Console" class="min-h-0 flex-1 overflow-y-auto pb-10 font-mono text-xs" data-slot="sandbox-console-log" dir="ltr" role="log">
                <Show when=move || !empty.get() fallback=|| view! { <p class="px-3 py-2 text-muted-foreground">"Nothing logged yet."</p> }>
                    <For each=move || c.logs.get() key=|log| log.id let:log>
                        <div
                            class="flex items-start gap-2 border-b px-3 py-1.5 text-foreground data-[level=error]:bg-destructive/5 data-[level=error]:text-destructive data-[level=warn]:bg-muted [&_svg]:mt-0.5 [&_svg]:size-3 [&_svg]:shrink-0 [&_svg]:text-muted-foreground data-[level=error]:[&_svg]:text-destructive"
                            data-level=log.level.name()
                            data-slot="sandbox-console-line"
                        >
                            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
                                <path d=match log.level {
                                    SandboxLogLevel::Error => crate::icons::CIRCLE_X,
                                    SandboxLogLevel::Warn => crate::icons::TRIANGLE_ALERT,
                                    _ => crate::icons::CHEVRON_RIGHT,
                                } />
                            </svg>
                            <span class="min-w-0 whitespace-pre-wrap break-words">{log.text}</span>
                        </div>
                    </For>
                </Show>
            </div>
            {corner_button("Clear console", crate::icons::BAN, empty, move || c.logs.set(Vec::new()), "sandbox-console-clear")}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_are_inlined_and_the_rest_appended() {
        let files = sandbox_files(&[
            ("/index.html", "<html><head><link rel=\"stylesheet\" href=\"styles.css\" /></head><body><script src=\"./a.js\"></script></body></html>"),
            ("/styles.css", "h1{}"),
            ("/a.js", "a()</script>"),
            ("/b.mjs", "b()"),
        ]);
        let doc = document_of(&files, 2);
        assert!(doc.contains("<style>h1{}</style>"));
        assert!(doc.contains("<script>a()<\\/script></script>"));
        assert!(doc.contains("<script type=\"module\">b()</script><!-- run 2 --></body>"));
        assert!(doc.starts_with("<html><head><script>(() =>"));
    }
}
