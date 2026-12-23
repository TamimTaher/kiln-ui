//! Examples of Input: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CALENDAR, CHECK, CLOCK, DOLLAR_SIGN, EYE, EYE_OFF, LINK, MAIL, MINUS, PHONE, PLUS, SEARCH, X};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::field::{Field, FieldDescription, FieldError, FieldLabel};
use crate::ui::input::Input;
use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput};
use crate::ui::slider::Slider;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "input",
    title: "Input",
    summary: "Text fields in use: with a label, a description, help or a count; for email, phone, a web address, a date, a time, a number and a password; and in error, warning, success and disabled states.",
    examples: &[
        ("currency-input", "Currency Input", "Special", "An amount with a dollar sign inside the field, to the cent, and a line saying which currency."),
        ("date-input", "Date Input", "Types", "A date of birth. The browser supplies its own date control."),
        ("disabled-input", "Disabled Input", "Special", "A field that shows a value but can't be changed, with a line saying so."),
        ("email-input", "Email Input", "Types", "An email address, with a mail icon inside the field."),
        ("input-error-state", "Error State", "Validation", "An invalid email: a red border, and the reason under the field, tied to it for screen readers."),
        ("input-file-upload-with-list", "File Upload with List", "Special", "A file field that takes several files and lists what you chose: each name, its size, and a button to take it off the list."),
        ("input-inline-label", "Inline Label", "Standard", "The label beside the field, in a fixed width, aligned to the end."),
        ("input-with-character-counter", "Input with Character Counter", "Standard", "A count beside the label that follows what you type, and a field that stops at 50 characters."),
        ("input-with-description", "Input with Description", "Standard", "A note between the label and the field about what the value is for."),
        ("input-with-helper-text", "Input with Helper Text", "Standard", "A line under the field with a reassurance."),
        ("input-with-label", "Input with Label", "Standard", "The plain arrangement: a label above a text field."),
        ("input-multiple-validation-messages", "Multiple Validation Messages", "Validation", "An invalid password with every reason listed under it."),
        ("number-input-with-controls", "Number Input with Controls", "Types", "A quantity between a minus and a plus button. You can still type a number, and it won't go below one."),
        ("input-optional-field", "Optional Field", "Standard", "A label that says the field can be left empty."),
        ("input-password-with-toggle", "Password with Toggle", "Types", "A password that starts hidden, with an eye button inside the field that shows it and hides it again."),
        ("phone-input", "Phone Input", "Types", "A phone number, with a phone icon inside the field and the expected format under it."),
        ("input-range-slider-with-value", "Range Slider with Value", "Special", "A volume control with its value beside the label and both ends of the range marked."),
        ("input-real-time-validation", "Real-time Validation", "Validation", "Four rules under a new password. Each turns from a cross to a green check as the password meets it."),
        ("input-required-field", "Required Field", "Standard", "A required field: an asterisk on the label, `required` on the input, and a line saying so."),
        ("search-input", "Search Input", "Types", "A search field with a magnifier inside it."),
        ("input-success-state", "Success State", "Validation", "A username that passed its check: a green border, and a line saying it is free."),
        ("time-input", "Time Input", "Special", "A meeting time. The browser supplies its own time control."),
        ("url-input", "URL Input", "Types", "A web address, with a link icon inside the field and a reminder to include the scheme."),
        ("input-warning-state", "Warning State", "Validation", "A password that is allowed but weak: an amber border and a word of advice. It is not marked invalid."),
    ],
    source: include_str!("input.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "currency-input" => currency_input().into_any(),
        "date-input" => date_input().into_any(),
        "disabled-input" => disabled_input().into_any(),
        "email-input" => email_input().into_any(),
        "input-error-state" => input_error_state().into_any(),
        "input-file-upload-with-list" => input_file_upload_with_list().into_any(),
        "input-inline-label" => input_inline_label().into_any(),
        "input-with-character-counter" => input_with_character_counter().into_any(),
        "input-with-description" => input_with_description().into_any(),
        "input-with-helper-text" => input_with_helper_text().into_any(),
        "input-with-label" => input_with_label().into_any(),
        "input-multiple-validation-messages" => input_multiple_validation_messages().into_any(),
        "number-input-with-controls" => number_input_with_controls().into_any(),
        "input-optional-field" => input_optional_field().into_any(),
        "input-password-with-toggle" => input_password_with_toggle().into_any(),
        "phone-input" => phone_input().into_any(),
        "input-range-slider-with-value" => input_range_slider_with_value().into_any(),
        "input-real-time-validation" => input_real_time_validation().into_any(),
        "input-required-field" => input_required_field().into_any(),
        "search-input" => search_input().into_any(),
        "input-success-state" => input_success_state().into_any(),
        "time-input" => time_input().into_any(),
        "url-input" => url_input().into_any(),
        "input-warning-state" => input_warning_state().into_any(),
        _ => ().into_any(),
    }
}

