//! Examples of Alert Dialog: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BELL, CALENDAR, CHECK, CIRCLE_CHECK, CIRCLE_HELP, DATABASE, EXTERNAL_LINK, INFO, LIGHTBULB, PARTY_POPPER, SPARKLES, TRASH, TRIANGLE_ALERT, X};
use crate::ui::alert_dialog::{AlertDialog, AlertDialogAction, AlertDialogCancel, AlertDialogContent, AlertDialogDescription, AlertDialogFooter, AlertDialogHeader, AlertDialogMedia, AlertDialogTitle, AlertDialogTrigger};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldError, FieldGroup, FieldLabel, FieldOrientation, FieldTitle};
use crate::ui::input::Input;
use crate::ui::kbd::Kbd;
use crate::ui::select::Select;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::textarea::Textarea;
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "alert-dialog",
    title: "Alert Dialog",
    summary: "Dialogs that wait for an answer: confirmations, destructive actions with their safeguards, short forms, notices, and news of success.",
    examples: &[
        ("alert-dialog-actions-with-icons", "Actions with Icons", "Custom Actions", "A leave-site confirmation whose Continue has an arrow-out icon after the word."),
        ("alert-dialog-actions-with-loading-state", "Actions with Loading State", "Custom Actions", "A download confirmation. The action shows a spinner for a moment, then the dialog closes."),
        ("alert-dialog-confirmation-with-centered-icon", "Confirmation with Centered Icon", "Confirmation", "A question with an icon in a tinted circle centered above it."),
        ("alert-dialog-confirmation-with-custom-button-labels", "Confirmation with Custom Button Labels", "Confirmation", "Buttons that say what they do, in place of Cancel and Continue."),
        ("alert-dialog-confirmation-with-detailed-description", "Confirmation with Detailed Description", "Confirmation", "A confirmation that lists everything the action will do before you agree to it."),
        ("alert-dialog-confirmation-with-icon", "Confirmation with Icon", "Confirmation", "A warning icon in a tile above the question."),
        ("alert-dialog-confirmation-with-short-content", "Confirmation with Short Content", "Confirmation", "A title, one sentence and two buttons."),
        ("alert-dialog-delete-confirmation-with-icon", "Delete Confirmation with Icon", "Destructive", "A trash icon above the question, and a destructive button that names what it deletes."),
        ("alert-dialog-destructive-with-checkbox-confirmation", "Destructive with Checkbox Confirmation", "Destructive", "The destructive button stays off until you tick a box saying you understand."),
        ("alert-dialog-destructive-with-consequence-details", "Destructive with Consequence Details", "Destructive", "What will break, listed in a tinted panel, before the button that breaks it."),
        ("alert-dialog-destructive-with-custom-styled-buttons", "Destructive with Custom Styled Buttons", "Destructive", "Two buttons named for what they do, with an X on the destructive one."),
        ("alert-dialog-destructive-with-item-count", "Destructive with Item Count", "Destructive", "The count of what will be deleted, in the title and again on the button."),
        ("alert-dialog-destructive-with-warning-badge", "Destructive with Warning Badge", "Destructive", "A database icon and a badge that says the action is permanent."),
        ("alert-dialog-form-with-checkboxes", "Form with Checkboxes", "Form", "Three ways to be notified, to tick before saving."),
        ("alert-dialog-form-with-description", "Form with Description", "Form", "One field with a line of help under it."),
        ("alert-dialog-form-with-radio-group", "Form with Radio Group", "Form", "Three export formats as cards to choose between."),
        ("alert-dialog-form-with-select", "Form with Select", "Form", "An email and a role to choose, for inviting someone."),
        ("alert-dialog-form-with-validation-state", "Form with Validation State", "Form", "Transfer stays off, and the field shows an error, until the name you type matches."),
        ("alert-dialog-information-with-action-button", "Information with Action Button", "Informational", "News with somewhere to go: a bell, a line, and a button to learn more."),
        ("alert-dialog-information-with-centered-icon", "Information with Centered Icon", "Informational", "A tip with a lightbulb in a tinted circle, and the keys it mentions drawn as keys."),
        ("alert-dialog-information-with-highlighted-content", "Information with Highlighted Content", "Informational", "What's new, as three muted cards."),
        ("alert-dialog-information-with-icon", "Information with Icon", "Informational", "A notice with an info icon and one button to dismiss it."),
        ("alert-dialog-information-with-long-content", "Information with Long Content", "Informational", "A long notice that scrolls inside the dialog, with one button to acknowledge it."),
        ("alert-dialog-information-with-status-badge", "Information with Status Badge", "Informational", "A maintenance notice with a calendar icon and an Upcoming badge."),
        ("alert-dialog-mixed-button-styles", "Mixed Button Styles", "Custom Actions", "Three buttons of different weight: Cancel set apart, an outline second choice, and the filled main one."),
        ("alert-dialog-multiple-inputs-dialog", "Multiple Inputs Dialog", "Form", "A subject and a message to send."),
        ("alert-dialog-simple-confirmation-dialog", "Simple Confirmation Dialog", "Confirmation", "The plain confirmation: a question, what it means, Cancel and Continue."),
        ("alert-dialog-simple-delete-confirmation", "Simple Delete Confirmation", "Destructive", "A destructive button that opens a confirmation with a destructive action."),
        ("alert-dialog-simple-information-alert", "Simple Information Alert", "Informational", "A notice with one button."),
        ("alert-dialog-simple-success-message", "Simple Success Message", "Success", "Good news and one button to carry on."),
        ("alert-dialog-single-input-dialog", "Single Input Dialog", "Form", "A rename dialog: one field, already holding the current name."),
        ("alert-dialog-split-actions-layout", "Split Actions Layout", "Custom Actions", "One action alone at the start of the footer and two grouped at the end."),
        ("alert-dialog-success-with-celebration", "Success with Celebration", "Success", "A milestone: a party icon, a card naming the achievement, and a cheerful button."),
        ("alert-dialog-success-with-centered-icon", "Success with Centered Icon", "Success", "A check in a tinted circle centered above the news."),
        ("alert-dialog-success-with-icon", "Success with Icon", "Success", "A check above a confirmation that names the amount paid."),
        ("alert-dialog-success-with-multiple-actions", "Success with Multiple Actions", "Success", "Good news with a second thing to do: close, or do it again."),
        ("alert-dialog-success-with-next-steps", "Success with Next Steps", "Success", "A project was created; three numbered steps say what to do next."),
        ("alert-dialog-success-with-summary-details", "Success with Summary Details", "Success", "An upload finished, with a panel that sums it up."),
        ("alert-dialog-vertical-button-stack", "Vertical Button Stack", "Custom Actions", "Four full-width buttons, one above the other, with Cancel last."),
    ],
    source: include_str!("alert_dialog.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "alert-dialog-actions-with-icons" => alert_dialog_actions_with_icons().into_any(),
        "alert-dialog-actions-with-loading-state" => alert_dialog_actions_with_loading_state().into_any(),
        "alert-dialog-confirmation-with-centered-icon" => alert_dialog_confirmation_with_centered_icon().into_any(),
        "alert-dialog-confirmation-with-custom-button-labels" => alert_dialog_confirmation_with_custom_button_labels().into_any(),
        "alert-dialog-confirmation-with-detailed-description" => alert_dialog_confirmation_with_detailed_description().into_any(),
        "alert-dialog-confirmation-with-icon" => alert_dialog_confirmation_with_icon().into_any(),
        "alert-dialog-confirmation-with-short-content" => alert_dialog_confirmation_with_short_content().into_any(),
        "alert-dialog-delete-confirmation-with-icon" => alert_dialog_delete_confirmation_with_icon().into_any(),
        "alert-dialog-destructive-with-checkbox-confirmation" => alert_dialog_destructive_with_checkbox_confirmation().into_any(),
        "alert-dialog-destructive-with-consequence-details" => alert_dialog_destructive_with_consequence_details().into_any(),
        "alert-dialog-destructive-with-custom-styled-buttons" => alert_dialog_destructive_with_custom_styled_buttons().into_any(),
        "alert-dialog-destructive-with-item-count" => alert_dialog_destructive_with_item_count().into_any(),
        "alert-dialog-destructive-with-warning-badge" => alert_dialog_destructive_with_warning_badge().into_any(),
        "alert-dialog-form-with-checkboxes" => alert_dialog_form_with_checkboxes().into_any(),
        "alert-dialog-form-with-description" => alert_dialog_form_with_description().into_any(),
        "alert-dialog-form-with-radio-group" => alert_dialog_form_with_radio_group().into_any(),
        "alert-dialog-form-with-select" => alert_dialog_form_with_select().into_any(),
        "alert-dialog-form-with-validation-state" => alert_dialog_form_with_validation_state().into_any(),
        "alert-dialog-information-with-action-button" => alert_dialog_information_with_action_button().into_any(),
        "alert-dialog-information-with-centered-icon" => alert_dialog_information_with_centered_icon().into_any(),
        "alert-dialog-information-with-highlighted-content" => alert_dialog_information_with_highlighted_content().into_any(),
        "alert-dialog-information-with-icon" => alert_dialog_information_with_icon().into_any(),
        "alert-dialog-information-with-long-content" => alert_dialog_information_with_long_content().into_any(),
        "alert-dialog-information-with-status-badge" => alert_dialog_information_with_status_badge().into_any(),
        "alert-dialog-mixed-button-styles" => alert_dialog_mixed_button_styles().into_any(),
        "alert-dialog-multiple-inputs-dialog" => alert_dialog_multiple_inputs_dialog().into_any(),
        "alert-dialog-simple-confirmation-dialog" => alert_dialog_simple_confirmation_dialog().into_any(),
        "alert-dialog-simple-delete-confirmation" => alert_dialog_simple_delete_confirmation().into_any(),
        "alert-dialog-simple-information-alert" => alert_dialog_simple_information_alert().into_any(),
        "alert-dialog-simple-success-message" => alert_dialog_simple_success_message().into_any(),
        "alert-dialog-single-input-dialog" => alert_dialog_single_input_dialog().into_any(),
        "alert-dialog-split-actions-layout" => alert_dialog_split_actions_layout().into_any(),
        "alert-dialog-success-with-celebration" => alert_dialog_success_with_celebration().into_any(),
        "alert-dialog-success-with-centered-icon" => alert_dialog_success_with_centered_icon().into_any(),
        "alert-dialog-success-with-icon" => alert_dialog_success_with_icon().into_any(),
        "alert-dialog-success-with-multiple-actions" => alert_dialog_success_with_multiple_actions().into_any(),
        "alert-dialog-success-with-next-steps" => alert_dialog_success_with_next_steps().into_any(),
        "alert-dialog-success-with-summary-details" => alert_dialog_success_with_summary_details().into_any(),
        "alert-dialog-vertical-button-stack" => alert_dialog_vertical_button_stack().into_any(),
        _ => ().into_any(),
    }
}

