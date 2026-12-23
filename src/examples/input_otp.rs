//! Examples of Input OTP: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CIRCLE_CHECK, EYE, EYE_OFF, MAIL, PHONE, SHIELD_ALERT};
use crate::ui::alert::{Alert, AlertDescription, AlertTitle};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::field::{Field, FieldDescription, FieldError, FieldLabel};
use crate::ui::input_otp::{InputOtp, OtpPattern};
use crate::ui::spinner::Spinner;
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "input-otp",
    title: "Input OTP",
    summary: "Boxes for a one-time code: in groups, of other lengths, digits only or letters too, masked, with error, loading and success states, and inside real verification screens.",
    examples: &[
        ("input-otp-auto-submit-otp", "Auto-submit OTP", "Behavior", "A code field that sends itself: when the sixth digit goes in, `on_complete` runs, with no button to press."),
        ("input-otp-controlled-otp-input", "Controlled OTP Input", "Standard", "The code is kept in a signal and printed under the boxes as it is typed."),
        ("input-otp-different-length-otp-variants", "Different Length OTP Variants", "Variants", "Three lengths: four digits in one row, six in two groups, and eight in two groups."),
        ("input-otp-disabled-otp-input", "Disabled OTP Input", "States", "A code field that can't be typed in, with a note under it saying so."),
        ("input-otp-email-verification-flow", "Email Verification Flow", "Use Cases", "The screen after signing up: a mail icon, where the code went, the boxes, a button to verify and a link to send it again."),
        ("input-otp-masked-otp-input", "Masked OTP Input", "Variants", "The digits are blurred as they are typed, like a password. The eye button shows them."),
        ("input-otp-numeric-only-otp", "Numeric Only OTP", "Variants", "A field that takes digits and nothing else, and asks a phone for its number keyboard."),
        ("input-otp-otp-in-form-with-validation", "OTP in Form with Validation", "Standard", "A code field in a form with a label, a note and a Submit button. Submitting an incomplete code shows an error."),
        ("input-otp-otp-with-enhanced-focus-management", "OTP with Enhanced Focus Management", "Behavior", "The six boxes are one input underneath, so a click on any of them puts the caret at the next empty one."),
        ("input-otp-otp-with-error-state", "OTP with Error State", "States", "A complete code that isn't 123456 turns the boxes red and says why."),
        ("input-otp-otp-with-loading-state", "OTP with Loading State", "States", "Once all six digits are in, the field locks and a spinner says the code is being checked."),
        ("input-otp-otp-with-multiple-separators", "OTP with Multiple Separators", "Standard", "Six boxes in three pairs with a separator between each pair."),
        ("input-otp-otp-with-paste-optimization", "OTP with Paste Optimization", "Behavior", "Pasting keeps only what fits the pattern. The button fills the field from a messy sample to show it."),
        ("input-otp-otp-with-pattern-validation", "OTP with Pattern Validation", "Standard", "Six boxes in one row for a code of letters and digits."),
        ("input-otp-otp-with-resend-flow", "OTP with Resend Flow", "Behavior", "Resend Code is held back for sixty seconds, counting down, so a code can't be requested over and over."),
        ("input-otp-otp-with-success-state", "OTP with Success State", "States", "A complete code locks the field and shows a check with a line of confirmation."),
        ("input-otp-sms-verification", "SMS Verification", "Use Cases", "Confirming a phone number: where the text went, the boxes, a button, and a resend link that waits sixty seconds."),
        ("input-otp-standard-otp-input", "Standard OTP Input", "Standard", "Six boxes in two groups of three with a separator between them."),
        ("input-otp-transaction-confirmation", "Transaction Confirmation", "Use Cases", "Approving a payment: the amount and who it goes to, a warning, the code, and Cancel beside Confirm."),
        ("input-otp-two-factor-authentication", "Two-Factor Authentication", "Use Cases", "The second step of signing in: six digits from an authenticator app, or a longer backup code if you switch."),
    ],
    source: include_str!("input_otp.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "input-otp-auto-submit-otp" => input_otp_auto_submit_otp().into_any(),
        "input-otp-controlled-otp-input" => input_otp_controlled_otp_input().into_any(),
        "input-otp-different-length-otp-variants" => input_otp_different_length_otp_variants().into_any(),
        "input-otp-disabled-otp-input" => input_otp_disabled_otp_input().into_any(),
        "input-otp-email-verification-flow" => input_otp_email_verification_flow().into_any(),
        "input-otp-masked-otp-input" => input_otp_masked_otp_input().into_any(),
        "input-otp-numeric-only-otp" => input_otp_numeric_only_otp().into_any(),
        "input-otp-otp-in-form-with-validation" => input_otp_otp_in_form_with_validation().into_any(),
        "input-otp-otp-with-enhanced-focus-management" => input_otp_otp_with_enhanced_focus_management().into_any(),
        "input-otp-otp-with-error-state" => input_otp_otp_with_error_state().into_any(),
        "input-otp-otp-with-loading-state" => input_otp_otp_with_loading_state().into_any(),
        "input-otp-otp-with-multiple-separators" => input_otp_otp_with_multiple_separators().into_any(),
        "input-otp-otp-with-paste-optimization" => input_otp_otp_with_paste_optimization().into_any(),
        "input-otp-otp-with-pattern-validation" => input_otp_otp_with_pattern_validation().into_any(),
        "input-otp-otp-with-resend-flow" => input_otp_otp_with_resend_flow().into_any(),
        "input-otp-otp-with-success-state" => input_otp_otp_with_success_state().into_any(),
        "input-otp-sms-verification" => input_otp_sms_verification().into_any(),
        "input-otp-standard-otp-input" => input_otp_standard_otp_input().into_any(),
        "input-otp-transaction-confirmation" => input_otp_transaction_confirmation().into_any(),
        "input-otp-two-factor-authentication" => input_otp_two_factor_authentication().into_any(),
        _ => ().into_any(),
    }
}

