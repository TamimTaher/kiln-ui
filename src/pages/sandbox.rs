use crate::site::Doc;
use crate::ui::sandbox::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sandbox",
    group: "Docs",
    title: "Sandbox",
    icon: crate::icons::NAV_SANDBOX,
    summary: "A live HTML, CSS and JavaScript playground: an editor, a preview in a sandboxed frame and a console, for tutorials and docs.",
    intro: "Sandbox is a small playground for a tutorial or a docs page: the reader edits HTML, CSS and JavaScript files and sees the page they make, with a console for what its scripts log. It runs those files as the browser does, in a sandboxed frame, with no bundler and no packages, so JSX and npm imports won't run. To show code the reader can edit without running it, use a Code Editor on its own.",
    file: "src/ui/sandbox.rs",
    source: include_str!("../ui/sandbox.rs"),
    depends: &["button", "code-editor", "tabs"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/icons.rs", include_str!("../icons.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r##"use crate::ui::sandbox::*;

// SandboxProvider holds the files and draws the box; put the parts in
// SandboxLayout side by side, or in SandboxTabs to switch between them.
let files = sandbox_files(&[
    ("/index.html", "<h1>Hello</h1>"),
    ("/styles.css", "h1 { font-family: system-ui; }"),
    ("/script.js", "console.log(\"ready\")"),
]);
view! {
    <SandboxProvider class="h-96" default_files=files>
        <SandboxLayout>
            <SandboxCodeEditor show_tabs=true />
            <SandboxPreview />
        </SandboxLayout>
    </SandboxProvider>
}"##,
    a11y: "The editor is a textarea named after the open file, the preview is an iframe named by `title` (Preview unless you change it), and the console is a log region named Console. The file list is a navigation landmark named Files, and the open file's button carries aria-current. The corner buttons are labeled Run again and Clear console. Tab indents in the editor, so Escape then Tab is the way out; with `read_only`, Tab moves focus as usual. SandboxTabs keeps the keys of Tabs. The preview is one page built from the first HTML file, with linked CSS and scripts inlined and the rest appended, run in an iframe whose sandbox allows scripts, forms and dialogs and nothing else, so it can't reach your page, its cookies or its storage.",
    keys: &[
        ("Tab", "In the editor, inserts spaces up to the next tab stop, or indents every line in the selection."),
        ("Shift+Tab", "In the editor, outdents the line the caret is on, or every line in the selection."),
        ("Enter", "In the editor, starts a new line at the same indentation, one step deeper after an opening bracket."),
        ("Esc", "In the editor, lets the next Tab or Shift+Tab move focus out instead of indenting."),
    ],
    demos: &[
        ("split", "Split", "A file explorer, the editor with line numbers and the preview side by side in one SandboxLayout, on a report card whose script writes 280 signups into the heading. `default_active_file` opens the stylesheet first. When the sandbox is narrower than 42rem, the panes stack and the file list becomes a row."),
        ("console", "Console", "A store page whose script logs Store ready on load, the cart on each Add to cart, a warning when Pay finds the cart empty and an uncaught error when it doesn't. Preview and Console share a tab set, and both panels stay mounted, so the preview keeps reporting while the console shows."),
    ],
    demo_source: include_str!("sandbox.rs"),
    render,
    api: &[
        (
            "SandboxProvider",
            &[
                ("files", "Option<RwSignal<SandboxFiles>>", "None", "The files, when you hold them."),
                ("default_files", "SandboxFiles", "[]", "The starting files, by path, in order."),
                ("on_files_change", "Option<Callback<SandboxFiles>>", "None", "Called with every file after each edit."),
                ("default_active_file", "String", "first", "The file the editor opens on."),
                ("delay", "u64", "500", "Milliseconds after the last edit before it runs again."),
                ("class", "String", "\"\"", "Extra classes, such as a height."),
            ],
        ),
        ("SandboxLayout", &[("class", "String", "\"\"", "Side by side from 42rem; stacked below.")]),
        ("SandboxTabs / List / Trigger / Content", &[("value / default_value", "String", "—", "As Tabs; every panel stays mounted.")]),
        (
            "SandboxCodeEditor",
            &[
                ("show_tabs", "bool", "false", "A tab per file above the code."),
                ("show_line_numbers", "bool", "false", "Numbers each line."),
                ("wrap_content", "bool", "false", "Wraps long lines."),
                ("read_only", "bool", "false", "Read and copy only."),
            ],
        ),
        ("SandboxFileExplorer", &[("class", "String", "\"\"", "A column of files; a row when narrow.")]),
        ("SandboxPreview", &[("show_refresh_button", "bool", "true", "A Run again button."), ("title", "String", "\"Preview\"", "The frame's accessible name.")]),
        ("SandboxConsole", &[("class", "String", "\"\"", "The last 200 lines, with a Clear button.")]),
    ],
};

