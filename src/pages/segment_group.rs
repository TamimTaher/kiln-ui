use crate::site::Doc;
use crate::ui::button::{Button, Size};
use crate::ui::segment_group::{SegmentGroup, SegmentGroupItem, SegmentGroupItemText, SegmentVariant};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const DOC: Doc = Doc {
    slug: "segment-group",
    group: "Selection",
    title: "Segment Group",
    icon: crate::icons::NAV_SEGMENT,
    summary: "A short row of options with one picked and a highlight that slides to it, for view switchers and filters.",
    intro: "A segment group is a short row of options where one is picked at a time, often called a segmented control, with a highlight that slides to the choice. It suits a setting that changes something in place: list or grid, monthly or yearly, day, week or month. When each option should show its own panel, use Tabs. In a form, or when the options need a line of description, a Radio Group reads better.",
    file: "src/ui/segment_group.rs",
    source: include_str!("../ui/segment_group.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::segment_group::{SegmentGroup, SegmentGroupItem, SegmentGroupItemText};

view! {
    <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile">
        {["Profile", "Account", "Security", "Notifications"]
            .into_iter()
            .map(|item| view! {
                <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                    <SegmentGroupItemText>{item}</SegmentGroupItemText>
                </SegmentGroupItem>
            })
            .collect_view()}
    </SegmentGroup>
}"#,
    a11y: "SegmentGroup is a radiogroup and each item holds a native radio button that reports whether it is checked, so a screen reader announces the options as one set and says which is on. The group is a single tab stop on the checked item, and the arrow keys move the choice. Name the group with `label`, or `labelled_by` with the id of a visible heading. An item that shows only an icon needs `label` on its SegmentGroupItem.",
    keys: &[
        ("Tab", "Moves focus into the group, onto the checked item when there is one."),
        ("Space", "When focus is on an unchecked item, checks it."),
        ("Arrow Right / Down", "Moves focus to the next item and checks it, skipping disabled items, and from the last item back to the first."),
        ("Arrow Left / Up", "Moves focus to the previous item and checks it, skipping disabled items, and from the first item to the last."),
    ],
    demos: &[
        ("controlled", "Controlled", "Profile starts picked among four settings sections, and the parent's signal holds the value. Each change arrives as the new string, and the demo writes it back. Hold the value when something else on the page follows the choice, such as a heading or the content below. Otherwise `default_value` is enough."),
        ("custom_indicator", "Custom indicator", "The group already renders its indicator, so this demo restyles it: a class on SegmentGroup tints the element whose data-slot is `segment-group-indicator` with a translucent primary. Security is disabled, and the arrow keys skip it."),
        ("disabled", "Disabled", "With `disabled` on SegmentGroup, every item is off, the selected Profile included, and the highlight stays where it was. Nothing answers a click or a key. Use it while the choice is shown but locked, for example until a form above it is valid."),
        ("disabled_item", "Disabled item", "Security has `disabled` on its own SegmentGroupItem, so a click does nothing and the arrow keys pass over it, while the other three still work. The item stays in the row, dimmed, so the missing choice isn't a mystery."),
        ("form", "Form", "Monthly and Yearly sit in a form under a Billing period heading, which names the group through `labelled_by`. With `name` set to billing, the checked item's value goes out with the form, and the line under Continue shows what was sent."),
        ("indicator_on_hover", "Indicator on hover", "The highlight follows the pointer: hovering an item points the controlled value at it, a click commits it, and leaving returns the highlight to the committed choice. There is no hover prop, only state. Keep this to a view switcher that sits outside a form."),
        ("orientation_horizontal", "Orientation horizontal", "Horizontal, the default, puts the four items in one row exactly as in the first demo, with the highlight sliding sideways. The row suits labels short enough to fit the width without wrapping."),
        ("orientation_vertical", "Orientation vertical", "`vertical` stacks the four items in a column, each row as wide as the group, and the highlight moves up and down. Use a column in a sidebar, or when the labels are too long for one row."),
        ("variant_underline", "Variant underline", "`variant` set to `Underline` drops the filled pill: the group draws a bottom border, and the indicator becomes a 2 pixel primary bar under the selected label. Use it when the row should read like section links on a settings page while still only changing a value."),
        ("variant_underline_vertical", "Variant underline vertical", "The underline style also works in a column. The border runs down the left edge and the indicator is a 2 pixel bar on it, beside the selected row. Use it for a settings sidebar that should look like a list of links."),
    ],
    demo_source: include_str!("segment_group.rs"),
    render,
    api: &[
        (
            "SegmentGroup",
            &[
                ("name", "Option<String>", "auto", "The form field name."),
                ("default_value", "Option<String>", "None", "The value picked at the start."),
                ("value", "Option<Signal<String>>", "None", "The picked value, when you keep it."),
                ("on_value_change", "Option<Callback<String>>", "None", "Runs with the newly picked value."),
                ("variant", "SegmentVariant", "Default", "`Default` (a pill) or `Underline`."),
                ("vertical", "bool", "false", "Stacks the items."),
                ("disabled", "MaybeProp<bool>", "false", "Disables every item."),
                ("label", "Option<String>", "None", "Names the group."),
                ("labelled_by", "Option<String>", "None", "The id of a heading that names the group."),
                ("class", "String", "\"\"", "Extra classes. A corner radius here carries to the items and the indicator."),
            ],
        ),
        (
            "SegmentGroupItem",
            &[
                ("value", "String", "", "What the group reports while it is picked."),
                ("disabled", "MaybeProp<bool>", "false", "Can't be picked; the arrow keys skip it."),
                ("label", "Option<String>", "None", "Its accessible name, for an icon-only item."),
                ("class", "String", "\"\"", "Extra classes, such as padding and text size."),
            ],
        ),
        ("SegmentGroupItemText", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(
    hero, controlled, custom_indicator, disabled, disabled_item, form, indicator_on_hover,
    orientation_horizontal, orientation_vertical, variant_underline, variant_underline_vertical,
);

// <hero>
fn hero() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile">
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    let (value, set_value) = signal("Profile".to_string());
    view! {
        <SegmentGroup
            label="Settings section"
            class="rounded-[10px]"
            value=value
            on_value_change=move |picked: String| set_value.set(picked)
        >
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </controlled>

// <custom_indicator>
fn custom_indicator() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup
            label="Settings section"
            class="rounded-[10px] *:data-[slot=segment-group-indicator]:bg-primary/40"
            default_value="Profile"
        >
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item disabled=item == "Security" class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </custom_indicator>

// <disabled>
fn disabled() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile" disabled=true>
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </disabled>

// <disabled_item>
fn disabled_item() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile">
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item disabled=item == "Security" class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </disabled_item>

// <form>
fn form() -> impl IntoView {
    let (received, set_received) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let form = event_target::<web_sys::HtmlFormElement>(&ev);
        let billing = web_sys::FormData::new_with_form(&form).ok().and_then(|data| data.get("billing").as_string());
        set_received.set(format!("Sent billing={}", billing.unwrap_or_default()));
    };
    // `Button` is always `type="button"`, so it asks its form to submit.
    let send = move |ev: leptos::ev::MouseEvent| {
        let form = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|el| el.closest("form").ok().flatten())
            .and_then(|form| form.dyn_into::<web_sys::HtmlFormElement>().ok());
        if let Some(form) = form {
            let _ = form.request_submit();
        }
    };
    view! {
        <form class="flex flex-col items-center gap-3 text-sm" on:submit=submit>
            <p class="font-medium" id="billing-period">"Billing period"</p>
            <SegmentGroup labelled_by="billing-period" class="rounded-[10px]" default_value="monthly" name="billing">
                <SegmentGroupItem value="monthly" class="px-2 py-1.5 text-sm">
                    <SegmentGroupItemText>"Monthly"</SegmentGroupItemText>
                </SegmentGroupItem>
                <SegmentGroupItem value="yearly" class="px-2 py-1.5 text-sm">
                    <SegmentGroupItemText>"Yearly"</SegmentGroupItemText>
                </SegmentGroupItem>
            </SegmentGroup>
            <Button size=Size::Sm on:click=send>"Continue"</Button>
            <p class="min-h-5 text-muted-foreground" role="status">{received}</p>
        </form>
    }
}
// </form>

// <indicator_on_hover>
fn indicator_on_hover() -> impl IntoView {
    let pages = ["Profile", "Account", "Security", "Notifications"];
    let (value, set_value) = signal("Profile".to_string());
    let (hover, set_hover) = signal(None::<String>);
    let shown = Signal::derive(move || hover.get().unwrap_or_else(|| value.get()));
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" value=shown>
            {pages
                .into_iter()
                .map(|page| {
                    view! {
                        <SegmentGroupItem
                            value=page
                            class="px-2 py-1.5 text-sm"
                            on:click=move |_| set_value.set(page.to_string())
                            on:mouseenter=move |_| set_hover.set(Some(page.to_string()))
                            on:mouseleave=move |_| set_hover.set(None)
                        >
                            <SegmentGroupItemText>{page}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </indicator_on_hover>

// <orientation_horizontal>
fn orientation_horizontal() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile" vertical=false>
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </orientation_horizontal>

// <orientation_vertical>
fn orientation_vertical() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" class="rounded-[10px]" default_value="Profile" vertical=true>
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </orientation_vertical>

// <variant_underline>
fn variant_underline() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup label="Settings section" default_value="Profile" variant=SegmentVariant::Underline>
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </variant_underline>

// <variant_underline_vertical>
fn variant_underline_vertical() -> impl IntoView {
    let items = ["Profile", "Account", "Security", "Notifications"];
    view! {
        <SegmentGroup
            label="Settings section"
            default_value="Profile"
            vertical=true
            variant=SegmentVariant::Underline
        >
            {items
                .into_iter()
                .map(|item| {
                    view! {
                        <SegmentGroupItem value=item class="px-2 py-1.5 text-sm">
                            <SegmentGroupItemText>{item}</SegmentGroupItemText>
                        </SegmentGroupItem>
                    }
                })
                .collect_view()}
        </SegmentGroup>
    }
}
// </variant_underline_vertical>
