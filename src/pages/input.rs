use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, INFO};
use crate::site::Doc;
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::*;
use crate::ui::button_group::*;
use crate::ui::field::*;
use crate::ui::input::*;
use crate::ui::input_group::*;
use crate::ui::select::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "input",
    group: "Inputs",
    title: "Input",
    icon: crate::icons::NAV_INPUT,
    summary: "A one-line text input for names, emails, searches and files, labeled with Field and styled for disabled and invalid states.",
    intro: "Input is a one-line text box for a name, an email address, a search term, a password or a file picked with the browser's own button. It renders a native `<input>`, so `type`, `name`, `required` and autofill work the way the browser defines them. Set them with `attr:`; the type is written `attr:r#type`, because `type` is a reserved word in Rust. When the answer runs to more than one line, use a Textarea. When an icon, a unit or a button belongs inside the box, build it with Input Group, and give every field a label with Field.",
    file: "src/ui/input.rs",
    source: include_str!("../ui/input.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::field::{Field, FieldDescription, FieldLabel};
use crate::ui::input::Input;

view! {
    <Field>
        <FieldLabel html_for="email">"Email"</FieldLabel>
        <Input attr:id="email" attr:r#type="email" attr:placeholder="you@example.com" />
        <FieldDescription>"We'll never share it."</FieldDescription>
    </Field>
}"#,
    a11y: "Input renders a native `<input>`, so typing, selection, autofill and the phone keyboard that `type` picks all come from the browser, with no keys of its own. What it can't supply is a name. Give it a `FieldLabel` pointed at its `attr:id`, and tie a hint or error to it with `attr:aria-describedby`. `attr:aria-invalid=\"true\"` turns the border red and tells a screen reader the value is wrong. Where no label shows on screen, set `attr:aria-label`, because a placeholder disappears as soon as someone types.",
    keys: &[("(none)", "The browser's own: typing, selection and Tab.")],
    demos: &[
        ("basic", "Basic", "A lone input with \"Enter text\" as its placeholder and nothing around it. Use it where something else on screen already says what goes in the box, and give it an `attr:aria-label` so a screen reader has a name too."),
        ("field", "Field", "Username, with its label above the box and a line under it about picking a unique name. Clicking Username focuses the box. This is the shape to start from for any form field."),
        ("field_group", "Field group", "A name field, then an email field with a note about where updates go, then Reset and Submit side by side. `FieldGroup` stacks the fields with one even gap. The group sits in a `<form>`, so Reset clears both fields."),
        ("disabled", "Disabled", "The email box is disabled, so it can't be focused or edited, Tab skips it, and its value stays out of the form data. `disabled` on Field fades the label to match."),
        ("invalid", "Invalid", "`invalid` on Field and `aria-invalid` on the input turn the label and the box's border to the destructive color and tell a screen reader the value is wrong. In a real form, say what to fix in a `FieldError`."),
        ("file", "File", "A Picture field whose input has `type` set to `file`, so the box holds the browser's own file button and the name of the file picked. Use it for one upload in a settings form; for drag and drop or a list of files, use File Upload."),
        ("inline", "Inline", "A search box and a Search button on one row, laid side by side by `orientation` set to `Horizontal` on Field. There is no label on screen, so the input carries `attr:aria-label`."),
        ("grid", "Grid", "First name and last name side by side, in a two-column grid. Keep this layout to short values such as names, or add a breakpoint that stacks them on a phone."),
        ("required", "Required", "The label ends in a red asterisk and the input is `required`, so a form around it won't submit while the box is empty. The asterisk is hidden from screen readers; `required` is what tells them."),
        ("badge", "Badge", "Webhook URL, with a Beta badge at the end of the label row. The badge sits inside the label, so a screen reader hears \"Webhook URL Beta\" as the field's name."),
        ("input_group", "Input group", "The Website URL field shows `https://` before the text and an info icon after it, inside one border. That is an Input Group, with the prefix and icon as addons."),
        ("button_group", "Button group", "A search input and a Search button joined into one control by a Button Group. Use it when the button belongs to that one field."),
        ("form", "Form", "A contact form with a required name, email, phone, country and address. Phone and country sit side by side when the preview has room."),
        ("rtl", "RTL", "An API key field in Arabic or Hebrew, with its label, caret, and hint aligned from the right."),
    ],
    demo_source: include_str!("input.rs"),
    render,
    api: &[("Input", &[("class", "String", "\"\"", "Extra classes, such as a width. Everything else goes on with `attr:` and `on:`.")])],
};

