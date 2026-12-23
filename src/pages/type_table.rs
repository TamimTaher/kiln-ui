use crate::site::Doc;
use crate::ui::type_table::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "type-table",
    group: "Docs",
    title: "Type Table",
    icon: crate::icons::NAV_TYPE_TABLE,
    summary: "An API reference table: each prop's name and type in a row that opens to its description, default and parameters.",
    intro: "Type Table lists the props of a component or the options of a function, one row each, with the name and type always in view. Opening a row shows its description, default, parameters and return type, so a long API stays short until the reader needs one detail. For records people scan across columns, use a Table; for a list of shortcuts, use a Keyboard Table.",
    file: "src/ui/type_table.rs",
    source: include_str!("../ui/type_table.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::type_table::*;

// A row's name is also its value, so `default_value` on the table lists
// the names of the rows that start open.
view! {
    <TypeTable default_value=vec!["multiple".to_string()]>
        <TypeTableItem default_value="true" name="multiple" optional=true ty="boolean">
            "Allow more than one row to be expanded."
        </TypeTableItem>
        <TypeTableItem name="value" optional=true ty="string[]">
            "Controlled expanded item values."
        </TypeTableItem>
        <TypeTableItem
            name="onValueChange"
            optional=true
            parameters=vec![("details", "{ value: string[] }")]
            returns="void"
            ty="(details: { value: string[] }) => void"
        >
            "Called when expanded items change."
        </TypeTableItem>
    </TypeTable>
}"#,
    a11y: "A row with something to show is a button that reports aria-expanded, and its panel is a region labeled by that row. A row with nothing to open is plain text and takes no focus. The Prop and Type header is text, not a table header, so a screen reader hears each row's name and type as its button label. A deprecated row adds the word deprecated after its name in that label, hidden from sight, so the strikethrough isn't the only sign.",
    keys: &[
        ("Space", "On a row, opens its details, or closes them when they're open."),
        ("Enter", "On a row, opens its details, or closes them when they're open."),
        ("Tab", "Moves focus to the next focusable element."),
        ("Shift+Tab", "Moves focus to the previous focusable element."),
        ("ArrowDown", "Moves focus to the next row that opens, and from the last back to the first."),
        ("ArrowUp", "Moves focus to the previous row that opens, and from the first to the last."),
        ("Home", "Moves focus to the first row that opens."),
        ("End", "Moves focus to the last row that opens."),
    ],
    demos: &[
        ("controlled", "Controlled", "The open rows live in the demo's own signal, passed as `value`, and the line under the table prints their names, or none once every row is closed. The value row starts open. Hold the open rows yourself when a link or a search box elsewhere should open a specific prop."),
        ("deprecated", "Deprecated", "The open prop has `deprecated`, which strikes its name through, fades it and tells screen readers it's deprecated, and its description points to value and defaultValue instead. Keep a row like this while old code still passes the prop."),
        ("disabled", "Disabled", "The middle row has `disabled`, so it's faded to half opacity and can't be focused, hovered or opened, while the value and className rows open as usual. Disable a row only when its details don't apply to the reader, since nobody can reach them."),
        ("optional", "Optional", "The id row is required, so its name has no mark, while label and disabled carry `optional` and print a question mark after the name. The disabled row also has a default of false, shown as Default when it opens."),
        ("single", "Single", "`multiple` is false, so opening one of the three rows closes the one that was open, and pressing the open row closes it too. Use it when descriptions run long and two open at once would push the next prop off screen."),
        ("size_compact", "Size compact", "The same three rows with `size` set to Compact, which trims the padding of the header and every row, so they're a quarter shorter. Pick it for a reference with many props in a sidebar or a dialog."),
    ],
    demo_source: include_str!("type_table.rs"),
    render,
    api: &[
        (
            "TypeTable",
            &[
                ("value", "Option<RwSignal<Vec<String>>>", "None", "The open rows, when you hold them."),
                ("default_value", "Vec<String>", "[]", "The rows open at first."),
                ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Called with the open rows after each change."),
                ("multiple", "bool", "true", "More than one row open at once."),
                ("collapsible", "bool", "true", "The open row can be closed again."),
                ("disabled", "bool", "false", "Every row disabled."),
                ("size", "TypeTableSize", "Default", "Default or Compact."),
                ("name_column", "String", "\"Prop\"", "The first column's header."),
                ("class", "String", "\"\"", "Extra classes on the outer div."),
            ],
        ),
        (
            "TypeTableItem",
            &[
                ("name", "String", "—", "The first column, and the row's value."),
                ("ty", "String", "—", "The second column; a long or compound one also gets a line when open."),
                ("optional", "bool", "false", "A ? after the name."),
                ("default_value", "Option<String>", "None", "Shown as Default."),
                ("deprecated", "bool", "false", "Strikes the name through."),
                ("disabled", "bool", "false", "Can't be focused or opened."),
                ("parameters", "Vec<(&str, &str)>", "[]", "Each parameter's name and description."),
                ("returns", "Option<String>", "None", "The return type."),
                ("type_description", "Option<String>", "None", "The full signature, instead of the column's."),
                ("type_description_link", "Option<String>", "None", "A link for the type."),
                ("value", "Option<String>", "name", "The row's value."),
                ("children", "ChildrenFn", "—", "The description."),
            ],
        ),
    ],
};