// <input-otp-auto-submit-otp>
fn input_otp_auto_submit_otp() -> impl IntoView {
    let sent = RwSignal::new(String::new());
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="One-time password" pattern=OtpPattern::Digits on_complete=move |code: String| sent.set(code) />
            <p class="text-center text-sm text-muted-foreground" aria-live="polite">
                {move || sent.with(|sent| if sent.is_empty() { "The form submits itself once all six digits are entered.".to_string() } else { format!("Submitted {sent}.") })}
            </p>
        </div>
    }
}
// </input-otp-auto-submit-otp>

// <input-otp-controlled-otp-input>
fn input_otp_controlled_otp_input() -> impl IntoView {
    let (code, set_code) = signal(String::new());
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" value=code on_change=move |next| set_code.set(next) />
            <p class="text-center text-sm">
                {move || if code.get().is_empty() { "Enter your one-time password.".to_string() } else { format!("You entered: {}", code.get()) }}
            </p>
        </div>
    }
}
// </input-otp-controlled-otp-input>

// <input-otp-different-length-otp-variants>
fn input_otp_different_length_otp_variants() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <InputOtp label="4-digit code" length=4 pattern=OtpPattern::Digits />
            <InputOtp label="6-digit code" groups=&[3, 3] pattern=OtpPattern::Digits />
            <InputOtp label="8-digit code" length=8 groups=&[4, 4] pattern=OtpPattern::Digits />
        </div>
    }
}
// </input-otp-different-length-otp-variants>

// <input-otp-disabled-otp-input>
fn input_otp_disabled_otp_input() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" disabled=true />
            <p class="text-sm text-muted-foreground">"The OTP input is disabled."</p>
        </div>
    }
}
// </input-otp-disabled-otp-input>

// <input-otp-email-verification-flow>
fn input_otp_email_verification_flow() -> impl IntoView {
    let code = RwSignal::new(String::new());
    view! {
        <div class="flex w-full max-w-sm flex-col items-center gap-4 text-center">
            <span class="flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=MAIL /></span>
            <div>
                <h3 class="text-lg font-semibold">"Check your email"</h3>
                <p class="text-sm text-muted-foreground">"We sent a 6-digit code to user@example.com."</p>
            </div>
            <InputOtp label="Verification code" pattern=OtpPattern::Digits on_change=move |next| code.set(next) />
            <Button class="w-full" disabled=Signal::derive(move || code.with(|code| code.chars().count() < 6))>"Verify Email"</Button>
            <Button variant=Variant::Link class="h-auto p-0">"Resend code"</Button>
        </div>
    }
}
// </input-otp-email-verification-flow>

// <input-otp-masked-otp-input>
fn input_otp_masked_otp_input() -> impl IntoView {
    let shown = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-2">
            <div class="flex items-center gap-2">
                <div class=move || if shown.get() { "" } else { "[&_[data-slot=input-otp-slot]]:text-transparent [&_[data-slot=input-otp-slot]]:[text-shadow:0_0_6px_var(--foreground)]" }>
                    <InputOtp label="Verification code" pattern=OtpPattern::Digits />
                </div>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Show the code" attr:aria-pressed=move || shown.get().to_string() on:click=move |_| shown.update(|shown| *shown = !*shown)>
                    {move || if shown.get() { view! { <Icon d=EYE_OFF /> } } else { view! { <Icon d=EYE /> } }}
                </Button>
            </div>
            <p class="text-sm text-muted-foreground">"Press the eye to show the code."</p>
        </div>
    }
}
// </input-otp-masked-otp-input>