demos!(
    hero, basic, field, field_group, disabled, invalid, file, inline, grid, required, badge,
    input_group, button_group, form, rtl,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-api-key">"API Key"</FieldLabel>
            <Input attr:id="input-api-key" attr:r#type="password" attr:placeholder="sk-..." />
            <FieldDescription>"Your API key is encrypted and stored securely."</FieldDescription>
        </Field>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! { <Input class="max-w-xs" attr:aria-label="Enter text" attr:placeholder="Enter text" /> }
}
// </basic>

// <field>
fn field() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-username">"Username"</FieldLabel>
            <Input attr:id="input-username" attr:placeholder="Enter your username" />
            <FieldDescription>"Choose a unique username for your account."</FieldDescription>
        </Field>
    }
}
// </field>

// <field_group>
fn field_group() -> impl IntoView {
    view! {
        <form class="w-full max-w-xs" on:submit=|ev| ev.prevent_default()>
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="fieldgroup-name">"Name"</FieldLabel>
                    <Input attr:id="fieldgroup-name" attr:placeholder="Jordan Lee" />
                </Field>
                <Field>
                    <FieldLabel html_for="fieldgroup-email">"Email"</FieldLabel>
                    <Input attr:id="fieldgroup-email" attr:r#type="email" attr:placeholder="name@example.com" />
                    <FieldDescription>"We'll send updates to this address."</FieldDescription>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Button variant=Variant::Outline attr:r#type="reset">"Reset"</Button>
                    <Button attr:r#type="submit">"Submit"</Button>
                </Field>
            </FieldGroup>
        </form>
    }
}
// </field_group>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Field class="max-w-xs" disabled=true>
            <FieldLabel html_for="input-disabled">"Email"</FieldLabel>
            <Input attr:id="input-disabled" attr:r#type="email" attr:placeholder="Email" attr:disabled=true />
            <FieldDescription>"This field is currently disabled."</FieldDescription>
        </Field>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <Field class="max-w-xs" invalid=true>
            <FieldLabel html_for="input-invalid">"Invalid Input"</FieldLabel>
            <Input attr:id="input-invalid" attr:placeholder="Error" attr:aria-invalid="true" />
            <FieldDescription>"This field contains validation errors."</FieldDescription>
        </Field>
    }
}
// </invalid>

// <file>
fn file() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-picture">"Picture"</FieldLabel>
            <Input attr:id="input-picture" attr:r#type="file" />
            <FieldDescription>"Select a picture to upload."</FieldDescription>
        </Field>
    }
}
// </file>

// <inline>
fn inline() -> impl IntoView {
    view! {
        <Field class="max-w-xs" orientation=FieldOrientation::Horizontal>
            <Input attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <Button>"Search"</Button>
        </Field>
    }
}
// </inline>

// <grid>
fn grid() -> impl IntoView {
    view! {
        <FieldGroup class="grid max-w-xs grid-cols-2">
            <Field class="min-w-0">
                <FieldLabel html_for="input-first-name">"First Name"</FieldLabel>
                <Input attr:id="input-first-name" attr:placeholder="Jordan" />
            </Field>
            <Field class="min-w-0">
                <FieldLabel html_for="input-last-name">"Last Name"</FieldLabel>
                <Input attr:id="input-last-name" attr:placeholder="Lee" />
            </Field>
        </FieldGroup>
    }
}
// </grid>

