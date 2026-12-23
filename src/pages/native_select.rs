use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::native_select::{NativeSelect, NativeSelectOptGroup, NativeSelectOption};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "native-select",
    group: "Selection",
    title: "Native Select",
    icon: crate::icons::CHEVRON_DOWN,
    summary: "The browser's own select, styled like your inputs, with option groups and an invalid state. Phones get their system picker.",
    intro: "Native Select is the browser's own `<select>`, given the same border, height and focus ring as your inputs. The open list is the one the browser or the phone draws, so it scrolls, jumps to typed letters and works before your WebAssembly has loaded. When the open list has to match your design or hold icons and descriptions, use a Select. When people need to type to find an option, use a Combobox.",
    file: "src/ui/native_select.rs",
    source: include_str!("../ui/native_select.rs"),
    depends: &[],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::native_select::{NativeSelect, NativeSelectOption};

view! {
    <NativeSelect label="Status">
        <NativeSelectOption value="">"Select status"</NativeSelectOption>
        <NativeSelectOption value="todo">"Todo"</NativeSelectOption>
        <NativeSelectOption value="in-progress">"In Progress"</NativeSelectOption>
        <NativeSelectOption value="done">"Done"</NativeSelectOption>
    </NativeSelect>
}"#,
    a11y: "The component is a plain `<select>`, so its role, its keyboard handling and the open list all come from the browser, and a phone opens its own picker. The label is yours to add: give NativeSelect an `id` and point a FieldLabel at it with `html_for`, as the Field demo does, or set `label`. The chevron beside the select is decorative and hidden from screen readers.",
    keys: &[],
    demos: &[
        ("field", "Field", "A Department picker in a Field, with a FieldLabel above it and a FieldDescription under it. The label's `html_for` points at the select's `id`, and `described_by` adds the description to the select's `aria-describedby`. Start here for a form, where every select needs a name a screen reader can say."),
        ("groups", "Groups", "A department picker with a Select department prompt and three NativeSelectOptGroup groups, Engineering, Sales and Operations, with three roles each. Each group's label becomes a heading the browser draws in the open list, and the heading itself can't be picked."),
        ("disabled", "Disabled", "`disabled` on NativeSelect disables the `<select>` itself, and the wrapper fades to half opacity with it. The browser skips a disabled select when tabbing and leaves it out of the data a form submits. Use it for a choice that waits on an earlier answer."),
        ("invalid", "Invalid", "`invalid` sets `aria-invalid`, which turns the border red with a soft ring and tells screen readers the value is wrong. Nothing here says what's wrong, so pair it with a message in a Field after a submit fails."),
        ("rtl", "RTL", "Choose a status in Arabic or Hebrew. The text and open list read right to left, and the chevron sits on the left edge."),
    ],
    demo_source: include_str!("native_select.rs"),
    render,
    api: &[
        (
            "NativeSelect",
            &[
                ("id", "Option<String>", "None", "For a label's `html_for`."),
                ("name", "Option<String>", "None", "Posts the choice with a form."),
                ("value", "Option<Signal<String>>", "None", "The chosen value, when you keep it."),
                ("on_change", "Option<Callback<String>>", "None", "Runs with the new value."),
                ("size", "NativeSelectSize", "Md", "`Sm` or `Md`."),
                ("disabled", "MaybeProp<bool>", "false", "No choosing, faded, left out of the form."),
                ("invalid", "MaybeProp<bool>", "false", "A red border and ring."),
                ("required", "bool", "false", "The form won't submit on the empty prompt."),
                ("label", "Option<String>", "None", "Its accessible name where no label points at it."),
                ("described_by", "Option<String>", "None", "The id of a hint that describes it."),
                ("class", "String", "\"w-fit\"", "Classes for the wrapper; replaces the default width."),
            ],
        ),
        (
            "NativeSelectOption",
            &[
                ("value", "String", "", "What the form sends. Empty for a prompt."),
                ("disabled", "MaybeProp<bool>", "false", "Can't be picked."),
            ],
        ),
        ("NativeSelectOptGroup", &[("label", "String", "", "The group's heading in the open list.")]),
    ],
};