// <input-otp-numeric-only-otp>
fn input_otp_numeric_only_otp() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits />
            <p class="text-sm text-muted-foreground">"Digits only. Phones show the numeric keyboard."</p>
        </div>
    }
}
// </input-otp-numeric-only-otp>

// <input-otp-otp-in-form-with-validation>
fn input_otp_otp_in_form_with_validation() -> impl IntoView {
    let code = RwSignal::new(String::new());
    let tried = RwSignal::new(false);
    let short = move || tried.get() && code.with(|code| code.chars().count() < 6);
    view! {
        <form
            class="flex w-full max-w-xs flex-col gap-3"
            on:submit=move |ev| {
                ev.prevent_default();
                tried.set(true);
            }
        >
            <Field invalid=Signal::derive(short)>
                <FieldLabel html_for="form-otp">"One-Time Password"</FieldLabel>
                <InputOtp id="form-otp" name="otp" pattern=OtpPattern::Digits invalid=Signal::derive(short) on_change=move |next| code.set(next) />
                <FieldDescription>"Enter the code sent to your phone."</FieldDescription>
                <Show when=short>
                    <FieldError>"The code must be 6 digits."</FieldError>
                </Show>
            </Field>
            <Button attr:r#type="submit" class="w-fit">"Submit"</Button>
        </form>
    }
}
// </input-otp-otp-in-form-with-validation>

// <input-otp-otp-with-enhanced-focus-management>
fn input_otp_otp_with_enhanced_focus_management() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" />
            <p class="text-center text-sm text-muted-foreground">"Click anywhere on the input to focus it and start typing."</p>
        </div>
    }
}
// </input-otp-otp-with-enhanced-focus-management>

// <input-otp-otp-with-error-state>
fn input_otp_otp_with_error_state() -> impl IntoView {
    let code = RwSignal::new(String::new());
    let wrong = move || code.with(|code| code.chars().count() == 6 && code != "123456");
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits invalid=Signal::derive(wrong) on_change=move |next| code.set(next) />
            <p class="text-sm" class:text-destructive=wrong class:text-muted-foreground=move || !wrong() aria-live="polite">
                {move || if wrong() { "Invalid code. Please try again." } else { "Try 123456." }}
            </p>
        </div>
    }
}
// </input-otp-otp-with-error-state>

// <input-otp-otp-with-loading-state>
fn input_otp_otp_with_loading_state() -> impl IntoView {
    let busy = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits disabled=busy on_complete=move |_: String| busy.set(true) />
            <p class="flex h-5 items-center gap-2 text-sm text-muted-foreground" role="status">
                <Show when=move || busy.get()>
                    <Spinner decorative=true />
                    "Verifying code..."
                </Show>
            </p>
        </div>
    }
}
// </input-otp-otp-with-loading-state>

// <input-otp-otp-with-multiple-separators>
fn input_otp_otp_with_multiple_separators() -> impl IntoView {
    view! {
        <InputOtp label="Verification code" groups=&[2, 2, 2] />
    }
}
// </input-otp-otp-with-multiple-separators>

// <input-otp-otp-with-paste-optimization>
fn input_otp_otp_with_paste_optimization() -> impl IntoView {
    const SAMPLE: &str = "Your code: 482-913";
    let code = RwSignal::new(String::new());
    view! {
        <div class="flex flex-col items-center gap-3">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits value=code on_change=move |next| code.set(next) />
            <Button variant=Variant::Outline size=Size::Sm on:click=move |_| code.set(SAMPLE.chars().filter(char::is_ascii_digit).collect())>"Paste Code"</Button>
            <p class="text-center text-sm text-muted-foreground">{format!("Pastes “{SAMPLE}” and keeps only the digits.")}</p>
        </div>
    }
}
// </input-otp-otp-with-paste-optimization>

// <input-otp-otp-with-pattern-validation>
fn input_otp_otp_with_pattern_validation() -> impl IntoView {
    view! {
        <InputOtp label="Verification code" pattern=OtpPattern::DigitsAndChars />
    }
}
// </input-otp-otp-with-pattern-validation>

// <input-otp-otp-with-resend-flow>
fn input_otp_otp_with_resend_flow() -> impl IntoView {
    let left = RwSignal::new(60u32);
    let timer = set_interval_with_handle(move || left.update(|left| *left = left.saturating_sub(1)), Duration::from_secs(1));
    on_cleanup(move || {
        if let Ok(timer) = timer {
            timer.clear();
        }
    });
    view! {
        <div class="flex flex-col items-center gap-3">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits />
            <Button variant=Variant::Outline size=Size::Sm disabled=Signal::derive(move || left.get() > 0) on:click=move |_| left.set(60)>
                {move || match left.get() {
                    0 => "Resend Code".to_string(),
                    left => format!("Resend Code in {left}s"),
                }}
            </Button>
        </div>
    }
}
// </input-otp-otp-with-resend-flow>