// <required>
fn required() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-required">
                "Required Field"
                <span aria-hidden="true" class="text-destructive">
                    "*"
                </span>
            </FieldLabel>
            <Input attr:id="input-required" attr:required=true attr:placeholder="This field is required" />
            <FieldDescription>"This field must be filled out."</FieldDescription>
        </Field>
    }
}
// </required>

// <badge>
fn badge() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-webhook" class="w-full">
                "Webhook URL"
                <Badge variant=BadgeVariant::Secondary class="ms-auto">"Beta"</Badge>
            </FieldLabel>
            <Input attr:id="input-webhook" attr:r#type="url" attr:placeholder="https://api.example.com/webhook" />
        </Field>
    }
}
// </badge>

// <input_group>
fn input_group() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-group-url">"Website URL"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="input-group-url" attr:placeholder="example.com" />
                <InputGroupAddon>
                    <InputGroupText>"https://"</InputGroupText>
                </InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Icon d=INFO />
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
// </input_group>

// <button_group>
fn button_group() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="input-button-group">"Search"</FieldLabel>
            <ButtonGroup class="w-full">
                <Input attr:id="input-button-group" attr:placeholder="Type to search..." />
                <Button variant=Variant::Outline>"Search"</Button>
            </ButtonGroup>
        </Field>
    }
}
// </button_group>

// <form>
fn form() -> impl IntoView {
    let submitted = RwSignal::new(false);
    view! {
        <form class="@container w-full max-w-sm"
            on:reset=move |_| submitted.set(false)
            on:submit=move |ev| {
                ev.prevent_default();
                submitted.set(true);
            }
        >
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="form-name">"Name"</FieldLabel>
                    <Input attr:id="form-name" attr:required=true attr:placeholder="Evil Rabbit" />
                </Field>
                <Field>
                    <FieldLabel html_for="form-email">"Email"</FieldLabel>
                    <Input attr:id="form-email" attr:r#type="email" attr:placeholder="john@example.com" attr:aria-describedby="form-email-hint" />
                    <FieldDescription id="form-email-hint">"We'll use this address to reply."</FieldDescription>
                </Field>
                <div class="grid gap-4 @xs:grid-cols-2">
                    <Field>
                        <FieldLabel html_for="form-phone">"Phone"</FieldLabel>
                        <Input attr:id="form-phone" attr:r#type="tel" attr:placeholder="+1 (555) 123-4567" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="form-country">"Country"</FieldLabel>
                        <Select label="Country" id="form-country" class="w-full">
                            <option value="us" selected=true>"United States"</option>
                            <option value="uk">"United Kingdom"</option>
                            <option value="ca">"Canada"</option>
                        </Select>
                    </Field>
                </div>
                <Field>
                    <FieldLabel html_for="form-address">"Address"</FieldLabel>
                    <Input attr:id="form-address" attr:placeholder="123 Main St" />
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Button variant=Variant::Outline attr:r#type="reset">"Cancel"</Button>
                    <Button attr:r#type="submit">"Submit"</Button>
                </Field>
            </FieldGroup>
            <p class="text-sm text-muted-foreground" role="status">{move || submitted.get().then_some("Contact information submitted.")}</p>
        </form>
    }
}
// </form>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="w-full max-w-xs">
            <Field>
                <FieldLabel html_for="input-rtl-api-key">{lang.text("مفتاح API", "מפתח API")}</FieldLabel>
                <Input attr:id="input-rtl-api-key" attr:r#type="password" attr:placeholder="sk-..."
                    attr:aria-describedby="input-rtl-api-key-hint" />
                <FieldDescription id="input-rtl-api-key-hint">
                    {lang.text("مفتاح API الخاص بك مشفر ومخزن بأمان.", "מפתח ה־API שלך מוצפן ונשמר בצורה מאובטחת.")}
                </FieldDescription>
            </Field>
        </div>
    }
}
// </rtl>
