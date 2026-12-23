//! Examples of Alert: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CIRCLE_CHECK, CIRCLE_X, INFO, TRIANGLE_ALERT};
use crate::ui::alert::{Alert, AlertAction, AlertDescription, AlertTitle, AlertVariant};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "alert",
    title: "Alert",
    summary: "A message in a box, in five kinds: neutral, info, success, warning and error, each with more or less in it, from a bare title to an icon, a description and two buttons.",
    examples: &[
        ("alert-error-with-everything", "Error with Everything", "Error", "An icon, a title, a line of description and two buttons, in a destructive alert."),
        ("alert-error-with-title", "Error with Title", "Error", "Only a title, for news that fits in a word or two, in a destructive alert."),
        ("alert-error-with-title-and-action", "Error with Title and Action", "Error", "A title and two buttons, in a destructive alert."),
        ("alert-error-with-title-and-description", "Error with Title and Description", "Error", "A title and a sentence under it, in a destructive alert."),
        ("alert-error-with-title-description-and-action", "Error with Title, Description and Action", "Error", "A title, a sentence and two buttons, in a destructive alert."),
        ("alert-info-with-everything", "Info with Everything", "Info", "An icon, a title, a line of description and two buttons, in an info alert."),
        ("alert-info-with-title", "Info with Title", "Info", "Only a title, for news that fits in a word or two, in an info alert."),
        ("alert-info-with-title-and-action", "Info with Title and Action", "Info", "A title and two buttons, in an info alert."),
        ("alert-info-with-title-and-description", "Info with Title and Description", "Info", "A title and a sentence under it, in an info alert."),
        ("alert-info-with-title-description-and-action", "Info with Title, Description and Action", "Info", "A title, a sentence and two buttons, in an info alert."),
        ("alert-standard-with-everything", "Standard with Everything", "Standard", "An icon, a title, a line of description and two buttons, in a neutral alert, with no color of its own."),
        ("alert-standard-with-title", "Standard with Title", "Standard", "Only a title, for news that fits in a word or two, in a neutral alert, with no color of its own."),
        ("alert-standard-with-title-and-action", "Standard with Title and Action", "Standard", "A title and two buttons, in a neutral alert, with no color of its own."),
        ("alert-standard-with-title-and-description", "Standard with Title and Description", "Standard", "A title and a sentence under it, in a neutral alert, with no color of its own."),
        ("alert-standard-with-title-description-and-action", "Standard with Title, Description and Action", "Standard", "A title, a sentence and two buttons, in a neutral alert, with no color of its own."),
        ("alert-success-with-everything", "Success with Everything", "Success", "An icon, a title, a line of description and two buttons, in a success alert."),
        ("alert-success-with-title", "Success with Title", "Success", "Only a title, for news that fits in a word or two, in a success alert."),
        ("alert-success-with-title-and-action", "Success with Title and Action", "Success", "A title and two buttons, in a success alert."),
        ("alert-success-with-title-and-description", "Success with Title and Description", "Success", "A title and a sentence under it, in a success alert."),
        ("alert-success-with-title-description-and-action", "Success with Title, Description and Action", "Success", "A title, a sentence and two buttons, in a success alert."),
        ("alert-warning-with-everything", "Warning with Everything", "Warning", "An icon, a title, a line of description and two buttons, in a warning alert."),
        ("alert-warning-with-title", "Warning with Title", "Warning", "Only a title, for news that fits in a word or two, in a warning alert."),
        ("alert-warning-with-title-and-action", "Warning with Title and Action", "Warning", "A title and two buttons, in a warning alert."),
        ("alert-warning-with-title-and-description", "Warning with Title and Description", "Warning", "A title and a sentence under it, in a warning alert."),
        ("alert-warning-with-title-description-and-action", "Warning with Title, Description and Action", "Warning", "A title, a sentence and two buttons, in a warning alert."),
    ],
    source: include_str!("alert.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "alert-error-with-everything" => alert_error_with_everything().into_any(),
        "alert-error-with-title" => alert_error_with_title().into_any(),
        "alert-error-with-title-and-action" => alert_error_with_title_and_action().into_any(),
        "alert-error-with-title-and-description" => alert_error_with_title_and_description().into_any(),
        "alert-error-with-title-description-and-action" => alert_error_with_title_description_and_action().into_any(),
        "alert-info-with-everything" => alert_info_with_everything().into_any(),
        "alert-info-with-title" => alert_info_with_title().into_any(),
        "alert-info-with-title-and-action" => alert_info_with_title_and_action().into_any(),
        "alert-info-with-title-and-description" => alert_info_with_title_and_description().into_any(),
        "alert-info-with-title-description-and-action" => alert_info_with_title_description_and_action().into_any(),
        "alert-standard-with-everything" => alert_standard_with_everything().into_any(),
        "alert-standard-with-title" => alert_standard_with_title().into_any(),
        "alert-standard-with-title-and-action" => alert_standard_with_title_and_action().into_any(),
        "alert-standard-with-title-and-description" => alert_standard_with_title_and_description().into_any(),
        "alert-standard-with-title-description-and-action" => alert_standard_with_title_description_and_action().into_any(),
        "alert-success-with-everything" => alert_success_with_everything().into_any(),
        "alert-success-with-title" => alert_success_with_title().into_any(),
        "alert-success-with-title-and-action" => alert_success_with_title_and_action().into_any(),
        "alert-success-with-title-and-description" => alert_success_with_title_and_description().into_any(),
        "alert-success-with-title-description-and-action" => alert_success_with_title_description_and_action().into_any(),
        "alert-warning-with-everything" => alert_warning_with_everything().into_any(),
        "alert-warning-with-title" => alert_warning_with_title().into_any(),
        "alert-warning-with-title-and-action" => alert_warning_with_title_and_action().into_any(),
        "alert-warning-with-title-and-description" => alert_warning_with_title_and_description().into_any(),
        "alert-warning-with-title-description-and-action" => alert_warning_with_title_description_and_action().into_any(),
        _ => ().into_any(),
    }
}