demos!(hero, split, console);

// <hero>
fn hero() -> impl IntoView {
    let files = sandbox_files(&[
        (
            "/index.html",
            r##"<!doctype html>
<html>
  <head>
    <link rel="stylesheet" href="styles.css" />
  </head>
  <body>
    <div class="app">
      <h1>Hello Sandbox!</h1>
      <p>Start editing to see changes.</p>
      <button id="count">Clicked 0 times</button>
    </div>
  </body>
</html>"##,
        ),
        (
            "/script.js",
            r##"const button = document.querySelector("#count")
let count = 0

button.addEventListener("click", () => {
  count += 1
  button.textContent = `Clicked ${count} times`
})"##,
        ),
        (
            "/styles.css",
            "body {\n  font-family: system-ui, sans-serif;\n  padding: 20px;\n}\n\n.app {\n  text-align: center;\n}\n\nh1 {\n  color: #333;\n}",
        ),
    ]);
    view! {
        <SandboxProvider class="h-[26rem] max-w-2xl" default_files=files>
            <SandboxTabs default_value="code">
                <SandboxTabsList>
                    <SandboxTabsTrigger value="code">"Code"</SandboxTabsTrigger>
                    <SandboxTabsTrigger value="preview">"Preview"</SandboxTabsTrigger>
                </SandboxTabsList>
                <SandboxTabsContent value="code">
                    <SandboxLayout>
                        <SandboxCodeEditor show_tabs=true />
                    </SandboxLayout>
                </SandboxTabsContent>
                <SandboxTabsContent value="preview">
                    <SandboxLayout>
                        <SandboxPreview />
                    </SandboxLayout>
                </SandboxTabsContent>
            </SandboxTabs>
        </SandboxProvider>
    }
}
// </hero>

// <split>
fn split() -> impl IntoView {
    let files = sandbox_files(&[
        (
            "/index.html",
            r##"<!doctype html>
<html>
  <head>
    <link rel="stylesheet" href="styles.css" />
  </head>
  <body>
    <main class="card">
      <p class="eyebrow">Weekly report</p>
      <h1 id="total">0 signups</h1>
      <p>Edit the files to change this card.</p>
    </main>
  </body>
</html>"##,
        ),
        ("/script.js", "const total = 280\nconst heading = document.querySelector(\"#total\")\n\nheading.textContent = `${total.toLocaleString()} signups`"),
        (
            "/styles.css",
            "body {\n  margin: 0;\n  display: grid;\n  min-height: 100vh;\n  place-items: center;\n  font-family: system-ui, sans-serif;\n}\n\n.card {\n  padding: 24px 32px;\n  border: 1px solid #ddd;\n  border-radius: 12px;\n}\n\n.eyebrow {\n  margin: 0;\n  color: #777;\n}",
        ),
    ]);
    view! {
        <SandboxProvider class="h-[28rem] max-w-3xl" default_active_file="/styles.css" default_files=files>
            <SandboxLayout>
                <SandboxFileExplorer />
                <SandboxCodeEditor show_line_numbers=true />
                <SandboxPreview />
            </SandboxLayout>
        </SandboxProvider>
    }
}
// </split>

// <console>
fn console() -> impl IntoView {
    let files = sandbox_files(&[
        ("/index.html", "<!doctype html>\n<html>\n  <body>\n    <button id=\"add\">Add to cart</button>\n    <button id=\"pay\">Pay</button>\n  </body>\n</html>"),
        (
            "/script.js",
            r##"const cart = []

console.log("Store ready")

document.querySelector("#add").addEventListener("click", () => {
  cart.push({ item: "Mug", price: 12 })
  console.info("Cart:", cart)
})

document.querySelector("#pay").addEventListener("click", () => {
  if (cart.length === 0) {
    console.warn("The cart is empty")
    return
  }
  throw new Error("Payments are offline")
})"##,
        ),
    ]);
    view! {
        <SandboxProvider class="h-[28rem] max-w-3xl" default_active_file="/script.js" default_files=files>
            <SandboxLayout>
                <SandboxCodeEditor show_tabs=true />
                <SandboxTabs default_value="preview">
                    <SandboxTabsList>
                        <SandboxTabsTrigger value="preview">"Preview"</SandboxTabsTrigger>
                        <SandboxTabsTrigger value="console">"Console"</SandboxTabsTrigger>
                    </SandboxTabsList>
                    <SandboxTabsContent value="preview">
                        <SandboxPreview />
                    </SandboxTabsContent>
                    <SandboxTabsContent value="console">
                        <SandboxConsole />
                    </SandboxTabsContent>
                </SandboxTabs>
            </SandboxLayout>
        </SandboxProvider>
    }
}
// </console>