demos!(hero, field, groups, disabled, invalid, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <NativeSelect label="Status">
            <NativeSelectOption value="">"Select status"</NativeSelectOption>
            <NativeSelectOption value="todo">"Todo"</NativeSelectOption>
            <NativeSelectOption value="in-progress">"In Progress"</NativeSelectOption>
            <NativeSelectOption value="done">"Done"</NativeSelectOption>
            <NativeSelectOption value="cancelled">"Cancelled"</NativeSelectOption>
        </NativeSelect>
    }
}
// </hero>

// <field>
fn field() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="native-select-department">"Department"</FieldLabel>
            <NativeSelect
                id="native-select-department"
                described_by="native-select-department-hint"
                class="w-full"
            >
                <NativeSelectOption value="">"Select department"</NativeSelectOption>
                <NativeSelectOption value="engineering">"Engineering"</NativeSelectOption>
                <NativeSelectOption value="design">"Design"</NativeSelectOption>
                <NativeSelectOption value="marketing">"Marketing"</NativeSelectOption>
                <NativeSelectOption value="sales">"Sales"</NativeSelectOption>
            </NativeSelect>
            <FieldDescription id="native-select-department-hint">"The team your manager is on."</FieldDescription>
        </Field>
    }
}
// </field>

// <groups>
fn groups() -> impl IntoView {
    view! {
        <NativeSelect label="Department">
            <NativeSelectOption value="">"Select department"</NativeSelectOption>
            <NativeSelectOptGroup label="Engineering">
                <NativeSelectOption value="frontend">"Frontend"</NativeSelectOption>
                <NativeSelectOption value="backend">"Backend"</NativeSelectOption>
                <NativeSelectOption value="devops">"DevOps"</NativeSelectOption>
            </NativeSelectOptGroup>
            <NativeSelectOptGroup label="Sales">
                <NativeSelectOption value="sales-rep">"Sales Rep"</NativeSelectOption>
                <NativeSelectOption value="account-manager">"Account Manager"</NativeSelectOption>
                <NativeSelectOption value="sales-director">"Sales Director"</NativeSelectOption>
            </NativeSelectOptGroup>
            <NativeSelectOptGroup label="Operations">
                <NativeSelectOption value="support">"Customer Support"</NativeSelectOption>
                <NativeSelectOption value="product-manager">"Product Manager"</NativeSelectOption>
                <NativeSelectOption value="ops-manager">"Operations Manager"</NativeSelectOption>
            </NativeSelectOptGroup>
        </NativeSelect>
    }
}
// </groups>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <NativeSelect label="Fruit" disabled=true>
            <NativeSelectOption value="">"Disabled"</NativeSelectOption>
            <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
            <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
            <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
        </NativeSelect>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <NativeSelect label="Fruit" invalid=true>
            <NativeSelectOption value="">"Error state"</NativeSelectOption>
            <NativeSelectOption value="apple">"Apple"</NativeSelectOption>
            <NativeSelectOption value="banana">"Banana"</NativeSelectOption>
            <NativeSelectOption value="blueberry">"Blueberry"</NativeSelectOption>
        </NativeSelect>
    }
}
// </invalid>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <NativeSelect label=lang.text("الحالة", "מצב") attr:dir="rtl" attr:lang=lang.code()>
            <NativeSelectOption value="">{lang.text("اختر الحالة", "בחירת מצב")}</NativeSelectOption>
            <NativeSelectOption value="todo">{lang.text("مهام", "לביצוע")}</NativeSelectOption>
            <NativeSelectOption value="in-progress">{lang.text("قيد التنفيذ", "בביצוע")}</NativeSelectOption>
            <NativeSelectOption value="done">{lang.text("منجز", "הושלם")}</NativeSelectOption>
            <NativeSelectOption value="cancelled">{lang.text("ملغي", "בוטל")}</NativeSelectOption>
        </NativeSelect>
    }
}
// </rtl>
