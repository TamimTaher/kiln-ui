use crate::site::Doc;

pub const DOC: Doc = Doc {
    slug: "bubble",
    group: "Conversation",
    title: "Bubble",
    icon: crate::icons::NAV_PROSE,
    summary: "Format chat text, quoted replies, disclosures, and reactions.",
    intro: "Bubble is the surface inside a conversational message. Use a variant for incoming or outgoing content and a position when consecutive bubbles belong to the same author. Pass a summary to show longer text in a native disclosure.",
    file: "src/ui/bubble.rs",
    source: include_str!("../ui/bubble.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"
use crate::ui::bubble::{Bubble, BubbleVariant};

view! {
    <Bubble variant=BubbleVariant::Outgoing>"I’ll check the schedule."</Bubble>
}
"#,
    a11y: "Disclosures use native details and summary elements. Reaction buttons expose their name and pressed state. Keep links and controls inside the disclosed content.",
    keys: &[("Enter or Space", "Opens a focused disclosure or toggles a focused reaction.")],
    demos: &[],
    demo_source: include_str!("../examples/bubble.rs"),
    render: crate::examples::bubble::render,
    api: &[
        ("Bubble", &[
            ("variant", "BubbleVariant", "Incoming", "Choose Incoming, Outgoing, Plain, Destructive, Secondary, Tinted, or full-width Ghost."),
            ("align", "Option<BubbleAlign>", "None", "Choose Start or End for explicit alignment."),
            ("position", "BubblePosition", "Single", "Single, First, Middle, or Last in a group."),
            ("summary", "Option<String>", "None", "Turns the bubble into a disclosure."),
            ("default_open", "bool", "false", "Starts the disclosure expanded."),
            ("href / on_activate", "Option<String> / Option<Callback<()>>", "None", "Render the bubble as a link or an action button."),
        ]),
        ("BubbleReaction", &[
            ("emoji / label", "String", "required", "Visible emoji and its accessible name."),
            ("count", "Signal<usize>", "0", "Reactions from other people."),
            ("pressed", "Option<RwSignal<bool>>", "None", "Optional caller-owned pressed state."),
            ("disabled", "bool", "false", "Disables the reaction control."),
        ]),
        ("BubbleReactions", &[
            ("side", "Option<BubbleReactionSide>", "None", "Attach the controls to the Top or Bottom edge of their parent Bubble."),
            ("align", "BubbleAlign", "End", "Position anchored controls at the logical Start or End."),
            ("label", "String", "Reactions", "Group name for reactions or other message controls."),
        ]),
        ("BubbleGroup / BubbleQuote", &[
            ("children", "Children", "required", "Grouped bubbles or quoted content."),
        ]),
    ],
};
