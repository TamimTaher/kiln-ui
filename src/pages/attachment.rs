use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "attachment",
    group: "Conversation",
    title: "Attachment",
    icon: crate::icons::FILE,
    summary: "Display a file or image with metadata, upload progress, and actions.",
    intro: "Use Attachment for a file that belongs to a message, transcript, or composer. Supply a thumbnail as preview and place remove, retry, or download controls in actions. Your application owns the upload and passes its state and progress to the component.",
    file: "src/ui/attachment.rs",
    source: include_str!("../ui/attachment.rs"),
    depends: &["progress"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"
use crate::ui::attachment::{Attachment, AttachmentState};

view! {
    <Attachment name="Schedule.pdf" description="PDF · 420 KB"
        state=AttachmentState::Uploading progress=45.0 />
}
"#,
    a11y: "Name each icon-only action. Give a meaningful image preview alternative text, or use empty alt text when the filename identifies it. Upload progress has its own accessible name.",
    keys: &[],
    demos: &[],
    demo_source: include_str!("../examples/attachment.rs"),
    render: crate::examples::attachment::render,
    api: &[
        ("Attachment", &[
            ("name", "String", "required", "File name."),
            ("description", "String", "empty", "Metadata such as type or size."),
            ("state", "Signal<AttachmentState>", "Ready", "Ready, Uploading, Processing, Uploaded, or Failed."),
            ("progress", "MaybeProp<f64>", "None", "Upload progress from 0 to 100."),
            ("vertical", "bool", "false", "Places a wide preview above the metadata."),
            ("size", "AttachmentSize", "Default", "Choose Default, Small, or ExtraSmall."),
            ("preview / actions", "Option<ViewFn>", "None", "Custom media or file controls."),
            ("trigger", "Option<ViewFn>", "None", "A named button or link that covers the card without wrapping its file actions."),
        ]),
        ("AttachmentGroup", &[
            ("scrollable", "bool", "false", "Places attachments in a focusable horizontal strip."),
            ("label", "Option<String>", "None", "Names the attachment group as a region."),
            ("class", "String", "empty", "Additional utility classes for the wrapping group."),
        ]),
    ],
};
