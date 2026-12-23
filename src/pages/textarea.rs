use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::textarea::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "textarea",
    group: "Inputs",
    title: "Textarea",
    icon: crate::icons::NAV_TEXTAREA,
    summary: "A multi-line text field for comments, messages and notes, that grows with its text where the browser supports it.",
    intro: "Textarea is a native multi-line text box for a comment, a message, a bio or a support note. Its classes include `field-sizing-content`, so in browsers that support CSS field sizing it starts small and grows with the text instead of scrolling. For a name, an email address or anything else that stays on one line, use an Input.",
    file: "src/ui/textarea.rs",
    source: include_str!("../ui/textarea.rs"),
    depends: &["input"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::textarea::Textarea;

view! {
    <Textarea attr:aria-label="Message" attr:placeholder="Type your message here." />
}"#,
    a11y: "Textarea renders a native `<textarea>`, so the browser handles typing, selection, scrolling and line breaks: Enter adds a new line rather than submitting the form, and Tab moves on rather than typing a tab. What it needs from you is a name. Give it a visible `<label>` whose `for` matches its `attr:id`, or `attr:aria-label` when nothing on screen names it. `attr:aria-invalid=\"true\"` turns the border red and tells a screen reader the text is wrong; say what is wrong in words next to it, tied with `attr:aria-describedby`.",
    keys: &[
        ("Enter", "Adds a new line."),
        ("Tab", "Moves focus to the next control."),
    ],
    demos: &[
        ("field", "Field", "Message as the label, a line of help, then the box. The help sits between the label and the textarea, so people see it before they start typing. The label's `for` matches the textarea's `attr:id`, so clicking Message focuses it."),
        ("max_height", "Max height", "Ten lines of meeting notes in a box capped by `max-h-40`. The textarea grows with its text up to 160 pixels, then scrolls, and shrinks again as lines are deleted. In a browser without field sizing it keeps its starting height and scrolls."),
        ("disabled", "Disabled", "`attr:disabled` means the box can't be focused or typed in, shows a not-allowed cursor, and stays out of the form data. The demo fades the label to match. Use it for a message that can't be edited yet."),
        ("invalid", "Invalid", "`attr:aria-invalid=\"true\"` turns the border and focus ring to the destructive color and tells a screen reader the text is wrong. The line under it says what to fix, tied to the box with `attr:aria-describedby`."),
        ("with_button", "Button", "A message box with a full-width Send message button under it, in a plain grid with a small gap. Use it when sending that text is the whole form, such as a feedback widget or a reply box."),
        ("rtl", "RTL", "A feedback field in Arabic or Hebrew, with its label, caret, and hint aligned from the right."),
    ],
    demo_source: include_str!("textarea.rs"),
    render,
    api: &[(
        "Textarea",
        &[("class", "String", "\"\"", "Extra classes: a width, a `max-h-*` cap, or a starting height such as `min-h-24`. Everything else goes on with `attr:` and `on:`.")],
    )],
};

demos!(hero, field, max_height, disabled, invalid, with_button, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Textarea
            class="max-w-xs"
            attr:aria-label="Message"
            attr:placeholder="Type your message here."
        />
    }
}
// </hero>

// <field>
fn field() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <label for="textarea-message" class="text-sm font-medium">
                "Message"
            </label>
            <p class="text-sm text-muted-foreground">"Enter your message below."</p>
            <Textarea attr:id="textarea-message" attr:placeholder="Type your message here." />
        </div>
    }
}
// </field>

// <max_height>
const NOTES: &str = "Agenda for Thursday:
1. Review the onboarding survey results.
2. Agree on the launch date for the billing page.
3. Decide who owns the help center rewrite.
4. Plan the next round of user interviews.
5. Go over the support queue from last week.
6. Pick the two bugs to fix before the release.
7. Check the budget for the design contractor.
8. Confirm the date of the team offsite.
9. Anything else.";

fn max_height() -> impl IntoView {
    view! {
        <Textarea class="max-h-40 max-w-xs" attr:aria-label="Meeting notes" prop:value=NOTES />
    }
}
// </max_height>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <label for="textarea-disabled" class="text-sm font-medium opacity-50">
                "Message"
            </label>
            <Textarea
                attr:id="textarea-disabled"
                attr:disabled=true
                attr:placeholder="Type your message here."
            />
        </div>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <label for="textarea-invalid" class="text-sm font-medium text-destructive">
                "Message"
            </label>
            <Textarea
                attr:id="textarea-invalid"
                attr:aria-invalid="true"
                attr:aria-describedby="textarea-invalid-error"
                attr:placeholder="Type your message here."
            />
            <p id="textarea-invalid-error" class="text-sm text-destructive">
                "Please enter a valid message."
            </p>
        </div>
    }
}
// </invalid>

// <with_button>
fn with_button() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <Textarea attr:aria-label="Message" attr:placeholder="Type your message here." />
            <Button>"Send message"</Button>
        </div>
    }
}
// </with_button>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="grid w-full max-w-xs gap-2">
            <label for="textarea-rtl" class="text-sm font-medium">
                {lang.text("التعليقات", "משוב")}
            </label>
            <Textarea
                attr:id="textarea-rtl"
                attr:rows="4"
                attr:placeholder=lang.text("تعليقاتك تساعدنا على التحسين...", "המשוב שלכם עוזר לנו להשתפר...")
                attr:aria-describedby="textarea-rtl-note"
            />
            <p id="textarea-rtl-note" class="text-sm text-muted-foreground">
                {lang.text("شاركنا أفكارك حول خدمتنا.", "שתפו אותנו במה שאתם חושבים על השירות.")}
            </p>
        </div>
    }
}
// </rtl>
