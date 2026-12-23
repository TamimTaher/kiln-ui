use crate::site::Doc;
use crate::ui::keyboard_table::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "keyboard-table",
    group: "Docs",
    title: "Keyboard Table",
    icon: crate::icons::NAV_KEYBOARD_TABLE,
    summary: "A two-column table of keyboard shortcuts, key caps on one side and what each does on the other, for docs and help panels.",
    intro: "Keyboard Table lists shortcuts as rows, with the key caps in one column and what they do in the other. Use it for the keyboard section of a docs page, or a help panel that lists every shortcut an app has. For one key inside a sentence or beside a menu item, a Kbd is enough; when the shortcuts need more columns, such as scope or platform, build the table from Table.",
    file: "src/ui/keyboard_table.rs",
    source: include_str!("../ui/keyboard_table.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::keyboard_table::*;

// `keys` is the shortcut and the children its description. A string is
// split on each plus sign, so "Shift + Tab" draws two caps.
view! {
    <KeyboardTable class="w-full max-w-lg">
        <KeyboardTableItem keys="Tab">"Next focusable element."</KeyboardTableItem>
        <KeyboardTableItem keys="Shift + Tab">"Previous focusable element."</KeyboardTableItem>
        <KeyboardTableItem keys="ArrowDown">"Next trigger."</KeyboardTableItem>
        <KeyboardTableItem keys="ArrowUp">"Previous trigger."</KeyboardTableItem>
    </KeyboardTable>
}"#,
    a11y: "It renders a real table with Key and Description as its column headers, so a screen reader can move through it row by row and announce each cell with its column. Every key is a kbd element, and the plus signs between caps are read too, so a chord comes out as Shift + Tab. Nothing in it is a control, so it has no keys of its own. The table is named Keyboard shortcuts unless you pass `label` or `labelled_by`, so give each table its own name when a page has several.",
    keys: &[],
    demos: &[
        ("combo", "Combo", "Three Command-key shortcuts, ⌘ K, ⌘ Shift P and ⌘ P, passed to `keys` as arrays, and Shift + Tab written as a string. The string is split on each plus sign, while an array draws one cap per entry and parses nothing. Use the array when a key's own label is a plus, or when your shortcuts already come as lists."),
        ("size_compact", "Size compact", "The same Tab, Shift + Tab and arrow rows as the first preview, with `size` set to Compact, which trims the vertical padding of the header and each row. Pick it for a narrow sidebar or a popover where the table sits beside other content."),
        ("variant_default", "Variant default", "`kbd_variant` set to Default drops the border around each cap and keeps the muted fill, here on Space, Shift + Tab and ⌘ K. The table's own default is Outline, which reads more like a physical key. Use flat caps when the rows already have lines between them."),
    ],
    demo_source: include_str!("keyboard_table.rs"),
    render,
    api: &[
        (
            "KeyboardTable",
            &[
                ("size", "KeyboardTableSize", "Default", "Default or Compact row density."),
                ("kbd_variant", "KbdVariant", "Outline", "Outline caps read as keys; Default is flat."),
                ("key_column", "String", "\"Key\"", "The first column's header."),
                ("description_column", "String", "\"Description\"", "The second column's header."),
                ("label", "String", "\"Keyboard shortcuts\"", "The table's accessible name."),
                ("labelled_by", "Option<String>", "None", "A heading's id that names it instead."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        (
            "KeyboardTableItem",
            &[
                ("keys", "Keys", "—", "A string split on +, or an array taken as it is."),
                ("children", "Children", "—", "What the shortcut does."),
                ("class", "String", "\"\"", "Extra classes for the row."),
            ],
        ),
    ],
};

demos!(hero, combo, size_compact, variant_default);

/// Tab, Shift + Tab and the arrows.
fn focus_rows() -> impl IntoView {
    view! {
        <KeyboardTableItem keys="Tab">"Next focusable element."</KeyboardTableItem>
        <KeyboardTableItem keys="Shift + Tab">"Previous focusable element."</KeyboardTableItem>
        <KeyboardTableItem keys="ArrowDown">"Next trigger."</KeyboardTableItem>
        <KeyboardTableItem keys="ArrowUp">"Previous trigger."</KeyboardTableItem>
    }
}

// <hero>
fn hero() -> impl IntoView {
    view! { <KeyboardTable class="w-full max-w-lg">{focus_rows()}</KeyboardTable> }
}
// </hero>

// <combo>
fn combo() -> impl IntoView {
    view! {
        <KeyboardTable class="w-full max-w-lg">
            <KeyboardTableItem keys=["⌘", "K"]>"Open the command menu."</KeyboardTableItem>
            <KeyboardTableItem keys=["⌘", "Shift", "P"]>"Open the command palette."</KeyboardTableItem>
            <KeyboardTableItem keys=["⌘", "P"]>"Print."</KeyboardTableItem>
            <KeyboardTableItem keys="Shift + Tab">"Previous focusable element."</KeyboardTableItem>
        </KeyboardTable>
    }
}
// </combo>

// <size_compact>
fn size_compact() -> impl IntoView {
    view! { <KeyboardTable class="w-full max-w-lg" size=KeyboardTableSize::Compact>{focus_rows()}</KeyboardTable> }
}
// </size_compact>

// <variant_default>
fn variant_default() -> impl IntoView {
    view! {
        <KeyboardTable class="w-full max-w-lg" kbd_variant=KbdVariant::Default>
            <KeyboardTableItem keys="Space">"Expand the row."</KeyboardTableItem>
            <KeyboardTableItem keys="Shift + Tab">"Previous focusable element."</KeyboardTableItem>
            <KeyboardTableItem keys=["⌘", "K"]>"Open the command menu."</KeyboardTableItem>
        </KeyboardTable>
    }
}
// </variant_default>
