use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, REFRESH};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::input_otp::*;
use crate::ui::label::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "input-otp",
    group: "Inputs",
    title: "Input OTP",
    icon: crate::icons::NAV_OTP,
    summary: "A one-time code field with one box per character, paste that fills every box, and digits-only or alphanumeric rules.",
    intro: "An input OTP collects a short code, such as the six digits of a sign-in code sent by text message, with one box per character. Typing moves on to the next box, and pasting the whole code fills them in one go. Use it when the code has a fixed length. A secret of any length, such as a password, belongs in a Password Input.",
    file: "src/ui/input_otp.rs",
    source: include_str!("../ui/input_otp.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/motion_highlight.rs", include_str!("../ui/motion_highlight.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::input_otp::{InputOtp, OtpPattern};

view! {
    <InputOtp
        label="Verification code"
        length=6
        groups=&[3, 3]
        pattern=OtpPattern::Digits
        on_complete=move |code: String| verify(code)
    />
}"#,
    a11y: "The boxes are drawn over one real input that holds the whole code, so a screen reader hears a single text field, with `autocomplete` set to `one-time-code` so a phone can offer the code from a text message, and a number pad when the pattern is digits only. Name it with a `<label>` pointing at `id`, or with `label`. The drawn boxes are hidden from screen readers. The boxes always run left to right, even in right-to-left text, because a code is read and pasted from its first character.",
    keys: &[
        ("A character", "Fills the next box, if the pattern allows it."),
        ("Backspace", "Clears the last filled box."),
        ("Ctrl + V", "Pastes a whole code, dropping characters the pattern refuses."),
        ("Tab", "Moves focus on. The field is one Tab stop, not one per box."),
    ],
    demos: &[
        ("animated", "Animated", "Characters scale into their boxes and fade when removed. The focus ring follows the active slot, and filling the code runs a short wave."),
        ("pattern", "Pattern", "Six boxes under the label Digits only refuse letters, the right rule for a code sent by text message. `pattern` is `OtpPattern::Digits`, and without it any character goes in."),
        ("separator", "Separator", "Six boxes in three pairs, with a dash between the pairs: `groups` is `&[2, 2, 2]`. The dash isn't a character of the code. Group the boxes the way the code is printed in the message, so people can check one against the other."),
        ("disabled", "Disabled", "The code 123456 is filled in and `disabled` is set, so the boxes fade and can't be focused or changed. Use it to show a code that has already been used. Don't disable the field to show an error, since people need to fix a wrong code."),
        ("controlled", "Controlled", "The code lives in your own signal, and the line under the boxes repeats it, or asks for the code while it's empty. Control it when you check the code as it's typed, or clear it after a failed attempt."),
        ("invalid", "Invalid", "`invalid` turns every box red and sets `aria-invalid` on the real input. The code starts as six zeros, so the red borders show before anyone types. Use it after the server rejects a code, next to a message that says so."),
        ("four_digits", "Four digits", "Four boxes that take digits only, for a PIN or a short code. Match the box count to what the issuer sends: two empty boxes at the end make people think their code was cut short."),
        ("alphanumeric", "Alphanumeric", "Letters and digits both go in, split into two groups of three, for a code that mixes them, such as a backup code from an email. A digits-only field would refuse the first letter, which looks broken."),
        ("form", "Form", "The verification boxes share a required form field. Verify submits the code, and Resend code requests a fresh one. The example reports both actions locally."),
        ("auto_submit", "Auto submit", "The code is checked as soon as the last character goes in, with no button to press, through `on_complete`, and a line under the field shows the code it took. Pick it for a sign-in code, where waiting for a click only slows people down."),
        ("rtl", "RTL", "A verification code field labeled in Arabic or Hebrew. The boxes stay left to right so the code reads in the order it was entered."),
    ],
    demo_source: include_str!("input_otp.rs"),
    render,
    api: &[
        (
            "InputOtp",
            &[
                ("length", "usize", "6", "How many characters the code has."),
                ("groups", "Option<&'static [usize]>", "one group", "How the boxes are grouped, such as `&[3, 3]`."),
                ("value", "Option<Signal<String>>", "None", "The code, when you hold it. Pair it with `on_change`."),
                ("default_value", "String", "\"\"", "The starting code."),
                ("on_change", "Option<Callback<String>>", "None", "Runs with the code after every change."),
                ("on_complete", "Option<Callback<String>>", "None", "Runs once each time the last box is filled."),
                ("animated", "bool", "false", "Adds character entry and exit motion, a moving focus ring, and a completion wave."),
                ("pattern", "OtpPattern", "OtpPattern::Any", "`Any`, `Digits` or `DigitsAndChars`."),
                ("label", "Option<String>", "None", "Names the field when no label points at `id`."),
                ("id", "Option<String>", "None", "The input's id, for a label."),
                ("name", "Option<String>", "None", "Submitted with a form under this name."),
                ("required", "bool", "false", "The form won't submit while the field is empty."),
                ("disabled", "MaybeProp<bool>", "false", "No focus and no typing."),
                ("invalid", "MaybeProp<bool>", "false", "Red boxes and `aria-invalid`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("OtpPattern", &[("Any | Digits | DigitsAndChars", "enum", "Any", "Which characters a code may hold.")]),
    ],
};

demos!(
    hero, animated, pattern, separator, disabled, controlled, invalid, four_digits, alphanumeric, form,
    auto_submit, rtl,
);

// <hero>
fn hero() -> impl IntoView {
    view! { <InputOtp label="Verification code" default_value="123456" /> }
}
// </hero>

// <pattern>
fn pattern() -> impl IntoView {
    view! {
        <div class="grid gap-2">
            <Label html_for="otp-digits">"Digits only"</Label>
            <InputOtp id="otp-digits" pattern=OtpPattern::Digits />
        </div>
    }
}
// </pattern>

// <separator>
fn separator() -> impl IntoView {
    view! { <InputOtp label="Verification code" groups=&[2, 2, 2] /> }
}
// </separator>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <InputOtp label="Verification code" groups=&[3, 3] default_value="123456" disabled=true />
    }
}
// </disabled>

// <controlled>
fn controlled() -> impl IntoView {
    let (code, set_code) = signal(String::new());
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" value=code on_change=move |next| set_code.set(next) />
            <p class="text-center text-sm">
                {move || {
                    if code.get().is_empty() {
                        "Enter your one-time password.".to_string()
                    } else {
                        format!("You entered: {}", code.get())
                    }
                }}
            </p>
        </div>
    }
}
// </controlled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <InputOtp label="Verification code" groups=&[2, 2, 2] default_value="000000" invalid=true />
    }
}
// </invalid>