// <currency-input>
fn currency_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="amount">"Amount"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="amount" attr:r#type="number" attr:step="0.01" attr:min="0" attr:inputmode="decimal" attr:placeholder="0.00" />
                <InputGroupAddon><Icon d=DOLLAR_SIGN /></InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Amount in USD."</FieldDescription>
        </Field>
    }
}
// </currency-input>

// <date-input>
fn date_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="dob">"Date of Birth"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="dob" attr:r#type="date" attr:autocomplete="bday" />
                <InputGroupAddon><Icon d=CALENDAR /></InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
// </date-input>

// <disabled-input>
fn disabled_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs" disabled=true>
            <FieldLabel html_for="account-id">"Account ID"</FieldLabel>
            <Input attr:id="account-id" attr:disabled=true attr:value="ACC-12345" />
            <FieldDescription>"This field cannot be edited."</FieldDescription>
        </Field>
    }
}
// </disabled-input>

// <email-input>
fn email_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="email-address">"Email Address"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="email-address" attr:r#type="email" attr:autocomplete="email" attr:placeholder="you@example.com" />
                <InputGroupAddon><Icon d=MAIL /></InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
// </email-input>

// <input-error-state>
fn input_error_state() -> impl IntoView {
    view! {
        <Field class="max-w-xs" invalid=true>
            <FieldLabel html_for="error-email">"Email"</FieldLabel>
            <Input attr:id="error-email" attr:r#type="email" attr:value="invalid-email" attr:aria-invalid="true" attr:aria-describedby="error-email-message" />
            <FieldError id="error-email-message">"Please enter a valid email address."</FieldError>
        </Field>
    }
}
// </input-error-state>

// <input-file-upload-with-list>
fn input_file_upload_with_list() -> impl IntoView {
    let files = RwSignal::new(Vec::<(String, f64)>::new());
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="upload-files">"Upload Files"</FieldLabel>
            <Input
                attr:id="upload-files"
                attr:r#type="file"
                attr:multiple=true
                on:change=move |ev| {
                    let input = event_target::<web_sys::HtmlInputElement>(&ev);
                    let Some(list) = input.files() else { return };
                    files.set((0..list.length()).filter_map(|n| list.get(n)).map(|file| (file.name(), file.size() / 1024.0)).collect());
                }
            />
            <ul class="flex flex-col gap-1 text-sm" aria-live="polite">
                <For each=move || files.get() key=|file| file.0.clone() let:file>
                    <li class="flex items-center justify-between gap-2 rounded-md border border-border px-3 py-1.5">
                        <span class="truncate">{file.0.clone()}</span>
                        <span class="flex shrink-0 items-center gap-2 tabular-nums text-muted-foreground">
                            {format!("{:.1} KB", file.1)}
                            <Button
                                variant=Variant::Ghost
                                size=Size::IconXs
                                attr:aria-label=format!("Remove {}", file.0)
                                on:click={
                                    let name = file.0.clone();
                                    move |_| files.update(|files| files.retain(|file| file.0 != name))
                                }
                            >
                                <Icon d=X />
                            </Button>
                        </span>
                    </li>
                </For>
            </ul>
        </Field>
    }
}
// </input-file-upload-with-list>

// <input-inline-label>
fn input_inline_label() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-xs items-center gap-3">
            <FieldLabel html_for="inline-age" class="w-16 justify-end">"Age"</FieldLabel>
            <Input attr:id="inline-age" attr:r#type="number" attr:placeholder="25" />
        </div>
    }
}
// </input-inline-label>

// <input-with-character-counter>
fn input_with_character_counter() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="short-bio">"Bio"</FieldLabel>
                <span id="short-bio-count" class="text-xs tabular-nums text-muted-foreground">{move || format!("{}/50", length.get())}</span>
            </div>
            <Input attr:id="short-bio" attr:maxlength="50" attr:aria-describedby="short-bio-count" on:input=move |ev| length.set(event_target_value(&ev).chars().count()) />
        </Field>
    }
}
// </input-with-character-counter>