// <input-otp-otp-with-success-state>
fn input_otp_otp_with_success_state() -> impl IntoView {
    let done = RwSignal::new(false);
    view! {
        <div class="flex flex-col items-center gap-2">
            <InputOtp label="Verification code" pattern=OtpPattern::Digits disabled=done on_complete=move |_: String| done.set(true) />
            <p class="flex h-5 items-center gap-2 text-sm text-emerald-600 [&_svg]:size-4" role="status">
                <Show when=move || done.get()>
                    <Icon d=CIRCLE_CHECK />
                    "Code verified successfully!"
                </Show>
            </p>
        </div>
    }
}
// </input-otp-otp-with-success-state>

// <input-otp-sms-verification>
fn input_otp_sms_verification() -> impl IntoView {
    let code = RwSignal::new(String::new());
    let left = RwSignal::new(60u32);
    let timer = set_interval_with_handle(move || left.update(|left| *left = left.saturating_sub(1)), Duration::from_secs(1));
    on_cleanup(move || {
        if let Ok(timer) = timer {
            timer.clear();
        }
    });
    view! {
        <div class="flex w-full max-w-sm flex-col items-center gap-4 text-center">
            <span class="flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=PHONE /></span>
            <div>
                <h3 class="text-lg font-semibold">"Verify your phone"</h3>
                <p class="text-sm text-muted-foreground">"We texted a code to +1 (555) 123-4567."</p>
            </div>
            <InputOtp label="Verification code" pattern=OtpPattern::Digits on_change=move |next| code.set(next) />
            <Button class="w-full" disabled=Signal::derive(move || code.with(|code| code.chars().count() < 6))>"Verify Phone Number"</Button>
            <Button variant=Variant::Link class="h-auto p-0" disabled=Signal::derive(move || left.get() > 0) on:click=move |_| left.set(60)>
                {move || match left.get() {
                    0 => "Resend code".to_string(),
                    left => format!("Resend code in {left}s"),
                }}
            </Button>
        </div>
    }
}
// </input-otp-sms-verification>

// <input-otp-standard-otp-input>
fn input_otp_standard_otp_input() -> impl IntoView {
    view! {
        <InputOtp label="Verification code" groups=&[3, 3] />
    }
}
// </input-otp-standard-otp-input>

// <input-otp-transaction-confirmation>
fn input_otp_transaction_confirmation() -> impl IntoView {
    let code = RwSignal::new(String::new());
    view! {
        <div class="flex w-full max-w-sm flex-col gap-4">
            <div>
                <h3 class="text-lg font-semibold">"Confirm transaction"</h3>
                <p class="text-sm text-muted-foreground">"Sending "<span class="font-medium text-foreground">"$1,250.00"</span>" to John Doe."</p>
            </div>
            <Alert>
                <Icon d=SHIELD_ALERT />
                <AlertTitle>"Security alert"</AlertTitle>
                <AlertDescription>"Never share this code. We will not ask for it."</AlertDescription>
            </Alert>
            <div class="flex justify-center">
                <InputOtp label="Confirmation code" pattern=OtpPattern::Digits on_change=move |next| code.set(next) />
            </div>
            <div class="grid grid-cols-2 gap-2">
                <Button variant=Variant::Outline>"Cancel"</Button>
                <Button disabled=Signal::derive(move || code.with(|code| code.chars().count() < 6))>"Confirm Transaction"</Button>
            </div>
        </div>
    }
}
// </input-otp-transaction-confirmation>

// <input-otp-two-factor-authentication>
fn input_otp_two_factor_authentication() -> impl IntoView {
    let backup = RwSignal::new(false);
    view! {
        <div class="flex w-full max-w-sm flex-col items-center gap-4 text-center">
            <div>
                <h3 class="text-lg font-semibold">"Two-factor authentication"</h3>
                <p class="text-sm text-muted-foreground">
                    {move || if backup.get() { "Enter one of your 8-character backup codes." } else { "Enter the code from your authenticator app." }}
                </p>
            </div>
            {move || if backup.get() {
                view! { <InputOtp label="Backup code" length=8 groups=&[4, 4] pattern=OtpPattern::DigitsAndChars /> }.into_any()
            } else {
                view! { <InputOtp label="Authenticator code" groups=&[3, 3] pattern=OtpPattern::Digits /> }.into_any()
            }}
            <Button class="w-full">"Verify"</Button>
            <Button variant=Variant::Link class="h-auto p-0" on:click=move |_| backup.update(|backup| *backup = !*backup)>
                {move || if backup.get() { "Use authenticator app" } else { "Use a backup code" }}
            </Button>
        </div>
    }
}
// </input-otp-two-factor-authentication>
