use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::label::*;
use crate::ui::number_input::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "number-input",
    group: "Inputs",
    title: "Number Input",
    icon: crate::icons::NAV_HASH,
    summary: "A field for one number, with step buttons, limits it stays inside, and a display format such as currency.",
    intro: "A number input is a text field for one number, with buttons that step it up and down and limits it won't leave. Reach for it when the number has a minimum, a maximum or a natural step: a cart quantity, a price, a percentage. A postal code or a card number is a string of digits, not a quantity, so it belongs in an Input.",
    file: "src/ui/number_input.rs",
    source: include_str!("../ui/number_input.rs"),
    depends: &[],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::number_input::NumberInput;

view! {
    <NumberInput
        label="Quantity"
        default_value=1.0
        min=0.0
        max=10.0
        on_change=move |n: f64| set_quantity.set(n)
    />
}"#,
    a11y: "The input is a text field with the `spinbutton` role, so a screen reader announces the number with its minimum and maximum, and the keys below step it. Letters can't get in. `invalid` sets `aria-invalid`. The step buttons are named Decrement and Increment, left out of the tab order, and disabled at the limits. Name the field with a `<label>` pointing at `id`, or with `label`. With `format`, the formatted text is read too.",
    keys: &[
        ("Up / Down", "Steps the value up or down by `step`."),
        ("Page Up / Page Down", "Steps by ten steps."),
        ("Home / End", "Jumps to `min` or `max`, when set."),
    ],
    demos: &[
        ("controlled", "Controlled", "The number lives in your own signal, starting at 1, and the line under the field changes from \"Not 3 yet.\" to \"That's 3.\" once the value is 3. Control it when another part of the screen reads the number, such as a cart total."),
        ("range", "Range", "`min` is 0, `max` is 10 and the field starts at 5. The buttons stop at either end, and a typed number past them is pulled back into range when focus leaves. Set both for a rating or a small count with a fixed band."),
        ("step", "Step", "Two fields: one moves by 5 from 0, the other by 0.1 from 0.1. Results are rounded to the step's decimal places, so 0.1 + 0.2 shows as 0.3, not 0.30000000000000004."),
        ("formatted", "Formatted", "`format` shows 19 as $19.00 whenever the field isn't focused, and every step keeps the currency format. Focus the field and it shows the plain number to edit."),
        ("with_field", "With field", "The input under the label Quantity, with the hint \"0 - 100 only\" below it and `min` and `max` set to match."),
        ("field_only", "Field only", "`buttons=false` leaves only the field. People type the number or step it with the arrow keys. Use it in a table cell or a dense toolbar, where two buttons per field would crowd the row."),
        ("scrub", "Scrub", "`scrub_label` puts a Quantity label above the field: press on it and drag sideways, and the value follows, one step per four pixels, the way design tools let you nudge a size. The buttons and typing still work."),
        ("mouse_wheel", "Mouse wheel", "With `allow_mouse_wheel`, turning the wheel over the field steps the value, but only while the field has focus, so scrolling the page past it leaves it alone."),
        ("form", "Form", "A Quantity field from 1 to 10 in a form under the name `quantity`. Add to cart reads the form data the way a server would. A hidden input posts the plain number, so a formatted value never reaches the server."),
        ("invalid", "Invalid", "`invalid` turns the border red around a value of 32 and tells screen readers the input is invalid. It doesn't stop typing or stepping, so pair it with a message such as \"Only 20 left in stock\"."),
        ("disabled", "Disabled", "With `disabled`, the field and both buttons fade and stop responding, and the value is left out when the form submits. Say nearby why it can't change."),
        ("size", "Size", "`size` takes `Sm` (28 pixels), `Md` (32, the default) or `Lg` (36), buttons included."),
    ],
    demo_source: include_str!("number_input.rs"),
    render,
    api: &[(
        "NumberInput",
        &[
            ("value", "Option<Signal<f64>>", "None", "The number, when you hold it. Pair it with `on_change`."),
            ("default_value", "f64", "0.0", "The starting number."),
            ("on_change", "Option<Callback<f64>>", "None", "Runs with the new number."),
            ("min", "Option<f64>", "None", "The lowest number allowed."),
            ("max", "Option<f64>", "None", "The highest number allowed."),
            ("step", "f64", "1.0", "How far one step moves."),
            ("format", "Option<Callback<f64, String>>", "None", "How the number shows when not focused."),
            ("buttons", "bool", "true", "Show the − and + buttons."),
            ("allow_mouse_wheel", "bool", "false", "The wheel steps the focused field."),
            ("scrub_label", "Option<String>", "None", "A label above the field that scrubs the value when dragged."),
            ("id", "Option<String>", "None", "The input's id, for a label."),
            ("label", "Option<String>", "None", "Names the field when no label points at `id`."),
            ("name", "Option<String>", "None", "Posts the plain number with a form."),
            ("disabled", "MaybeProp<bool>", "false", "No typing, no stepping, not submitted."),
            ("invalid", "MaybeProp<bool>", "false", "Red border and `aria-invalid`."),
            ("size", "NumberInputSize", "NumberInputSize::Md", "`Sm`, `Md` or `Lg`."),
            ("class", "String", "\"\"", "Extra classes, such as a width."),
        ],
    )],
};

