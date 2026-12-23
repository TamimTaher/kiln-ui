use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::editable::*;
use crate::ui::field::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "editable",
    group: "Inputs",
    title: "Editable",
    icon: crate::icons::PENCIL,
    summary: "A value shown as text that turns into a field when clicked, then saves or cancels the change. Inline editing for names and titles.",
    intro: "An editable shows a value as plain text and turns it into a field when someone activates it, then saves the change or puts the old text back. It suits values that change now and then, in place, such as a display name on a profile card or the title of a document. When a value is edited as often as it's read, an always-open Input is clearer.",
    file: "src/ui/editable.rs",
    source: include_str!("../ui/editable.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::editable::Editable;

view! {
    <p id="name-label">"Name"</p>
    <Editable
        label_id="name-label"
        default_value="Vinicius Vicentini"
        on_change=move |name: String| save(name)
    />
}"#,
    a11y: "The text is a button in the tab order whenever `activation` isn't `None`, and the field is a real input. Give a visible label an id and pass it as `label_id`: the input takes its name from the label, and the text reads the label before the value, such as \"Name, Vinicius Vicentini\". With no label, the input is called \"editable input\". The edit, cancel and save buttons are named Edit, Cancel and Save. Escape inside the field cancels and returns focus to the text.",
    keys: &[
        ("Enter / Space / F2", "On the text, opens the field (not with `Activation::None`)."),
        ("Enter", "In the field, saves. In a multi-line field, Ctrl + Enter saves and Enter adds a line."),
        ("Escape", "Cancels and puts the old text back."),
        ("Tab", "Leaving the field saves it."),
    ],
    demos: &[
        ("activation_click", "Activation click", "Name and Username open on a single click, and tabbing past the text doesn't start an edit, which helps in a form people move through by keyboard. Enter, Space or F2 on the text opens it, and the edit button shows the way in."),
        ("activation_focus", "Activation focus", "`Activation::Focus`, the default, opens the field as soon as the text gets focus, by Tab or by a click. It's the quickest way through a short profile form; the flip side is that tabbing through the page opens every field on the way and saves each one as focus leaves it."),
        ("activation_none", "Activation none", "With `Activation::None`, clicking or focusing the text does nothing, and the edit button is the only way in. Use it when people should be able to select the text without opening it."),
        ("dblclick", "Double click", "`Activation::DblClick` leaves a single click alone and opens the field on the second, the way renaming a file works on a desktop. Enter, Space or F2 opens it from the keyboard."),
        ("controlled", "Controlled", "An Edit button in the card header opens Name and Username together and turns into Save while they're open. Both fields use `Activation::None` and take `editing` from the page's signal, so only the header button changes them."),
        ("orientation_horizontal", "Orientation horizontal", "One line of text, with cancel and save buttons on the same row while it's being edited. This is the default, for a short value such as a name or a URL slug."),
        ("orientation_vertical", "Orientation vertical", "`multiline` stacks a textarea above the buttons, which sit at the end of the row underneath. Use it for a value that runs to several lines. Enter adds a line; Ctrl + Enter saves."),
        ("without_controls", "Without controls", "`controls=false` drops the buttons. Enter saves, Escape cancels, and moving focus away saves. Use it in a dense table where the keys are enough."),
        ("size", "Size", "`size` takes `Sm`, `Md` (the default) or `Lg`."),
    ],
    demo_source: include_str!("editable.rs"),
    render,
    api: &[(
        "Editable",
        &[
            ("value", "Option<Signal<String>>", "None", "The value, when you hold it."),
            ("default_value", "String", "\"\"", "The starting value."),
            ("on_change", "Option<Callback<String>>", "None", "Runs with the new value when a change is saved."),
            ("editing", "Option<Signal<bool>>", "None", "Whether the field is open, when you hold it."),
            ("on_editing_change", "Option<Callback<bool>>", "None", "Runs when the field opens or closes."),
            ("activation", "Activation", "Focus", "`Focus`, `Click`, `DblClick` or `None`."),
            ("multiline", "bool", "false", "A textarea above the buttons."),
            ("controls", "bool", "true", "Show the edit, cancel and save buttons."),
            ("placeholder", "String", "\"Click to edit\"", "Shown while the value is empty."),
            ("label_id", "Option<String>", "None", "The id of a visible label."),
            ("size", "EditableSize", "Md", "`Sm`, `Md` or `Lg`."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(
    hero, activation_click, activation_focus, activation_none, dblclick, controlled,
    orientation_horizontal, orientation_vertical, without_controls, size,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-hero-label">"Name"</FieldLabel>
            <Editable label_id="editable-hero-label" default_value="Vinicius Vicentini" />
        </Field>
    }
}
// </hero>

// <activation_click>
fn activation_click() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field>
                <FieldLabel attr:id="editable-click-name">"Name"</FieldLabel>
                <Editable label_id="editable-click-name" activation=Activation::Click default_value="Vinicius Vicentini" />
            </Field>
            <Field>
                <FieldLabel attr:id="editable-click-user">"Username"</FieldLabel>
                <Editable label_id="editable-click-user" activation=Activation::Click default_value="vinicius" />
            </Field>
        </FieldGroup>
    }
}
// </activation_click>

// <activation_focus>
fn activation_focus() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field>
                <FieldLabel attr:id="editable-focus-name">"Name"</FieldLabel>
                <Editable label_id="editable-focus-name" default_value="Vinicius Vicentini" />
            </Field>
            <Field>
                <FieldLabel attr:id="editable-focus-user">"Username"</FieldLabel>
                <Editable label_id="editable-focus-user" default_value="vinicius" />
            </Field>
        </FieldGroup>
    }
}
// </activation_focus>

