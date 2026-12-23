use crate::site::Doc;
use crate::ui::label::*;
use crate::ui::password_input::*;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "password-input",
    group: "Inputs",
    title: "Password Input",
    icon: crate::icons::NAV_KEY,
    summary: "A password field with an eye button to show and hide what was typed, and hints for password managers.",
    intro: "A password input is a text field that hides what's typed behind dots, with an eye button at the end that shows the characters and hides them again. Use it wherever someone types a secret: a sign-in form, a sign-up form, a password reset, a field for an API key. For text that isn't secret, a plain Input is enough. A one-time code sent by text message reads better in an Input OTP, with one box per digit.",
    file: "src/ui/password_input.rs",
    source: include_str!("../ui/password_input.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::password_input::PasswordInput;

view! {
    <PasswordInput
        id="password"
        placeholder="Enter password"
        on:input=move |ev| set_password.set(event_target_value(&ev))
    />
}"#,
    a11y: "The field is a real input of type `password` while the characters are hidden and `text` while they show, so screen readers and password managers treat it as a password field. The eye button is a Tab stop that keeps the name Show password and says whether the password shows through `aria-pressed`. It toggles on Enter and Space. Clicking the eye leaves focus in the input, and the input turns off spell check and auto-capitalization, so a shown password isn't spell-checked or changed by a phone keyboard. Give the field a visible label tied to its `id`.",
    keys: &[
        ("Tab", "Moves from the input to the eye button."),
        ("Enter / Space", "On the eye button, shows or hides the password."),
    ],
    demos: &[
        ("field", "Field", "The input under a label, with the rule, at least 8 characters, written underneath where people read it before they submit. The label's `html_for` matches the field's `id`."),
        ("autocomplete", "Autocomplete", "Two fields: Current password, with `autocomplete` left at `current-password`, and New password, set to `new-password`. The first lets a password manager fill a saved password at sign-in. The second tells the browser to offer a generated one on sign-up or a reset, and a change-password form needs both."),
        ("controlled", "Controlled", "`on:input` on the component reads each keystroke into a signal, and the line under the field counts the characters. Hold the value when something reacts while typing, such as a strength meter or a confirm field that has to match."),
        ("controlled_visibility", "Controlled visibility", "The page keeps `visible` in its own signal and updates it from `on_visibility_change`, so the eye is no longer the only thing that can mask or reveal the password. Here a switch below does it too."),
        ("auto_hide", "Auto hide", "Pressing the eye shows the password and starts a three-second timer, after which it's masked again. A new reveal cancels the old timer, so each one gets its full three seconds. Use it where a revealed password shouldn't linger, such as a shared screen."),
        ("custom_indicator", "Custom indicator", "`hidden_icon` and `shown_icon` swap the eye for a lock while the password is hidden and an open lock while it shows. The icons are decoration: the button's name already says what it does."),
        ("disabled", "Disabled", "`disabled` keeps the saved password in the field but stops both typing and the eye button, and the line underneath says why. Use it when the password can't be changed from this screen, such as an account that signs in through single sign-on."),
        ("invalid", "Invalid", "`invalid` turns the border red and sets `aria-invalid` on the input, and the line underneath asks for a valid password. Show it after a failed sign-in, and put the rule that failed in that line."),
        ("size", "Size", "`size` takes `Sm` (28 pixels), `Md` (32, the default) or `Lg` (36), with the eye button inside at every size. Match it to the fields around it."),
    ],
    demo_source: include_str!("password_input.rs"),
    render,
    api: &[(
        "PasswordInput",
        &[
            ("visible", "Option<Signal<bool>>", "None", "Whether the password shows, when you hold it."),
            ("on_visibility_change", "Option<Callback<bool>>", "None", "Runs with the new state when the eye is pressed."),
            ("default_value", "String", "\"\"", "The starting text."),
            ("placeholder", "Option<String>", "None", "Shown in the empty field."),
            ("id", "Option<String>", "None", "The input's id, for a label."),
            ("name", "Option<String>", "None", "Submitted with a form under this name."),
            ("autocomplete", "String", "\"current-password\"", "`current-password` to sign in, `new-password` to sign up or reset."),
            ("disabled", "MaybeProp<bool>", "false", "No typing and no eye button."),
            ("invalid", "MaybeProp<bool>", "false", "Red border and `aria-invalid`."),
            ("size", "PasswordInputSize", "PasswordInputSize::Md", "`Sm`, `Md` or `Lg`."),
            ("hidden_icon", "&'static str", "crossed-out eye", "Icon while hidden, as an SVG path."),
            ("shown_icon", "&'static str", "eye", "Icon while shown, as an SVG path."),
            ("class", "String", "\"\"", "Extra classes for the box, such as a width."),
        ],
    )],
};