// <four_digits>
fn four_digits() -> impl IntoView {
    view! { <InputOtp label="PIN" length=4 pattern=OtpPattern::Digits /> }
}
// </four_digits>

// <alphanumeric>
fn alphanumeric() -> impl IntoView {
    view! { <InputOtp label="Backup code" groups=&[3, 3] pattern=OtpPattern::DigitsAndChars /> }
}
// </alphanumeric>

// <form>
fn form() -> impl IntoView {
    let status = RwSignal::new(String::new());
    let submit = move |ev: leptos::ev::SubmitEvent| {
        // No server to check the code with, so the demo shows what it would send.
        ev.prevent_default();
        let code = ev
            .target()
            .and_then(|form| leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlFormElement>(form).ok())
            .and_then(|form| web_sys::FormData::new_with_form(&form).ok())
            .and_then(|data| data.get("code").as_string())
            .unwrap_or_default();
        status.set(format!("Sent code={code}"));
    };
    view! {
        <form
            class="w-full min-w-0 max-w-sm rounded-xl border border-border bg-card p-4 shadow-xs @sm:p-6"
            on:submit=submit
        >
            <h3 class="font-semibold">"Verify your login"</h3>
            <p class="mt-1 text-sm text-muted-foreground">
                "Enter the verification code we sent to your email address: "
                <span class="font-medium text-foreground">"m@example.com"</span> "."
            </p>
            <div class="mt-6 grid gap-2">
                <div class="flex flex-wrap items-center justify-between gap-2">
                    <Label html_for="otp-verification" class="leading-snug">"Verification code"</Label>
                    <Button variant=Variant::Outline size=Size::Xs class="ms-auto" on:click=move |_| status.set("Requested a new code.".to_string())>
                        <Icon d=REFRESH />
                        "Resend code"
                    </Button>
                </div>
                <InputOtp
                    id="otp-verification"
                    name="code"
                    required=true
                    groups=&[3, 3]
                    class="w-full [&_[data-slot=input-otp-group]]:grid [&_[data-slot=input-otp-group]]:flex-1 \
                        [&_[data-slot=input-otp-group]]:grid-cols-3 [&_[data-slot=input-otp-slot]]:h-12 \
                        [&_[data-slot=input-otp-slot]]:w-full [&_[data-slot=input-otp-slot]]:text-xl"
                />
            </div>
            <Button class="mt-6 w-full" attr:r#type="submit">
                "Verify"
            </Button>
            <p class="mt-3 text-sm text-muted-foreground" role="status">
                {status}
            </p>
        </form>
    }
}
// </form>

// <auto_submit>
fn auto_submit() -> impl IntoView {
    let (checked, set_checked) = signal(None::<String>);
    view! {
        <div class="grid gap-2">
            <Label html_for="otp-auto">"One-time password"</Label>
            <InputOtp
                id="otp-auto"
                pattern=OtpPattern::Digits
                on_change=move |_| set_checked.set(None)
                on_complete=move |code| set_checked.set(Some(code))
            />
            <p class="text-sm text-muted-foreground" role="status">
                {move || match checked.get() {
                    Some(code) => format!("Checked {code}."),
                    None => "Type all six digits.".to_string(),
                }}
            </p>
        </div>
    }
}
// </auto_submit>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="grid gap-2">
            <Label html_for="otp-rtl">{lang.text("رمز التحقق", "קוד אימות")}</Label>
            <InputOtp id="otp-rtl" default_value="123456" />
        </div>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    let code = RwSignal::new(String::new());
    view! {
        <div class="grid justify-items-start gap-3">
            <Label html_for="animated-code">"Verification code"</Label>
            <InputOtp animated=true id="animated-code" groups=&[3, 3] pattern=OtpPattern::Digits value=code on_change=move |next| code.set(next) />
            <Button size=Size::Sm variant=Variant::Outline on:click=move |_| code.set(String::new())>"Clear code"</Button>
        </div>
    }
}
// </animated>
