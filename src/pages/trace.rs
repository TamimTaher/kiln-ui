use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "trace",
    group: "Conversation",
    title: "Trace",
    icon: crate::icons::NAV_CODE_BLOCK,
    summary: "Show an ordered list of reasoning summaries, tool output, and linked sources.",
    intro: "Use Trace for a sequence of activities or sources. Each step can show an optional description and status. Add children for expandable output, or use href when the row should open a source directly.",
    file: "src/ui/trace.rs",
    source: include_str!("../ui/trace.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"
use crate::ui::trace::{Trace, TraceStatus, TraceStep};

view! {
    <Trace>
        <TraceStep title="Checked room availability" status=TraceStatus::Completed>
            "Room 204 is available."
        </TraceStep>
    </Trace>
}
"#,
    a11y: "Trace is an ordered list. Steps with details use native disclosure controls and steps with only a destination render as links. The status is readable text.",
    keys: &[("Enter or Space", "Toggles an expandable trace step.")],
    demos: &[],
    demo_source: include_str!("../examples/trace.rs"),
    render: crate::examples::trace::render,
    api: &[
        ("Trace", &[
            ("label", "String", "Activity", "Accessible label for the list."),
            ("class", "String", "empty", "Additional utility classes for the list."),
        ]),
        ("TraceStep", &[
            ("title", "Signal<String>", "required", "Primary step label."),
            ("description", "Signal<String>", "empty", "Optional summary below the label."),
            ("status", "Signal<TraceStatus>", "Neutral", "Neutral, Pending, Running, Completed, or Failed."),
            ("href", "Option<String>", "None", "Source URL for a step."),
            ("default_open", "bool", "false", "Starts details expanded."),
            ("open", "Option<RwSignal<bool>>", "None", "Shares the disclosure state with the caller."),
            ("icon", "Option<ViewFn>", "None", "Leading icon."),
            ("children", "Option<Children>", "None", "Expandable content."),
        ]),
        ("TraceLine", &[
            ("title", "Signal<String>", "required", "Display label for composing a separate trigger."),
            ("description", "Signal<String>", "empty", "Optional summary below the title."),
            ("status", "Signal<TraceStatus>", "Neutral", "Current activity status."),
            ("icon", "Option<ViewFn>", "None", "Leading icon."),
        ]),
    ],
};