demos!(
    hero, field, autocomplete, controlled, controlled_visibility, auto_hide, custom_indicator,
    disabled, invalid, size,
);

// <hero>
fn hero() -> impl IntoView {
    view! { <PasswordInput class="max-w-64" placeholder="Enter password" /> }
}
// </hero>

// <field>
fn field() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-64 gap-2">
            <Label html_for="password-field">"Password"</Label>
            <PasswordInput id="password-field" placeholder="••••••••" />
            <p class="text-sm text-muted-foreground">"Must be at least 8 characters."</p>
        </div>
    }
}
// </field>

// <autocomplete>
fn autocomplete() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-64 flex-col gap-6">
            <div class="grid gap-2">
                <Label html_for="password-current">"Current password"</Label>
                <PasswordInput id="password-current" placeholder="••••••••" />
                <p class="text-sm text-muted-foreground">"For signing in to an existing account."</p>
            </div>
            <div class="grid gap-2">
                <Label html_for="password-new">"New password"</Label>
                <PasswordInput id="password-new" autocomplete="new-password" placeholder="••••••••" />
                <p class="text-sm text-muted-foreground">"For creating or resetting a password."</p>
            </div>
        </div>
    }
}
// </autocomplete>

// <controlled>
fn controlled() -> impl IntoView {
    let (password, set_password) = signal(String::new());
    view! {
        <div class="grid w-full max-w-64 gap-2">
            <PasswordInput
                placeholder="Enter password"
                on:input=move |ev| set_password.set(event_target_value(&ev))
            />
            <p class="text-end text-sm text-muted-foreground">
                "Character count: " {move || password.get().chars().count()}
            </p>
        </div>
    }
}
// </controlled>

// <controlled_visibility>
fn controlled_visibility() -> impl IntoView {
    let (visible, set_visible) = signal(false);
    view! {
        <div class="grid w-full max-w-64 gap-3">
            <PasswordInput
                placeholder="Enter password"
                visible=visible
                on_visibility_change=move |next| set_visible.set(next)
            />
            <Label>
                <input
                    type="checkbox"
                    class="size-4 accent-primary"
                    prop:checked=visible
                    on:change=move |ev| set_visible.set(event_target_checked(&ev))
                />
                "Show password"
            </Label>
        </div>
    }
}
// </controlled_visibility>

// <auto_hide>
fn auto_hide() -> impl IntoView {
    const HIDE_AFTER: Duration = Duration::from_secs(3);
    let (visible, set_visible) = signal(false);
    // One timer per reveal: a new reveal, or the demo going away, cancels it.
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let cancel = move || {
        if let Some(handle) = timer.try_update_value(Option::take).flatten() {
            handle.clear();
        }
    };
    let change = move |next: bool| {
        cancel();
        set_visible.set(next);
        if next {
            let handle = set_timeout_with_handle(move || set_visible.set(false), HIDE_AFTER);
            timer.set_value(handle.ok());
        }
    };
    on_cleanup(cancel);
    view! {
        <PasswordInput
            class="max-w-64"
            placeholder="Enter password"
            visible=visible
            on_visibility_change=change
        />
    }
}
// </auto_hide>

// <custom_indicator>
const LOCK: &str = "M6 10.5h12a1 1 0 0 1 1 1V20a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-8.5a1 1 0 0 1 1-1zM8 10.5V7a4 4 0 0 1 8 0v3.5";
const UNLOCK: &str = "M6 10.5h12a1 1 0 0 1 1 1V20a1 1 0 0 1-1 1H6a1 1 0 0 1-1-1v-8.5a1 1 0 0 1 1-1zM8 10.5V7a4 4 0 0 1 7.7-1.5";

fn custom_indicator() -> impl IntoView {
    view! {
        <PasswordInput
            class="max-w-64"
            placeholder="Enter password"
            hidden_icon=LOCK
            shown_icon=UNLOCK
        />
    }
}
// </custom_indicator>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-64 gap-2">
            <Label html_for="password-disabled" class="opacity-50">
                "Password"
            </Label>
            <PasswordInput id="password-disabled" default_value="correct-horse" disabled=true />
            <p class="text-sm text-muted-foreground">"Your organization signs you in, so the password can't be changed here."</p>
        </div>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-64 gap-2">
            <Label html_for="password-invalid" class="text-destructive">
                "Password"
            </Label>
            <PasswordInput id="password-invalid" placeholder="••••••••" invalid=true />
            <p class="text-sm text-destructive">"Please enter a valid password."</p>
        </div>
    }
}
// </invalid>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-64 gap-4">
            <PasswordInput size=PasswordInputSize::Sm placeholder="Small" />
            <PasswordInput placeholder="Medium" />
            <PasswordInput size=PasswordInputSize::Lg placeholder="Large" />
        </div>
    }
}
// </size>