// <input-with-description>
fn input_with_description() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="described-username">"Username"</FieldLabel>
            <FieldDescription id="described-username-about">"This will be your unique identifier on the platform."</FieldDescription>
            <Input attr:id="described-username" attr:aria-describedby="described-username-about" attr:placeholder="johndoe" />
        </Field>
    }
}
// </input-with-description>

// <input-with-helper-text>
fn input_with_helper_text() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="helped-email">"Email"</FieldLabel>
            <Input attr:id="helped-email" attr:r#type="email" attr:aria-describedby="helped-email-help" attr:placeholder="you@example.com" />
            <FieldDescription id="helped-email-help">"We'll never share your email with anyone else."</FieldDescription>
        </Field>
    }
}
// </input-with-helper-text>

// <input-with-label>
fn input_with_label() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="labeled-name">"Name"</FieldLabel>
            <Input attr:id="labeled-name" attr:placeholder="Enter your name" />
        </Field>
    }
}
// </input-with-label>

// <input-multiple-validation-messages>
fn input_multiple_validation_messages() -> impl IntoView {
    view! {
        <Field class="max-w-xs" invalid=true>
            <FieldLabel html_for="weak-password">"Password"</FieldLabel>
            <Input attr:id="weak-password" attr:r#type="password" attr:value="pass" attr:aria-invalid="true" attr:aria-describedby="weak-password-errors" />
            <ul id="weak-password-errors" class="flex list-disc flex-col gap-0.5 ps-5 text-sm text-destructive">
                <li>"Must be at least 8 characters"</li>
                <li>"Must contain a number"</li>
                <li>"Must contain a special character"</li>
            </ul>
        </Field>
    }
}
// </input-multiple-validation-messages>

// <number-input-with-controls>
fn number_input_with_controls() -> impl IntoView {
    let count = RwSignal::new(1);
    view! {
        <Field class="w-fit">
            <FieldLabel html_for="quantity">"Quantity"</FieldLabel>
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Decrease" disabled=Signal::derive(move || count.get() <= 1) on:click=move |_| count.update(|n| *n -= 1)>
                    <Icon d=MINUS />
                </Button>
                <Input
                    class="w-16 text-center tabular-nums"
                    attr:id="quantity"
                    attr:r#type="number"
                    attr:min="1"
                    prop:value=move || count.get().to_string()
                    on:change=move |ev| count.set(event_target_value(&ev).parse::<i32>().unwrap_or(1).max(1))
                />
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Increase" on:click=move |_| count.update(|n| *n += 1)>
                    <Icon d=PLUS />
                </Button>
            </div>
        </Field>
    }
}
// </number-input-with-controls>

// <input-optional-field>
fn input_optional_field() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="middle-name">"Middle Name "<span class="font-normal text-muted-foreground">"(optional)"</span></FieldLabel>
            <Input attr:id="middle-name" attr:placeholder="Enter your middle name" />
        </Field>
    }
}
// </input-optional-field>

// <input-password-with-toggle>
fn input_password_with_toggle() -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="toggle-password">"Password"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="toggle-password" attr:r#type=move || if shown.get() { "text" } else { "password" } attr:autocomplete="current-password" />
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <InputGroupButton
                        size=Size::IconXs
                        attr:aria-label=move || if shown.get() { "Hide password" } else { "Show password" }
                        on:click=move |_| shown.update(|shown| *shown = !*shown)
                    >
                        {move || if shown.get() { view! { <Icon d=EYE_OFF /> } } else { view! { <Icon d=EYE /> } }}
                    </InputGroupButton>
                </InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
// </input-password-with-toggle>

// <phone-input>
fn phone_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="phone-number">"Phone Number"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="phone-number" attr:r#type="tel" attr:autocomplete="tel" attr:placeholder="+1 (555) 000-0000" />
                <InputGroupAddon><Icon d=PHONE /></InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Format: +1 (555) 000-0000"</FieldDescription>
        </Field>
    }
}
// </phone-input>