// <alert-error-with-everything>
fn alert_error_with_everything() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Destructive>
            <Icon d=CIRCLE_X />
            <AlertTitle>"Error"</AlertTitle>
            <AlertDescription>"Something went wrong. Please try again later."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Retry"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-error-with-everything>

// <alert-error-with-title>
fn alert_error_with_title() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Destructive>
            <AlertTitle>"Error"</AlertTitle>
        </Alert>
    }
}
// </alert-error-with-title>

// <alert-error-with-title-and-action>
fn alert_error_with_title_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Destructive>
            <AlertTitle>"Error"</AlertTitle>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Retry"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-error-with-title-and-action>

// <alert-error-with-title-and-description>
fn alert_error_with_title_and_description() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Destructive>
            <AlertTitle>"Error"</AlertTitle>
            <AlertDescription>"Your request failed. Please try again."</AlertDescription>
        </Alert>
    }
}
// </alert-error-with-title-and-description>

// <alert-error-with-title-description-and-action>
fn alert_error_with_title_description_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Destructive>
            <AlertTitle>"Error"</AlertTitle>
            <AlertDescription>"Your request failed. Please try again."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Retry"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-error-with-title-description-and-action>

// <alert-info-with-everything>
fn alert_info_with_everything() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Info>
            <Icon d=INFO />
            <AlertTitle>"Info"</AlertTitle>
            <AlertDescription>"We ship updates to the beta every week."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Learn More"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-info-with-everything>

// <alert-info-with-title>
fn alert_info_with_title() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Info>
            <AlertTitle>"Info"</AlertTitle>
        </Alert>
    }
}
// </alert-info-with-title>

// <alert-info-with-title-and-action>
fn alert_info_with_title_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Info>
            <AlertTitle>"Info"</AlertTitle>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Learn More"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-info-with-title-and-action>

