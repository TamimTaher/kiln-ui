use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldDescription, FieldLabel};
use crate::ui::input::*;
use crate::ui::label::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "label",
    group: "Inputs",
    title: "Label",
    icon: crate::icons::NAV_LABEL,
    summary: "A form label that names an input or a checkbox, and focuses or toggles it when its text is clicked.",
    intro: "Label is a `<label>` for one form control. Its text becomes the name a screen reader reads for the control, and clicking it focuses an input or toggles a checkbox. Link it with `html_for` set to the control's id, or put the control inside it. Use FieldLabel inside a Field when the control also needs a description or an error message.",
    file: "src/ui/label.rs",
    source: include_str!("../ui/label.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::input::Input;
use crate::ui::label::Label;

view! {
    <Label html_for="email">"Email"</Label>
    <Input attr:id="email" attr:r#type="email" />
}"#,
    a11y: "Label renders a native `<label>`, so the browser does the work: its text names the control for a screen reader, and clicking it focuses or toggles the control. That happens for native form elements: inputs, checkboxes, radios, selects and textareas. `html_for` must match the control's id, and each id must be unique on the page. For a custom control that isn't a form element, give the label an `attr:id` and set the control's `aria-labelledby` to it.",
    keys: &[("(none)", "A label takes no focus. Its control handles the keys.")],
    demos: &[
        ("with_input", "With input", "A label above a text field. Clicking Email puts the cursor in the field, and a screen reader reads Email as the field's name."),
        ("field", "In a field", "FieldLabel ties the visible label to the input, and the description shares what the email address will be used for."),
        ("wrapping", "Wrapping", "The checkbox sits inside the label, so no id is needed: clicking anywhere on the row toggles it. Use this when the control and its text always travel together."),
        ("disabled", "Disabled", "When the control inside the label is disabled, the label fades with it and shows a not-allowed cursor, so the whole row reads as unavailable."),
        ("rtl", "RTL", "A checkbox and a clickable label in Arabic or Hebrew. The checkbox sits on the right and the label follows in reading order."),
    ],
    demo_source: include_str!("label.rs"),
    render,
    api: &[(
        "Label",
        &[
            ("html_for", "Option<String>", "None", "The id of the control it names."),
            ("class", "String", "\"\"", "Extra classes."),
            ("children", "Children", "required", "The label text, and optionally the control itself."),
        ],
    )],
};

demos!(hero, with_input, field, wrapping, disabled, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="flex items-center gap-2">
            <Checkbox id="terms" />
            <Label html_for="terms">"Accept terms and conditions"</Label>
        </div>
    }
}
// </hero>

// <with_input>
fn with_input() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <Label html_for="label-email">"Email"</Label>
            <Input attr:id="label-email" attr:r#type="email" attr:placeholder="you@example.com" />
        </div>
    }
}
// </with_input>

// <field>
fn field() -> impl IntoView {
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="label-field-email">"Your email address"</FieldLabel>
            <Input attr:id="label-field-email" attr:r#type="email" attr:aria-describedby="label-field-hint" />
            <FieldDescription id="label-field-hint">"We'll use this address to send your receipt."</FieldDescription>
        </Field>
    }
}
// </field>

// <wrapping>
fn wrapping() -> impl IntoView {
    view! {
        <Label>
            <input type="checkbox" class="size-4 accent-primary" />
            "Email me about new features"
        </Label>
    }
}
// </wrapping>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Label>
            <input type="checkbox" disabled=true class="size-4 accent-primary" />
            "Sync contacts (needs a paid plan)"
        </Label>
    }
}
// </disabled>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="flex items-center gap-2">
            <Checkbox id="terms-rtl" />
            <Label html_for="terms-rtl">{lang.text("قبول الشروط والأحكام", "אישור התנאים וההגבלות")}</Label>
        </div>
    }
}
// </rtl>