demos!(
    hero, controlled, range, step, formatted, with_field, field_only, scrub, mouse_wheel, form,
    invalid, disabled, size,
);

// <hero>
fn hero() -> impl IntoView {
    view! { <NumberInput class="max-w-48" label="Quantity" default_value=1.0 /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let (value, set_value) = signal(1.0);
    view! {
        <div class="flex w-full max-w-48 flex-col gap-4 text-center text-sm">
            <p>"Select the number 3"</p>
            <NumberInput label="Number" value=value on_change=move |n| set_value.set(n) />
            <p aria-live="polite">{move || if value.get() == 3.0 { "That's 3." } else { "Not 3 yet." }}</p>
        </div>
    }
}
// </controlled>

// <range>
fn range() -> impl IntoView {
    view! {
        <NumberInput class="max-w-48" label="Rating" default_value=5.0 min=0.0 max=10.0 />
    }
}
// </range>

// <step>
fn step() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-48 flex-col gap-6">
            <div class="grid gap-2">
                <Label html_for="number-step-5">"Step 5"</Label>
                <NumberInput id="number-step-5" step=5.0 />
            </div>
            <div class="grid gap-2">
                <Label html_for="number-step-tenth">"Step 0.1"</Label>
                <NumberInput id="number-step-tenth" default_value=0.1 step=0.1 />
            </div>
        </div>
    }
}
// </step>

// <formatted>
fn formatted() -> impl IntoView {
    view! {
        <NumberInput
            class="max-w-48"
            label="Price"
            default_value=19.0
            min=0.0
            format=|n: f64| format!("${n:.2}")
        />
    }
}
// </formatted>

// <with_field>
fn with_field() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-52 gap-2">
            <Label html_for="number-quantity">"Quantity"</Label>
            <NumberInput id="number-quantity" default_value=1.0 min=0.0 max=100.0 />
            <p class="text-sm text-muted-foreground">"0 - 100 only"</p>
        </div>
    }
}
// </with_field>

// <field_only>
fn field_only() -> impl IntoView {
    view! { <NumberInput class="max-w-48" label="Amount" buttons=false /> }
}
// </field_only>

// <scrub>
fn scrub() -> impl IntoView {
    view! {
        <NumberInput
            class="max-w-48"
            id="number-scrub"
            scrub_label="Quantity"
            default_value=10.0
        />
    }
}
// </scrub>

// <mouse_wheel>
fn mouse_wheel() -> impl IntoView {
    view! {
        <NumberInput class="max-w-48" label="Zoom" default_value=10.0 allow_mouse_wheel=true />
    }
}
// </mouse_wheel>

// <form>
fn form() -> impl IntoView {
    let (received, set_received) = signal(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        // What a server would get under the field's name.
        let quantity = ev
            .target()
            .and_then(|form| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlFormElement>(form).ok())
            .and_then(|form| web_sys::FormData::new_with_form(&form).ok())
            .and_then(|data| data.get("quantity").as_string())
            .unwrap_or_default();
        set_received.set(format!("Sent quantity={quantity}"));
    };
    view! {
        <form class="flex w-full max-w-52 flex-col gap-4" on:submit=submit>
            <div class="grid gap-2">
                <Label html_for="number-form-quantity">"Quantity"</Label>
                <NumberInput
                    id="number-form-quantity"
                    name="quantity"
                    default_value=1.0
                    min=1.0
                    max=10.0
                />
            </div>
            <Button attr:r#type="submit">"Add to cart"</Button>
            <p class="text-sm text-muted-foreground" role="status">
                {received}
            </p>
        </form>
    }
}
// </form>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-48 gap-2">
            <NumberInput label="Quantity" default_value=32.0 invalid=true />
            <p class="text-sm text-destructive">"Only 20 left in stock."</p>
        </div>
    }
}
// </invalid>

// <disabled>
fn disabled() -> impl IntoView {
    view! { <NumberInput class="max-w-48" label="Seats" default_value=1.0 disabled=true /> }
}
// </disabled>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-48 flex-col gap-4">
            <NumberInput label="Small" default_value=10.0 size=NumberInputSize::Sm />
            <NumberInput label="Medium" default_value=10.0 />
            <NumberInput label="Large" default_value=10.0 size=NumberInputSize::Lg />
        </div>
    }
}
// </size>