// <alert-info-with-title-and-description>
fn alert_info_with_title_and_description() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Info>
            <AlertTitle>"Info"</AlertTitle>
            <AlertDescription>"Some beta features may be limited."</AlertDescription>
        </Alert>
    }
}
// </alert-info-with-title-and-description>

// <alert-info-with-title-description-and-action>
fn alert_info_with_title_description_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Info>
            <AlertTitle>"Info"</AlertTitle>
            <AlertDescription>"Some beta features may be limited."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Learn More"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-info-with-title-description-and-action>

// <alert-standard-with-everything>
fn alert_standard_with_everything() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md">
            <Icon d=CIRCLE_CHECK />
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved and are now live."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-standard-with-everything>

// <alert-standard-with-title>
fn alert_standard_with_title() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md">
            <AlertTitle>"Success"</AlertTitle>
        </Alert>
    }
}
// </alert-standard-with-title>

// <alert-standard-with-title-and-action>
fn alert_standard_with_title_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md">
            <AlertTitle>"Success"</AlertTitle>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-standard-with-title-and-action>

// <alert-standard-with-title-and-description>
fn alert_standard_with_title_and_description() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md">
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved."</AlertDescription>
        </Alert>
    }
}
// </alert-standard-with-title-and-description>

// <alert-standard-with-title-description-and-action>
fn alert_standard_with_title_description_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md">
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-standard-with-title-description-and-action>

// <alert-success-with-everything>
fn alert_success_with_everything() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Success>
            <Icon d=CIRCLE_CHECK />
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved and are now live."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-success-with-everything>

// <alert-success-with-title>
fn alert_success_with_title() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Success>
            <AlertTitle>"Success"</AlertTitle>
        </Alert>
    }
}
// </alert-success-with-title>

// <alert-success-with-title-and-action>
fn alert_success_with_title_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Success>
            <AlertTitle>"Success"</AlertTitle>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-success-with-title-and-action>

// <alert-success-with-title-and-description>
fn alert_success_with_title_and_description() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Success>
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved."</AlertDescription>
        </Alert>
    }
}
// </alert-success-with-title-and-description>

// <alert-success-with-title-description-and-action>
fn alert_success_with_title_description_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Success>
            <AlertTitle>"Success"</AlertTitle>
            <AlertDescription>"Your changes have been saved."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"View Details"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Dismiss"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-success-with-title-description-and-action>

// <alert-warning-with-everything>
fn alert_warning_with_everything() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Warning>
            <Icon d=TRIANGLE_ALERT />
            <AlertTitle>"Warning"</AlertTitle>
            <AlertDescription>"This action cannot be undone."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Proceed"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Cancel"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-warning-with-everything>

// <alert-warning-with-title>
fn alert_warning_with_title() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Warning>
            <AlertTitle>"Warning"</AlertTitle>
        </Alert>
    }
}
// </alert-warning-with-title>

// <alert-warning-with-title-and-action>
fn alert_warning_with_title_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Warning>
            <AlertTitle>"Warning"</AlertTitle>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Proceed"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Cancel"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-warning-with-title-and-action>

// <alert-warning-with-title-and-description>
fn alert_warning_with_title_and_description() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Warning>
            <AlertTitle>"Warning"</AlertTitle>
            <AlertDescription>"Please proceed with caution."</AlertDescription>
        </Alert>
    }
}
// </alert-warning-with-title-and-description>

// <alert-warning-with-title-description-and-action>
fn alert_warning_with_title_description_and_action() -> impl IntoView {
    view! {
        <Alert class="w-full max-w-md" variant=AlertVariant::Warning>
            <AlertTitle>"Warning"</AlertTitle>
            <AlertDescription>"Please proceed with caution."</AlertDescription>
            <AlertAction class="static mt-2 flex gap-2 group-has-[>svg]/alert:col-start-2">
                <Button size=Size::Xs variant=Variant::Outline>"Proceed"</Button>
                <Button size=Size::Xs variant=Variant::Ghost>"Cancel"</Button>
            </AlertAction>
        </Alert>
    }
}
// </alert-warning-with-title-description-and-action>
