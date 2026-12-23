use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "marker",
    group: "Conversation",
    title: "Marker",
    icon: crate::icons::NAV_ITEM,
    summary: "Add a brief system note, status, bordered row, or labeled divider to a conversation.",
    intro: "Place a Marker between messages when a system event belongs in the transcript. Use Inline for a short status, Note or Outline for a full row, and Separator for a labeled boundary such as a date.",
    file: "src/ui/marker.rs",
    source: include_str!("../ui/marker.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"
use crate::ui::marker::{Marker, MarkerVariant};

view! {
    <Marker variant=MarkerVariant::Separator>"Yesterday"</Marker>
    <Marker variant=MarkerVariant::Note>"Review assigned to Mina."</Marker>
}
"#,
    a11y: "Use announce for a status that changes while someone is reading. Icons and divider lines are decorative, so the marker text should identify the event.",
    keys: &[],
    demos: &[],
    demo_source: include_str!("../examples/marker.rs"),
    render: crate::examples::marker::render,
    api: &[
        ("Marker", &[
            ("variant", "MarkerVariant", "Inline", "Inline, Note, Outline, or Separator."),
            ("announce", "bool", "false", "Uses a polite status region."),
            ("icon", "Option<ViewFn>", "None", "Decorative leading icon."),
            ("href / on_activate", "Option<String> / Option<Callback<()>>", "None", "Navigate to a URL or run an action from the marker."),
            ("class", "String", "empty", "Additional utility classes."),
        ]),
    ],
};
