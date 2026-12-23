//! Examples of Textarea: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::field::{Field, FieldDescription, FieldError, FieldLabel};
use crate::ui::label::Label;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "textarea",
    title: "Textarea",
    summary: "Boxes for longer text: plain, labeled above, beside and inside, with a description, a hint, a count, an error, and disabled or read-only.",
    examples: &[
        ("disabled-textarea", "Disabled Textarea", "Standard", "A textarea that is dimmed and can't be focused or edited."),
        ("read-only-textarea", "Read Only Textarea", "Standard", "Text that can be focused, selected and copied but not changed."),
        ("required-textarea", "Required Textarea", "Form", "A labeled textarea with an asterisk after the label and `required` on the field."),
        ("short-textarea", "Short Textarea", "Standard", "A compact textarea that starts three rows tall."),
        ("simple-textarea", "Simple Textarea", "Standard", "A textarea and nothing else. With no visible label, `aria-label` names it."),
        ("textarea-with-character-count", "Textarea with Character Count", "Form", "A count under the field that rises as you type, against a limit of 200 that the field won't go past."),
        ("textarea-with-description", "Textarea with Description", "Labeled", "A line between the label and the field that says what to write."),
        ("textarea-with-error", "Textarea with Error", "Form", "An invalid textarea: a red border, and the reason under it, tied to the field for screen readers."),
        ("textarea-with-floating-label", "Textarea with Floating Label", "Labeled", "The label sits inside the empty field and moves up out of the way when the field is focused or filled."),
        ("textarea-with-helper-text", "Textarea with Helper Text", "Form", "A line under the field that says where the text will be used."),
        ("textarea-with-hint", "Textarea with Hint", "Form", "A muted Optional at the far end of the label's row."),
        ("textarea-with-inline-label", "Textarea with Inline Label", "Labeled", "The label beside the field, at its top, instead of above it."),
        ("textarea-with-label", "Textarea with Label", "Labeled", "The usual arrangement: a label stacked above the field."),
    ],
    source: include_str!("textarea.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "disabled-textarea" => disabled_textarea().into_any(),
        "read-only-textarea" => read_only_textarea().into_any(),
        "required-textarea" => required_textarea().into_any(),
        "short-textarea" => short_textarea().into_any(),
        "simple-textarea" => simple_textarea().into_any(),
        "textarea-with-character-count" => textarea_with_character_count().into_any(),
        "textarea-with-description" => textarea_with_description().into_any(),
        "textarea-with-error" => textarea_with_error().into_any(),
        "textarea-with-floating-label" => textarea_with_floating_label().into_any(),
        "textarea-with-helper-text" => textarea_with_helper_text().into_any(),
        "textarea-with-hint" => textarea_with_hint().into_any(),
        "textarea-with-inline-label" => textarea_with_inline_label().into_any(),
        "textarea-with-label" => textarea_with_label().into_any(),
        _ => ().into_any(),
    }
}

// <disabled-textarea>
fn disabled_textarea() -> impl IntoView {
    view! {
        <Textarea class="max-w-xs" attr:aria-label="Message" attr:disabled=true attr:placeholder="This textarea is disabled" />
    }
}
// </disabled-textarea>

// <read-only-textarea>
fn read_only_textarea() -> impl IntoView {
    view! {
        <Textarea class="max-w-xs" attr:aria-label="Message" attr:readonly=true prop:value="This content cannot be edited." />
    }
}
// </read-only-textarea>

// <required-textarea>
fn required_textarea() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="required-message">
                "Message"
                <span class="text-destructive" aria-hidden="true">"*"</span>
            </FieldLabel>
            <Textarea attr:id="required-message" attr:required=true attr:placeholder="Type your message" />
        </Field>
    }
}
// </required-textarea>

// <short-textarea>
fn short_textarea() -> impl IntoView {
    view! {
        <Textarea class="max-w-xs" attr:aria-label="Message" attr:rows="3" attr:placeholder="Shorter textarea" />
    }
}
// </short-textarea>

// <simple-textarea>
fn simple_textarea() -> impl IntoView {
    view! {
        <Textarea class="max-w-xs" attr:aria-label="Message" attr:placeholder="Type your message here." />
    }
}
// </simple-textarea>

// <textarea-with-character-count>
fn textarea_with_character_count() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="tweet">"Tweet"</FieldLabel>
            <Textarea
                attr:id="tweet"
                attr:maxlength="200"
                attr:placeholder="What's happening?"
                attr:aria-describedby="tweet-count"
                on:input=move |ev| length.set(event_target_value(&ev).chars().count())
            />
            <p id="tweet-count" class="text-end text-xs tabular-nums text-muted-foreground">{move || format!("{}/200", length.get())}</p>
        </Field>
    }
}
// </textarea-with-character-count>

// <textarea-with-description>
fn textarea_with_description() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="notes">"Notes"</FieldLabel>
            <FieldDescription id="notes-description">"Add any additional notes here."</FieldDescription>
            <Textarea attr:id="notes" attr:aria-describedby="notes-description" />
        </Field>
    }
}
// </textarea-with-description>

// <textarea-with-error>
fn textarea_with_error() -> impl IntoView {
    view! {
        <Field class="max-w-xs" invalid=true>
            <FieldLabel html_for="feedback">"Feedback"</FieldLabel>
            <Textarea attr:id="feedback" attr:aria-invalid="true" attr:aria-describedby="feedback-error" prop:value="Too short" />
            <FieldError id="feedback-error">"Feedback must be at least 10 characters."</FieldError>
        </Field>
    }
}
// </textarea-with-error>

// <textarea-with-floating-label>
fn textarea_with_floating_label() -> impl IntoView {
    view! {
        <div class="relative w-full max-w-xs">
            <Textarea class="peer pt-6" attr:id="floating-message" attr:placeholder=" " />
            <Label
                html_for="floating-message"
                class="pointer-events-none absolute start-3 top-4 text-muted-foreground transition-all peer-focus:top-1.5 peer-focus:text-xs peer-[:not(:placeholder-shown)]:top-1.5 peer-[:not(:placeholder-shown)]:text-xs"
            >
                "Message"
            </Label>
        </div>
    }
}
// </textarea-with-floating-label>

// <textarea-with-helper-text>
fn textarea_with_helper_text() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="bio">"Bio"</FieldLabel>
            <Textarea attr:id="bio" attr:aria-describedby="bio-help" attr:placeholder="Tell us about yourself" />
            <FieldDescription id="bio-help">"This will be displayed on your public profile."</FieldDescription>
        </Field>
    }
}
// </textarea-with-helper-text>

// <textarea-with-hint>
fn textarea_with_hint() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <div class="flex items-center justify-between">
                <FieldLabel html_for="description">"Description"</FieldLabel>
                <span class="text-sm text-muted-foreground">"Optional"</span>
            </div>
            <Textarea attr:id="description" />
        </Field>
    }
}
// </textarea-with-hint>

// <textarea-with-inline-label>
fn textarea_with_inline_label() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm items-start gap-3">
            <Label html_for="inline-message" class="pt-2">"Message"</Label>
            <Textarea attr:id="inline-message" attr:rows="3" />
        </div>
    }
}
// </textarea-with-inline-label>

// <textarea-with-label>
fn textarea_with_label() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="comment">"Comment"</FieldLabel>
            <Textarea attr:id="comment" attr:placeholder="Add your comment" />
        </Field>
    }
}
// </textarea-with-label>
