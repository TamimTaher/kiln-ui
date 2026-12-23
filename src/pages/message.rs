use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "message",
    group: "Conversation",
    title: "Message",
    icon: crate::icons::NAV_ITEM,
    summary: "Lay out an aligned message row with optional avatar and metadata.",
    intro: "Message aligns the avatar and content within a conversation. Add a MessageHeader for sender and time, a MessageFooter for delivery status or actions, and a Bubble for the visible message body. Group consecutive rows from the same sender with MessageGroup.",
    file: "src/ui/message.rs",
    source: include_str!("../ui/message.rs"),
    depends: &["avatar", "bubble"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"
use crate::ui::bubble::Bubble;
use crate::ui::message::{Message, MessageAlign, MessageContent};

view! {
    <Message align=MessageAlign::End label="Your reply">
        <MessageContent><Bubble>"Thanks for checking."</Bubble></MessageContent>
    </Message>
}
"#,
    a11y: "Each message is an article. Give it a label when the sender or message purpose needs a name. Keep DOM order chronological, and use native links or buttons for footer actions.",
    keys: &[],
    demos: &[],
    demo_source: include_str!("../examples/message.rs"),
    render: crate::examples::message::render,
    api: &[
        ("Message", &[
            ("align", "MessageAlign", "Start", "Start or End, relative to text direction."),
            ("label", "Option<String>", "None", "Optional accessible name for the message."),
            ("class", "String", "empty", "Additional utility classes."),
        ]),
        ("MessageAvatar", &[
            ("children", "Option<Children>", "None", "Avatar or an empty alignment slot for a group."),
        ]),
        ("MessageGroup / MessageContent / MessageHeader / MessageFooter", &[
            ("children", "Children", "required", "Grouped messages or content in the corresponding slot."),
        ]),
    ],
};
