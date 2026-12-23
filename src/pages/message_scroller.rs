use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "message-scroller",
    group: "Conversation",
    title: "Message Scroller",
    icon: crate::icons::NAV_SCROLL_AREA,
    summary: "Follow new messages and retain the current reading position as the conversation changes.",
    intro: "Give each MessageScrollItem a stable ID within its conversation. The viewport follows replies while the reader is at the latest message. It keeps the visible item anchored when earlier history is inserted. A controller can jump to the latest or to a specific mounted message. Change conversation when opening a saved thread to apply the starting position again.",
    file: "src/ui/message_scroller.rs",
    source: include_str!("../ui/message_scroller.rs"),
    depends: &["bubble", "button", "message"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"
use crate::ui::message_scroller::{MessageScrollItem, MessageScroller};

view! {
    <MessageScroller label="Project chat">
        <MessageScrollItem id="first">"Welcome to the project."</MessageScrollItem>
    </MessageScroller>
}
"#,
    a11y: "The named scroll region is keyboard focusable. Use focus_message from a jump button when focus should move with the viewport. The starting position leaves keyboard focus where it was.",
    keys: &[("Page Up / Page Down", "Scrolls the conversation when its viewport is focused.")],
    demos: &[],
    demo_source: include_str!("../examples/message_scroller.rs"),
    render: crate::examples::message_scroller::render,
    api: &[
        ("MessageScroller", &[
            ("controller", "Option<MessageScrollController>", "None", "External access to scrolling and focus."),
            ("start_at", "MessageScrollStart", "Latest", "Latest, Top, a mounted Message ID, or LastAnchor."),
            ("conversation", "Signal<String>", "empty", "Resets the starting position when the conversation ID changes."),
            ("follow", "bool", "true", "Follows appended or growing content while at the latest message."),
            ("label", "String", "Conversation", "Accessible name for the scroll region."),
        ]),
        ("MessageScrollController", &[
            ("at_latest()", "ReadSignal<bool>", "—", "Whether the viewport is at the latest message."),
            ("at_start() / first_visible()", "ReadSignal<bool> / ReadSignal<Option<String>>", "—", "Read the top edge and the first visible message ID."),
            ("jump_to_start() / jump_to_latest()", "()", "—", "Scrolls to the start or end."),
            ("jump_with_context(id, pixels)", "bool", "—", "Scrolls to a message and leaves room above it for context."),
            ("jump_to_message(id) / focus_message(id)", "bool", "—", "Jumps to a mounted ID. The focus method also moves keyboard focus."),
        ]),
        ("MessageScrollItem", &[
            ("id", "String", "required", "Stable identifier within the conversation."),
            ("scroll_anchor", "bool", "false", "Marks a starting point for LastAnchor."),
            ("class", "String", "empty", "Additional utility classes for an item or turn."),
        ]),
    ],
};