demos!(hero, controlled, deprecated, disabled, optional, single, size_compact);

/// value, disabled and className: the rows most demos share.
fn item_rows() -> impl IntoView {
    view! {
        <TypeTableItem name="value" ty="string">"Which item is expanded."</TypeTableItem>
        <TypeTableItem default_value="false" name="disabled" optional=true ty="boolean">"Disable this row."</TypeTableItem>
        <TypeTableItem name="className" optional=true ty="string">"Class names on the item."</TypeTableItem>
    }
}

// <hero>
fn hero() -> impl IntoView {
    view! {
        <TypeTable default_value=vec!["multiple".to_string()]>
            <TypeTableItem name="children" ty="ReactNode">"TypeTableItem rows."</TypeTableItem>
            <TypeTableItem default_value="true" name="multiple" optional=true ty="boolean">"Allow more than one row to be expanded."</TypeTableItem>
            <TypeTableItem name="value" optional=true ty="string[]">"Controlled expanded item values."</TypeTableItem>
            <TypeTableItem name="defaultValue" optional=true ty="string[]">"Uncontrolled expanded item values."</TypeTableItem>
            <TypeTableItem
                name="onValueChange"
                optional=true
                parameters=vec![("details", "{ value: string[] }")]
                returns="void"
                ty="(details: { value: string[] }) => void"
            >
                "Called when expanded items change."
            </TypeTableItem>
            <TypeTableItem name="disabled" optional=true ty="boolean">"Disable every row."</TypeTableItem>
            <TypeTableItem default_value="\"default\"" name="size" optional=true ty="\"default\" | \"compact\"">"Row density."</TypeTableItem>
            <TypeTableItem name="className" optional=true ty="string">"Class names on the root."</TypeTableItem>
        </TypeTable>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let open = RwSignal::new(vec!["value".to_string()]);
    view! {
        <div class="flex w-full flex-col gap-3">
            <TypeTable value=open>
                <TypeTableItem name="value" ty="string">"Which item is expanded."</TypeTableItem>
                <TypeTableItem default_value="false" name="disabled" optional=true ty="boolean">"Disable this row."</TypeTableItem>
                <TypeTableItem name="className" optional=true ty="string">"Class names on the item."</TypeTableItem>
            </TypeTable>
            <div class="text-center text-sm text-muted-foreground">
                {move || open.with(|o| if o.is_empty() { "none".to_string() } else { o.join(", ") })}
            </div>
        </div>
    }
}
// </controlled>

// <deprecated>
fn deprecated() -> impl IntoView {
    view! {
        <TypeTable>
            <TypeTableItem name="value" ty="string">"Current expanded item."</TypeTableItem>
            <TypeTableItem deprecated=true name="open" optional=true ty="boolean">
                "Use "<code>"value"</code>" / "<code>"defaultValue"</code>" instead."
            </TypeTableItem>
            <TypeTableItem name="onValueChange" optional=true ty="(details: { value: string[] }) => void">"Called when expanded items change."</TypeTableItem>
        </TypeTable>
    }
}
// </deprecated>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <TypeTable>
            <TypeTableItem name="value" ty="string">"Which item is expanded."</TypeTableItem>
            <TypeTableItem default_value="false" disabled=true name="disabled" optional=true ty="boolean">"This row cannot be opened."</TypeTableItem>
            <TypeTableItem name="className" optional=true ty="string">"Class names on the item."</TypeTableItem>
        </TypeTable>
    }
}
// </disabled>

// <optional>
fn optional() -> impl IntoView {
    view! {
        <TypeTable>
            <TypeTableItem name="id" ty="string">"Required identifier."</TypeTableItem>
            <TypeTableItem name="label" optional=true ty="string">"Visible label. Falls back to "<code>"id"</code>" when omitted."</TypeTableItem>
            <TypeTableItem default_value="false" name="disabled" optional=true ty="boolean">"Disable this control."</TypeTableItem>
        </TypeTable>
    }
}
// </optional>

// <single>
fn single() -> impl IntoView {
    view! { <TypeTable multiple=false>{item_rows()}</TypeTable> }
}
// </single>

// <size_compact>
fn size_compact() -> impl IntoView {
    view! { <TypeTable size=TypeTableSize::Compact>{item_rows()}</TypeTable> }
}
// </size_compact>
