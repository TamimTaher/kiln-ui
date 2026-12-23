use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::button::{Size, Variant};
use crate::ui::data_list::*;
use crate::ui::toggle_tooltip::{Side, ToggleTooltip};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "data-list",
    group: "Data",
    title: "Data List",
    icon: crate::icons::NAV_DATA_LIST,
    summary: "Label and value pairs for one record, like an order or a user profile, marked up as a real dl.",
    intro: "A data list shows the facts about one thing as pairs of a label and a value: the customer on an order page, the plan and region of a server, the fields of a profile. Labels sit beside their values, or above them in a narrow column. When there are many records with the same fields and people compare them down a column, use a Table instead. For a list of things people open or act on, an Item fits better.",
    file: "src/ui/data_list.rs",
    source: include_str!("../ui/data_list.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::data_list::*;

view! {
    <DataList>
        <DataListItem>
            <DataListItemLabel>"Status"</DataListItemLabel>
            <DataListItemValue>"Active"</DataListItemValue>
        </DataListItem>
    </DataList>
}"#,
    a11y: "DataList renders a dl, and each item is a div that groups a dt for the label and a dd for the value, a layout HTML allows inside a description list. Browsers pass that structure on to assistive technology as terms and their definitions, and the component adds no role, ARIA attribute or focus stop of its own. What stays with you: keep one label and one value in each item. An icon-only button in a label needs a name, as in the Info tip demo.",
    keys: &[],
    demos: &[
        ("info_tip", "Info tip", "Three metrics, each with a small info button after its label that opens a Toggle Tooltip holding one line about the number, such as what Sales counts. The tooltip opens on click or tap, so it works on a phone, and each button's name says which metric it explains. Use it when a figure needs a sentence of definition, which would clutter the list if it were printed under every row."),
        ("orientation_horizontal", "Orientation horizontal", "A first name, a last name and an email address, with each label in a column at least 6rem wide and its value filling the rest of the row. This is the default, set here as `Horizontal` for clarity. It reads best on a profile or an order summary whose values are a word or two long."),
        ("orientation_vertical", "Orientation vertical", "The same three fields with `orientation` set to `Vertical`, so each label sits above its value and the gap between them shrinks. Pick it for a narrow sidebar, a card on a phone, or values that wrap over several lines, where a column of labels would squeeze them. Labels lose their minimum width here, since each one has a line to itself."),
        ("separator", "Separator", "A contact record of five fields, from first name to street address, with `divide-y` on DataList drawing a line between items. The line is Tailwind's bottom border on every item but the last, not a separate component. Add it once a list is long enough that the eye loses which value belongs to which label, and leave it off a list of three."),
        ("with_badge", "With badge", "An account summary where status shows as an outline Badge reading Active, plan as a solid Pro badge, and region as plain text. Use badges for the one or two values people scan for, a state or a tier, and keep everything else as text so the badges still stand out."),
    ],
    demo_source: include_str!("data_list.rs"),
    render,
    api: &[
        ("DataList", &[("orientation", "DataListOrientation", "Horizontal", "`Horizontal` or `Vertical`, for each item."), ("class", "String", "\"\"", "Extra classes.")]),
        ("DataListItem / DataListItemLabel / DataListItemValue", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, info_tip, orientation_horizontal, orientation_vertical, separator, with_badge);

// <hero>
fn hero() -> impl IntoView {
    let data = [("New Users", "234"), ("Sales", "£3,450"), ("Revenue", "£12,340")];
    view! {
        <DataList>
            {data
                .map(|(label, value)| view! {
                    <DataListItem>
                        <DataListItemLabel>{label}</DataListItemLabel>
                        <DataListItemValue>{value}</DataListItemValue>
                    </DataListItem>
                })
                .collect_view()}
        </DataList>
    }
}
// </hero>

// <info_tip>
fn info_tip() -> impl IntoView {
    let data = [
        ("New Users", "234", "Total new user signups this month"),
        ("Sales", "£3,450", "Revenue from product sales this month"),
        ("Revenue", "£12,340", "Total revenue in the last quarter"),
    ];
    view! {
        <DataList>
            {data
                .map(|(label, value, info)| view! {
                    <DataListItem>
                        <DataListItemLabel class="inline-flex items-center gap-1.5">
                            {label}
                            <ToggleTooltip label=format!("Info about {label}") side=Side::Top size=Size::IconSm variant=Variant::Ghost>
                                {info}
                            </ToggleTooltip>
                        </DataListItemLabel>
                        <DataListItemValue>{value}</DataListItemValue>
                    </DataListItem>
                })
                .collect_view()}
        </DataList>
    }
}
// </info_tip>

// <orientation_horizontal>
fn orientation_horizontal() -> impl IntoView {
    view! {
        <DataList orientation=DataListOrientation::Horizontal>
            <DataListItem><DataListItemLabel>"First Name"</DataListItemLabel><DataListItemValue>"Jassie"</DataListItemValue></DataListItem>
            <DataListItem><DataListItemLabel>"Last Name"</DataListItemLabel><DataListItemValue>"Bhatia"</DataListItemValue></DataListItem>
            <DataListItem><DataListItemLabel>"Email"</DataListItemLabel><DataListItemValue>"jassie@example.com"</DataListItemValue></DataListItem>
        </DataList>
    }
}
// </orientation_horizontal>

// <orientation_vertical>
fn orientation_vertical() -> impl IntoView {
    view! {
        <DataList orientation=DataListOrientation::Vertical>
            <DataListItem><DataListItemLabel>"First Name"</DataListItemLabel><DataListItemValue>"Jassie"</DataListItemValue></DataListItem>
            <DataListItem><DataListItemLabel>"Last Name"</DataListItemLabel><DataListItemValue>"Bhatia"</DataListItemValue></DataListItem>
            <DataListItem><DataListItemLabel>"Email"</DataListItemLabel><DataListItemValue>"jassie@example.com"</DataListItemValue></DataListItem>
        </DataList>
    }
}
// </orientation_vertical>

// <separator>
fn separator() -> impl IntoView {
    let data = [
        ("First Name", "Jassie"),
        ("Last Name", "Bhatia"),
        ("Email", "jassie@example.com"),
        ("Phone", "1234567890"),
        ("Address", "1234 Main St, Anytown, USA"),
    ];
    view! {
        <DataList class="divide-y">
            {data
                .map(|(label, value)| view! {
                    <DataListItem>
                        <DataListItemLabel>{label}</DataListItemLabel>
                        <DataListItemValue>{value}</DataListItemValue>
                    </DataListItem>
                })
                .collect_view()}
        </DataList>
    }
}
// </separator>

// <with_badge>
fn with_badge() -> impl IntoView {
    view! {
        <DataList>
            <DataListItem>
                <DataListItemLabel>"Status"</DataListItemLabel>
                <DataListItemValue><Badge variant=BadgeVariant::Outline>"Active"</Badge></DataListItemValue>
            </DataListItem>
            <DataListItem>
                <DataListItemLabel>"Plan"</DataListItemLabel>
                <DataListItemValue><Badge>"Pro"</Badge></DataListItemValue>
            </DataListItem>
            <DataListItem>
                <DataListItemLabel>"Region"</DataListItemLabel>
                <DataListItemValue>"eu-west-1"</DataListItemValue>
            </DataListItem>
        </DataList>
    }
}
// </with_badge>