// <activation_none>
fn activation_none() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-none-label">"Name"</FieldLabel>
            <Editable label_id="editable-none-label" activation=Activation::None default_value="Vinicius Vicentini" />
        </Field>
    }
}
// </activation_none>

// <dblclick>
fn dblclick() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-dbl-label">"File name"</FieldLabel>
            <Editable label_id="editable-dbl-label" activation=Activation::DblClick default_value="report-final.pdf" />
        </Field>
    }
}
// </dblclick>

// <controlled>
fn controlled() -> impl IntoView {
    let (editing, set_editing) = signal(false);
    view! {
        <div class="w-full max-w-sm rounded-xl border border-border bg-card p-5 shadow-xs">
            <div class="flex items-center justify-between">
                <h3 class="font-semibold">"Profile"</h3>
                <Button
                    variant=Variant::Outline
                    size=Size::Sm
                    on:click=move |_| set_editing.update(|on| *on = !*on)
                >
                    {move || if editing.get() { "Save" } else { "Edit" }}
                </Button>
            </div>
            <FieldGroup class="mt-4 gap-3">
                <Field>
                    <FieldLabel attr:id="editable-card-name">"Name"</FieldLabel>
                    <Editable
                        label_id="editable-card-name"
                        activation=Activation::None
                        controls=false
                        editing=editing
                        default_value="Vinicius Vicentini"
                    />
                </Field>
                <Field>
                    <FieldLabel attr:id="editable-card-user">"Username"</FieldLabel>
                    <Editable
                        label_id="editable-card-user"
                        activation=Activation::None
                        controls=false
                        editing=editing
                        default_value="vinicius"
                    />
                </Field>
            </FieldGroup>
        </div>
    }
}
// </controlled>

// <orientation_horizontal>
fn orientation_horizontal() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-h-label">"Slug"</FieldLabel>
            <Editable label_id="editable-h-label" activation=Activation::Click default_value="weekly-report" />
        </Field>
    }
}
// </orientation_horizontal>

// <orientation_vertical>
fn orientation_vertical() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-v-label">"Bio"</FieldLabel>
            <Editable
                label_id="editable-v-label"
                activation=Activation::Click
                multiline=true
                default_value="Designer and developer. Writes about type, color and the small details of interfaces."
            />
        </Field>
    }
}
// </orientation_vertical>

// <without_controls>
fn without_controls() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel attr:id="editable-bare-label">"Title"</FieldLabel>
            <Editable
                label_id="editable-bare-label"
                activation=Activation::Click
                controls=false
                default_value="Quarterly planning"
            />
        </Field>
    }
}
// </without_controls>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-3">
            <Editable size=EditableSize::Sm activation=Activation::Click default_value="Small" />
            <Editable activation=Activation::Click default_value="Medium" />
            <Editable size=EditableSize::Lg activation=Activation::Click default_value="Large" />
        </div>
    }
}
// </size>
