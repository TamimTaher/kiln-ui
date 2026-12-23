use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "ai-elements",
    group: "Conversation",
    title: "AI Elements",
    icon: crate::icons::NAV_ITEM,
    summary: "Compose chat, prompts, approvals, sources, and agent activity in Rust.",
    intro: "Use these Leptos components to display conversation state from your application. Chat follows new turns with Message Scroller. Trace powers activity summaries, plans, queues, and execution details. Each demo uses local sample data. The application supplies message delivery, uploads, model selection, approval policy, and execution.",
    file: "src/ui/ai_elements.rs",
    source: include_str!("../ui/ai_elements.rs"),
    depends: &["attachment", "badge", "bubble", "button", "clipboard", "code-block", "dropdown-menu", "hover-card", "item", "marker", "message", "message-scroller", "progress", "sheet", "trace", "tree-view"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"
use crate::ui::ai_elements::{PromptInput, PromptSubmission};
use leptos::prelude::*;

let draft = RwSignal::new(String::new());
let on_send = |message: PromptSubmission| {
    // Pass message.text and message.files to the application's chat handler.
    let _ = message;
};
view! { <PromptInput text=draft on_send=on_send /> }
"#,
    a11y: "Prompt Input uses a labeled textarea and a native submit button. Shift+Enter adds a newline and composing text with an input method never sends a prompt. Trace disclosures are keyboard operable. Context and inline citations reveal details when focused.",
    keys: &[
        ("Enter", "Send the prompt when text composition is idle."),
        ("Shift + Enter", "Insert a line break."),
        ("Escape", "Dismiss a citation card, menu, or output sheet."),
    ],
    demos: &[],
    demo_source: include_str!("../examples/ai_elements.rs"),
    render: crate::examples::ai_elements::render,
    api: &[
        ("AiChat / AiMessage", &[
            ("controller / conversation / start_at", "MessageScrollController / Signal<String> / MessageScrollStart", "Latest", "Choose a starting position and control scrolling."),
            ("text / outgoing / children", "Signal<String> / bool / Option<Children>", "Incoming", "Render a message and optionally provide rich content."),
            ("on_feedback", "Callback<Option<MessageFeedback>>", "None", "Receive a vote or its removal."),
        ]),
        ("PromptInput / ModelSelector / Suggestions", &[
            ("text / on_send", "RwSignal<String> / Callback<PromptSubmission>", "required", "Hold the draft and receive text and selected browser files."),
            ("accept / max_files / tools", "Option<String> / usize / Option<ViewFn>", "5 files", "Configure the attachment picker, limit, and accessory controls."),
            ("model / effort", "RwSignal<String>", "required", "Store the two independent choices."),
            ("prompts / on_pick", "&'static [&'static str] / Callback<String>", "required", "Provide suggestions and decide what a choice does."),
        ]),
        ("Checkpoint / Confirmation", &[
            ("on_restore", "Callback<()>", "required", "Restore the conversation at the caller's saved point."),
            ("state / on_decision", "Signal<Approval> / Callback<Approval>", "required", "Display a decision and pass it to the caller."),
        ]),
        ("ContextUsage / FileTree / InlineCitation / Sources", &[
            ("tokens", "Signal<ContextTokens>", "required", "Show context counts and capacity."),
            ("collection / selected / expanded", "RwSignal<Vec<TreeNode>> / RwSignal<Vec<String>> / Option<RwSignal<Vec<String>>>", "required / required / None", "Provide paths, current selection, and open folders."),
            ("source / sources", "Source / Signal<Vec<Source>>", "required", "Supply titles, publisher labels, descriptions, and destinations."),
        ]),
        ("ChainOfThought / Plan / Queue / Task / Reasoning", &[
            ("steps", "Signal<Vec<WorkStep>>", "required", "Provide readable labels, status, and optional details for each step."),
            ("summary / running / seconds", "Signal<String> / Signal<bool> / Option<f64>", "required / required / None", "Display a user-visible summary as it arrives and show elapsed time."),
        ]),
        ("StackTrace / Subagent / Terminal / TestResults / Tool", &[
            ("frames / suites", "Vec<StackFrame> / Vec<TestSuite>", "required", "Display stack-frame destinations and groups of test outcomes."),
            ("status / result", "Signal<TraceStatus> / Signal<String>", "required / empty", "Display the state and result of delegated work."),
            ("output / exit_code", "Signal<String> / Signal<Option<i32>>", "required", "Show terminal output and its status."),
            ("state / input / output / sheet", "Signal<ToolState> / Signal<String> / Signal<String> / bool", "required / empty / empty / false", "Display tool state and output inline or in a sheet."),
        ]),
    ],
};