// <input-range-slider-with-value>
fn input_range_slider_with_value() -> impl IntoView {
    let volume = RwSignal::new(vec![50.0]);
    view! {
        <div class="flex w-full max-w-xs flex-col gap-2">
            <p class="flex justify-between text-sm font-medium">
                <span id="volume-label">"Volume"</span>
                <span class="tabular-nums text-muted-foreground">{move || format!("{}%", volume.get()[0])}</span>
            </p>
            <Slider label="Volume" value=volume />
            <p class="flex justify-between text-xs text-muted-foreground"><span>"0%"</span><span>"100%"</span></p>
        </div>
    }
}
// </input-range-slider-with-value>

// <input-real-time-validation>
fn input_real_time_validation() -> impl IntoView {
    let password = RwSignal::new(String::new());
    let rules: [(&str, fn(&String) -> bool); 4] = [
        ("At least 8 characters", |p| p.chars().count() >= 8),
        ("An uppercase letter", |p| p.chars().any(char::is_uppercase)),
        ("A number", |p| p.chars().any(|c| c.is_ascii_digit())),
        ("A special character", |p| p.chars().any(|c| !c.is_alphanumeric())),
    ];
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="new-password">"Create Password"</FieldLabel>
            <Input attr:id="new-password" attr:r#type="password" attr:autocomplete="new-password" attr:aria-describedby="new-password-rules" on:input=move |ev| password.set(event_target_value(&ev)) />
            <ul id="new-password-rules" class="flex flex-col gap-1 text-sm">
                {rules
                    .map(|(rule, met)| view! {
                        <li class="flex items-center gap-2 [&_svg]:size-3.5" class:text-emerald-600=move || password.with(|p| met(p)) class:text-muted-foreground=move || !password.with(|p| met(p))>
                            {move || if password.with(|p| met(p)) { view! { <Icon d=CHECK /> } } else { view! { <Icon d=X /> } }}
                            {rule}
                            <span class="sr-only">{move || if password.with(|p| met(p)) { ", met" } else { ", not met" }}</span>
                        </li>
                    })
                    .collect_view()}
            </ul>
        </Field>
    }
}
// </input-real-time-validation>

// <input-required-field>
fn input_required_field() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="full-name">"Full Name"<span class="text-destructive" aria-hidden="true">"*"</span></FieldLabel>
            <Input attr:id="full-name" attr:required=true attr:autocomplete="name" attr:placeholder="Enter your full name" />
            <FieldDescription>"This field is required."</FieldDescription>
        </Field>
    }
}
// </input-required-field>

// <search-input>
fn search_input() -> impl IntoView {
    view! {
        <InputGroup class="max-w-xs">
            <InputGroupInput attr:r#type="search" attr:aria-label="Search" attr:placeholder="Search..." />
            <InputGroupAddon><Icon d=SEARCH /></InputGroupAddon>
        </InputGroup>
    }
}
// </search-input>

// <input-success-state>
fn input_success_state() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="free-username">"Username"</FieldLabel>
            <Input attr:id="free-username" attr:value="haydenbleasel" attr:aria-describedby="free-username-message" class="border-success focus-visible:border-success focus-visible:ring-success/30" />
            <p id="free-username-message" class="text-sm text-success-foreground">"Username is available."</p>
        </Field>
    }
}
// </input-success-state>

// <time-input>
fn time_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="meeting-time">"Meeting Time"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="meeting-time" attr:r#type="time" />
                <InputGroupAddon><Icon d=CLOCK /></InputGroupAddon>
            </InputGroup>
        </Field>
    }
}
// </time-input>

// <url-input>
fn url_input() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="website">"Website"</FieldLabel>
            <InputGroup>
                <InputGroupInput attr:id="website" attr:r#type="url" attr:autocomplete="url" attr:placeholder="https://example.com" />
                <InputGroupAddon><Icon d=LINK /></InputGroupAddon>
            </InputGroup>
            <FieldDescription>"Include https:// or http://"</FieldDescription>
        </Field>
    }
}
// </url-input>

// <input-warning-state>
fn input_warning_state() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="weak-but-valid">"Password"</FieldLabel>
            <Input attr:id="weak-but-valid" attr:r#type="password" attr:value="weak123" attr:aria-describedby="weak-but-valid-message" class="border-warning focus-visible:border-warning focus-visible:ring-warning/30" />
            <p id="weak-but-valid-message" class="text-sm text-warning-foreground">"Consider using a stronger password."</p>
        </Field>
    }
}
// </input-warning-state>