// <alert-dialog-actions-with-icons>
fn alert_dialog_actions_with_icons() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Visit Site"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Leave this site?"</AlertDialogTitle>
                    <AlertDialogDescription>"You're about to open an external page."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Continue"<Icon d=EXTERNAL_LINK attr:data-icon="inline-end" /></AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-actions-with-icons>

// <alert-dialog-actions-with-loading-state>
fn alert_dialog_actions_with_loading_state() -> impl IntoView {
    let open = RwSignal::new(false);
    let busy = RwSignal::new(false);
    view! {
        <AlertDialog open=open>
            <AlertDialogTrigger>"Download"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Download file?"</AlertDialogTitle>
                    <AlertDialogDescription>"report-2026.pdf, 2.4 MB"</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <Button
                        loading=busy
                        on:click=move |_| {
                            busy.set(true);
                            set_timeout(
                                move || {
                                    busy.set(false);
                                    open.set(false);
                                },
                                Duration::from_millis(1500),
                            );
                        }
                    >
                        "Download File"
                    </Button>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-actions-with-loading-state>

// <alert-dialog-confirmation-with-centered-icon>
fn alert_dialog_confirmation_with_centered_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Enable"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader class="items-center text-center">
                    <AlertDialogMedia class="rounded-full bg-primary/10 text-primary"><Icon d=CIRCLE_HELP /></AlertDialogMedia>
                    <AlertDialogTitle>"Enable Notifications"</AlertDialogTitle>
                    <AlertDialogDescription>"Get told when something needs your attention."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Not Now"</AlertDialogCancel>
                    <AlertDialogAction>"Enable"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-confirmation-with-centered-icon>

// <alert-dialog-confirmation-with-custom-button-labels>
fn alert_dialog_confirmation_with_custom_button_labels() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Leave Workspace"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Leave this workspace?"</AlertDialogTitle>
                    <AlertDialogDescription>"You'll lose access to its projects until someone invites you back."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Stay in Workspace"</AlertDialogCancel>
                    <AlertDialogAction>"Leave Workspace"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-confirmation-with-custom-button-labels>

// <alert-dialog-confirmation-with-detailed-description>
fn alert_dialog_confirmation_with_detailed_description() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Transfer Ownership"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Transfer ownership?"</AlertDialogTitle>
                    <AlertDialogDescription>"This hands the workspace to another member."</AlertDialogDescription>
                </AlertDialogHeader>
                <ul class="flex list-disc flex-col gap-1 ps-5 text-muted-foreground">
                    <li>"You lose admin access."</li>
                    <li>"Billing moves to the new owner."</li>
                    <li>"The new owner can remove you."</li>
                    <li>"The whole team is notified."</li>
                </ul>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Transfer"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-confirmation-with-detailed-description>

// <alert-dialog-confirmation-with-icon>
fn alert_dialog_confirmation_with_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Discard Changes"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=TRIANGLE_ALERT /></AlertDialogMedia>
                    <AlertDialogTitle>"Confirm Changes"</AlertDialogTitle>
                    <AlertDialogDescription>"You have unsaved work. If you leave now it will be lost."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Discard"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-confirmation-with-icon>

// <alert-dialog-confirmation-with-short-content>
fn alert_dialog_confirmation_with_short_content() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Mark as Complete"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Mark as Complete"</AlertDialogTitle>
                    <AlertDialogDescription>"This moves the task to Done."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Confirm"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-confirmation-with-short-content>

// <alert-dialog-delete-confirmation-with-icon>
fn alert_dialog_delete_confirmation_with_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete Project"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-destructive/10 text-destructive"><Icon d=TRASH /></AlertDialogMedia>
                    <AlertDialogTitle>"Delete Project"</AlertDialogTitle>
                    <AlertDialogDescription>"This removes the project and everything in it. It can't be undone."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Delete Project"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-delete-confirmation-with-icon>

// <alert-dialog-destructive-with-checkbox-confirmation>
fn alert_dialog_destructive_with_checkbox_confirmation() -> impl IntoView {
    let sure = RwSignal::new(false);
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete Account"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete your account?"</AlertDialogTitle>
                    <AlertDialogDescription>"All of your data will be removed for good."</AlertDialogDescription>
                </AlertDialogHeader>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="understand-permanent" on_checked_change=Callback::new(move |on| sure.set(on)) />
                    <FieldLabel html_for="understand-permanent" class="font-normal">"I understand this action is permanent"</FieldLabel>
                </Field>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive disabled=Signal::derive(move || !sure.get())>"Delete Account"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-destructive-with-checkbox-confirmation>

// <alert-dialog-destructive-with-consequence-details>
fn alert_dialog_destructive_with_consequence_details() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Revoke Access"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Revoke API key?"</AlertDialogTitle>
                    <AlertDialogDescription>"Anything using this key stops working at once."</AlertDialogDescription>
                </AlertDialogHeader>
                <ul class="flex list-disc flex-col gap-1 rounded-lg bg-destructive/10 p-3 ps-8 text-destructive">
                    <li>"3 integrations will be disconnected"</li>
                    <li>"Scheduled jobs will fail"</li>
                    <li>"The key can't be restored"</li>
                </ul>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Revoke Access"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-destructive-with-consequence-details>

// <alert-dialog-destructive-with-custom-styled-buttons>
fn alert_dialog_destructive_with_custom_styled_buttons() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Remove Member"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Remove team member?"</AlertDialogTitle>
                    <AlertDialogDescription>"They'll lose access to this workspace right away."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Keep Member"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive><Icon d=X attr:data-icon="inline-start" />"Remove Member"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-destructive-with-custom-styled-buttons>

// <alert-dialog-destructive-with-item-count>
fn alert_dialog_destructive_with_item_count() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete Selected"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete 24 items?"</AlertDialogTitle>
                    <AlertDialogDescription>"This can't be undone."</AlertDialogDescription>
                </AlertDialogHeader>
                <p class="text-xs text-muted-foreground">"Note: 3 of these items are referenced elsewhere."</p>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Delete 24 Items"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-destructive-with-item-count>

// <alert-dialog-destructive-with-warning-badge>
fn alert_dialog_destructive_with_warning_badge() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Clear Data"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=DATABASE /></AlertDialogMedia>
                    <AlertDialogTitle>"Clear all data?"<Badge variant=BadgeVariant::Destructive class="ms-2">"Permanent Action"</Badge></AlertDialogTitle>
                    <AlertDialogDescription>"Every record in this workspace will be erased."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Clear All Data"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-destructive-with-warning-badge>

// <alert-dialog-form-with-checkboxes>
fn alert_dialog_form_with_checkboxes() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Notification Settings"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Notification preferences"</AlertDialogTitle>
                    <AlertDialogDescription>"Choose how you'd like to hear from us."</AlertDialogDescription>
                </AlertDialogHeader>
                <FieldGroup class="gap-3">
                    <Field orientation=FieldOrientation::Horizontal><Checkbox id="ad-email" default_checked=true /><FieldLabel html_for="ad-email" class="font-normal">"Email"</FieldLabel></Field>
                    <Field orientation=FieldOrientation::Horizontal><Checkbox id="ad-push" default_checked=true /><FieldLabel html_for="ad-push" class="font-normal">"Push"</FieldLabel></Field>
                    <Field orientation=FieldOrientation::Horizontal><Checkbox id="ad-sms" /><FieldLabel html_for="ad-sms" class="font-normal">"SMS"</FieldLabel></Field>
                </FieldGroup>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Save"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-form-with-checkboxes>

// <alert-dialog-form-with-description>
fn alert_dialog_form_with_description() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Create API Key"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Create API key"</AlertDialogTitle>
                    <AlertDialogDescription>"Give the key a name you'll recognize later."</AlertDialogDescription>
                </AlertDialogHeader>
                <Field>
                    <FieldLabel html_for="ad-key-name">"Key Name"</FieldLabel>
                    <Input attr:id="ad-key-name" attr:placeholder="Production API Key" />
                    <FieldDescription>"Only you can see this name."</FieldDescription>
                </Field>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Create"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-form-with-description>

// <alert-dialog-form-with-radio-group>
fn alert_dialog_form_with_radio_group() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Export"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Export data"</AlertDialogTitle>
                    <AlertDialogDescription>"Choose a format for the file."</AlertDialogDescription>
                </AlertDialogHeader>
                <RadioGroup default_value="json" label="Format">
                    {[("export-json", "json", "JSON", "For other programs."), ("export-csv", "csv", "CSV", "For spreadsheets."), ("export-xml", "xml", "XML", "For older systems.")]
                        .map(|(id, value, title, line)| view! {
                            <FieldLabel html_for=id>
                                <Field orientation=FieldOrientation::Horizontal>
                                    <FieldContent>
                                        <FieldTitle>{title}</FieldTitle>
                                        <FieldDescription>{line}</FieldDescription>
                                    </FieldContent>
                                    <RadioGroupItem id=id value=value />
                                </Field>
                            </FieldLabel>
                        })
                        .collect_view()}
                </RadioGroup>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Export"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-form-with-radio-group>

// <alert-dialog-form-with-select>
fn alert_dialog_form_with_select() -> impl IntoView {
    let role = RwSignal::new("member".to_string());
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Invite"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Invite a teammate"</AlertDialogTitle>
                    <AlertDialogDescription>"They'll get an email with a link to join."</AlertDialogDescription>
                </AlertDialogHeader>
                <FieldGroup class="gap-4">
                    <Field>
                        <FieldLabel html_for="ad-invite-email">"Email"</FieldLabel>
                        <Input attr:id="ad-invite-email" attr:r#type="email" attr:placeholder="teammate@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="ad-invite-role">"Role"</FieldLabel>
                        <Select id="ad-invite-role" label="Role" class="w-full" value=role on_change=Callback::new(move |next| role.set(next))>
                            <option value="admin">"Admin"</option>
                            <option value="member">"Member"</option>
                            <option value="viewer">"Viewer"</option>
                        </Select>
                    </Field>
                </FieldGroup>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Send Invite"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-form-with-select>

// <alert-dialog-form-with-validation-state>
fn alert_dialog_form_with_validation_state() -> impl IntoView {
    let typed = RwSignal::new(String::new());
    let matches = move || typed.with(|typed| typed == "my-project");
    let wrong = move || typed.with(|typed| !typed.is_empty() && typed != "my-project");
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Transfer Project"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Transfer project"</AlertDialogTitle>
                    <AlertDialogDescription>"Type the project's name to confirm."</AlertDialogDescription>
                </AlertDialogHeader>
                <Field invalid=Signal::derive(move || wrong())>
                    <FieldLabel html_for="ad-transfer-name">"Project name"</FieldLabel>
                    <Input attr:id="ad-transfer-name" attr:placeholder="my-project" attr:aria-invalid=move || wrong().then_some("true") on:input=move |ev| typed.set(event_target_value(&ev)) />
                    <Show when=wrong>
                        <FieldError>"The name doesn't match my-project."</FieldError>
                    </Show>
                </Field>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction disabled=Signal::derive(move || !matches())>"Transfer"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-form-with-validation-state>

// <alert-dialog-information-with-action-button>
fn alert_dialog_information_with_action_button() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Updates"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=BELL /></AlertDialogMedia>
                    <AlertDialogTitle>"Stay Updated"</AlertDialogTitle>
                    <AlertDialogDescription>"We've added a weekly summary of what changed in your projects."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Not Now"</AlertDialogCancel>
                    <AlertDialogAction>"Learn More"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-action-button>

// <alert-dialog-information-with-centered-icon>
fn alert_dialog_information_with_centered_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Tip"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader class="items-center text-center">
                    <AlertDialogMedia class="rounded-full bg-primary/10 text-primary"><Icon d=LIGHTBULB /></AlertDialogMedia>
                    <AlertDialogTitle>"Pro Tip"</AlertDialogTitle>
                    <AlertDialogDescription>"Press "<Kbd>"⌘K"</Kbd>" from anywhere to open the command menu."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Got it"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-centered-icon>

// <alert-dialog-information-with-highlighted-content>
fn alert_dialog_information_with_highlighted_content() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger><Icon d=SPARKLES />"What's New"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"What's new"</AlertDialogTitle>
                    <AlertDialogDescription>"Three things we shipped this month."</AlertDialogDescription>
                </AlertDialogHeader>
                <ul class="flex flex-col gap-2">
                    {[("Dark Mode", "Follows your system setting."), ("Performance", "Pages load twice as fast."), ("Integrations", "Slack and GitHub are here.")]
                        .map(|(title, line)| view! {
                            <li class="rounded-lg bg-muted/60 p-3">
                                <p class="font-medium">{title}</p>
                                <p class="text-muted-foreground">{line}</p>
                            </li>
                        })
                        .collect_view()}
                </ul>
                <AlertDialogFooter>
                    <AlertDialogAction>"Got it"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-highlighted-content>

// <alert-dialog-information-with-icon>
fn alert_dialog_information_with_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Info"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=INFO /></AlertDialogMedia>
                    <AlertDialogTitle>"New Features Available"</AlertDialogTitle>
                    <AlertDialogDescription>"We've added new tools to your dashboard. Have a look around."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Got it"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-icon>

// <alert-dialog-information-with-long-content>
fn alert_dialog_information_with_long_content() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Privacy Policy"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Privacy policy update"</AlertDialogTitle>
                    <AlertDialogDescription>"Five things have changed."</AlertDialogDescription>
                </AlertDialogHeader>
                <div class="-mx-4 flex max-h-48 flex-col gap-3 overflow-y-auto px-4 text-muted-foreground" tabindex="0" role="region" aria-label="Changes">
                    {["We now store data in the region you choose.", "Exports include your full history.", "We keep logs for 30 days, down from 90.", "You can delete your account from Settings.", "We name every company that handles data for us."]
                        .iter()
                        .enumerate()
                        .map(|(n, change)| view! { <p>{format!("{}. {change}", n + 1)}</p> })
                        .collect_view()}
                </div>
                <AlertDialogFooter>
                    <AlertDialogAction>"I Understand"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-long-content>

// <alert-dialog-information-with-status-badge>
fn alert_dialog_information_with_status_badge() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Maintenance"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=CALENDAR /></AlertDialogMedia>
                    <AlertDialogTitle>"Scheduled maintenance"<Badge variant=BadgeVariant::Secondary class="ms-2">"Upcoming"</Badge></AlertDialogTitle>
                    <AlertDialogDescription>"The app will be read-only on Sunday from 2 to 4 AM."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Understood"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-information-with-status-badge>

// <alert-dialog-mixed-button-styles>
fn alert_dialog_mixed_button_styles() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Update Status"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Update status"</AlertDialogTitle>
                    <AlertDialogDescription>"What should happen to this task?"</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel class="sm:me-auto">"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Outline>"Mark as On Hold"</AlertDialogAction>
                    <AlertDialogAction>"Mark as Complete"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-mixed-button-styles>

// <alert-dialog-multiple-inputs-dialog>
fn alert_dialog_multiple_inputs_dialog() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Send Feedback"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Send feedback"</AlertDialogTitle>
                    <AlertDialogDescription>"Tell us what's on your mind."</AlertDialogDescription>
                </AlertDialogHeader>
                <FieldGroup class="gap-4">
                    <Field>
                        <FieldLabel html_for="ad-subject">"Subject"</FieldLabel>
                        <Input attr:id="ad-subject" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="ad-message">"Message"</FieldLabel>
                        <Textarea attr:id="ad-message" attr:rows="4" />
                    </Field>
                </FieldGroup>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Send"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-multiple-inputs-dialog>

// <alert-dialog-simple-confirmation-dialog>
fn alert_dialog_simple_confirmation_dialog() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Dialog"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Are you sure?"</AlertDialogTitle>
                    <AlertDialogDescription>"This action cannot be undone. This will permanently delete your account."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-simple-confirmation-dialog>

// <alert-dialog-simple-delete-confirmation>
fn alert_dialog_simple_delete_confirmation() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete Item"</AlertDialogTitle>
                    <AlertDialogDescription>"This item will be removed for good."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Delete"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-simple-delete-confirmation>

// <alert-dialog-simple-information-alert>
fn alert_dialog_simple_information_alert() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Alert"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"System Update"</AlertDialogTitle>
                    <AlertDialogDescription>"An update will be installed during the next maintenance window."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"OK"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-simple-information-alert>

// <alert-dialog-simple-success-message>
fn alert_dialog_simple_success_message() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Save"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Success"</AlertDialogTitle>
                    <AlertDialogDescription>"Your changes have been saved."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-simple-success-message>

// <alert-dialog-single-input-dialog>
fn alert_dialog_single_input_dialog() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Rename"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Rename project"</AlertDialogTitle>
                    <AlertDialogDescription>"Choose a new name."</AlertDialogDescription>
                </AlertDialogHeader>
                <Field>
                    <FieldLabel html_for="ad-rename">"Project name"</FieldLabel>
                    <Input attr:id="ad-rename" attr:value="Untitled Project" />
                </Field>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Save"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-single-input-dialog>

// <alert-dialog-split-actions-layout>
fn alert_dialog_split_actions_layout() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Review"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Review changes"</AlertDialogTitle>
                    <AlertDialogDescription>"Publish now, or keep a draft for later."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction variant=Variant::Ghost class="sm:me-auto">"Save as Draft"</AlertDialogAction>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Publish Now"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-split-actions-layout>

// <alert-dialog-success-with-celebration>
fn alert_dialog_success_with_celebration() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Celebrate"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader class="items-center text-center">
                    <AlertDialogMedia class="rounded-full bg-amber-500/15 text-amber-600"><Icon d=PARTY_POPPER /></AlertDialogMedia>
                    <AlertDialogTitle>"Congratulations!"</AlertDialogTitle>
                    <AlertDialogDescription>"You've closed your hundredth task."</AlertDialogDescription>
                </AlertDialogHeader>
                <div class="rounded-lg bg-muted/60 p-3 text-center">
                    <p class="text-xs uppercase tracking-wider text-muted-foreground">"Achievement Unlocked"</p>
                    <p class="font-semibold">"Century Club"</p>
                </div>
                <AlertDialogFooter>
                    <AlertDialogAction>"Awesome"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-celebration>

// <alert-dialog-success-with-centered-icon>
fn alert_dialog_success_with_centered_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Create Account"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader class="items-center text-center">
                    <AlertDialogMedia class="rounded-full bg-success/15 text-success-foreground"><Icon d=CHECK /></AlertDialogMedia>
                    <AlertDialogTitle>"Account Created"</AlertDialogTitle>
                    <AlertDialogDescription>"You're all set. Let's get you started."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Get Started"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-centered-icon>

// <alert-dialog-success-with-icon>
fn alert_dialog_success_with_icon() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Pay"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-success/15 text-success-foreground"><Icon d=CIRCLE_CHECK /></AlertDialogMedia>
                    <AlertDialogTitle>"Payment Successful"</AlertDialogTitle>
                    <AlertDialogDescription>"We charged $99.00 to your card. A receipt is on its way."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogAction>"Done"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-icon>

// <alert-dialog-success-with-multiple-actions>
fn alert_dialog_success_with_multiple_actions() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Send Invite"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Invitation sent"</AlertDialogTitle>
                    <AlertDialogDescription>"We've emailed them a link to join."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Close"</AlertDialogCancel>
                    <AlertDialogAction>"Invite Another"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-multiple-actions>

// <alert-dialog-success-with-next-steps>
fn alert_dialog_success_with_next_steps() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Create Project"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-success/15 text-success-foreground"><Icon d=CIRCLE_CHECK /></AlertDialogMedia>
                    <AlertDialogTitle>"Project created"</AlertDialogTitle>
                    <AlertDialogDescription>"Here's what to do next."</AlertDialogDescription>
                </AlertDialogHeader>
                <ol class="flex list-decimal flex-col gap-1 ps-5 text-muted-foreground">
                    <li>"Invite your team"</li>
                    <li>"Connect your tools"</li>
                    <li>"Create your first task"</li>
                </ol>
                <AlertDialogFooter>
                    <AlertDialogAction>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-next-steps>

// <alert-dialog-success-with-summary-details>
fn alert_dialog_success_with_summary_details() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Upload"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-success/15 text-success-foreground"><Icon d=CIRCLE_CHECK /></AlertDialogMedia>
                    <AlertDialogTitle>"Upload complete"</AlertDialogTitle>
                    <AlertDialogDescription>"Your files are ready."</AlertDialogDescription>
                </AlertDialogHeader>
                <dl class="grid grid-cols-2 gap-y-1 rounded-lg bg-muted/60 p-3">
                    <dt class="text-muted-foreground">"Files"</dt><dd class="text-end tabular-nums">"24"</dd>
                    <dt class="text-muted-foreground">"Size"</dt><dd class="text-end tabular-nums">"12.5 MB"</dd>
                    <dt class="text-muted-foreground">"Status"</dt><dd class="text-end">"Completed"</dd>
                </dl>
                <AlertDialogFooter>
                    <AlertDialogAction>"Done"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-success-with-summary-details>

// <alert-dialog-vertical-button-stack>
fn alert_dialog_vertical_button_stack() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Actions"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Choose an action"</AlertDialogTitle>
                    <AlertDialogDescription>"What would you like to do with this file?"</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter class="flex-col sm:flex-col">
                    <AlertDialogAction class="w-full">"Edit"</AlertDialogAction>
                    <AlertDialogAction variant=Variant::Outline class="w-full">"Duplicate"</AlertDialogAction>
                    <AlertDialogAction variant=Variant::Outline class="w-full">"Share"</AlertDialogAction>
                    <AlertDialogCancel class="w-full">"Cancel"</AlertDialogCancel>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </alert-dialog-vertical-button-stack>
