//! Examples of Sonner: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::button::{Button, Variant};
use crate::ui::sonner::{ToastPosition, toast};
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "sonner",
    title: "Sonner",
    summary: "Toasts: plain and in four kinds, with a description, an action or a longer stay, in any corner, and following work that is still running.",
    examples: &[
        ("sonner-basic-promise-toast", "Basic Promise Toast", "Promise", "A toast that says Loading, then turns into a success two seconds later, in place."),
        ("sonner-bottom-center-position", "Bottom Center Position", "Position", "One toast placed at the bottom center, whatever the Toaster's own position."),
        ("sonner-bottom-left-position", "Bottom Left Position", "Position", "One toast placed at the bottom left."),
        ("sonner-bottom-right-position", "Bottom Right Position", "Position", "One toast at the bottom right, which is also where the Toaster puts them by default."),
        ("sonner-default-toast", "Default Toast", "Standard", "One line and no icon. It leaves after four seconds."),
        ("sonner-error-toast", "Error Toast", "Standard", "A toast with the error icon."),
        ("sonner-info-toast", "Info Toast", "Standard", "A toast with the info icon."),
        ("sonner-loading-toast", "Loading Toast", "Promise", "A toast with a spinner that stays until something replaces or dismisses it. Here that is five seconds later."),
        ("sonner-non-dismissible-toast", "Non-Dismissible Toast", "Interactive", "A notice with no action and no way to answer it: it stays its five seconds and goes."),
        ("sonner-promise-toast-with-data", "Promise Toast with Data", "Promise", "A loading toast whose success line uses what the work returned: here, a name."),
        ("sonner-promise-toast-with-error", "Promise Toast with Error", "Promise", "A loading toast that ends in an error when the work fails."),
        ("sonner-success-toast", "Success Toast", "Standard", "A toast with the check icon."),
        ("sonner-toast-with-action-and-cancel", "Toast with Action and Cancel", "Interactive", "A warning before deleting, with a Delete button on the toast. Leaving it alone is the way to cancel: it closes by itself."),
        ("sonner-toast-with-action-button", "Toast with Action Button", "Interactive", "A toast with an Undo button. Pressing it closes the toast and shows another."),
        ("sonner-toast-with-cancel-button", "Toast with Cancel Button", "Interactive", "A question with a Cancel button, answered by a toast of its own."),
        ("sonner-toast-with-custom-duration", "Toast with Custom Duration", "Content", "A toast that stays ten seconds while others keep their four."),
        ("sonner-toast-with-custom-icon", "Toast with Custom Icon", "Content", "A payment confirmation. The icon comes from the toast's kind: success gives the check."),
        ("sonner-toast-with-description", "Toast with Description", "Content", "A title with a second, quieter line under it."),
        ("sonner-toast-with-multi-line-content", "Toast with Multi-line Content", "Content", "A success toast whose description runs to two sentences and wraps inside the toast."),
        ("sonner-toast-with-rich-html-content", "Toast with Rich HTML Content", "Content", "A chat notice: who wrote, what they said and when. A toast here takes a title and a description, so the three are set as text."),
        ("sonner-top-center-position", "Top Center Position", "Position", "One toast placed at the top center."),
        ("sonner-top-left-position", "Top Left Position", "Position", "One toast placed at the top left."),
        ("sonner-top-right-position", "Top Right Position", "Position", "One toast placed at the top right."),
        ("sonner-warning-toast", "Warning Toast", "Standard", "A toast with the warning icon."),
    ],
    source: include_str!("sonner.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "sonner-basic-promise-toast" => sonner_basic_promise_toast().into_any(),
        "sonner-bottom-center-position" => sonner_bottom_center_position().into_any(),
        "sonner-bottom-left-position" => sonner_bottom_left_position().into_any(),
        "sonner-bottom-right-position" => sonner_bottom_right_position().into_any(),
        "sonner-default-toast" => sonner_default_toast().into_any(),
        "sonner-error-toast" => sonner_error_toast().into_any(),
        "sonner-info-toast" => sonner_info_toast().into_any(),
        "sonner-loading-toast" => sonner_loading_toast().into_any(),
        "sonner-non-dismissible-toast" => sonner_non_dismissible_toast().into_any(),
        "sonner-promise-toast-with-data" => sonner_promise_toast_with_data().into_any(),
        "sonner-promise-toast-with-error" => sonner_promise_toast_with_error().into_any(),
        "sonner-success-toast" => sonner_success_toast().into_any(),
        "sonner-toast-with-action-and-cancel" => sonner_toast_with_action_and_cancel().into_any(),
        "sonner-toast-with-action-button" => sonner_toast_with_action_button().into_any(),
        "sonner-toast-with-cancel-button" => sonner_toast_with_cancel_button().into_any(),
        "sonner-toast-with-custom-duration" => sonner_toast_with_custom_duration().into_any(),
        "sonner-toast-with-custom-icon" => sonner_toast_with_custom_icon().into_any(),
        "sonner-toast-with-description" => sonner_toast_with_description().into_any(),
        "sonner-toast-with-multi-line-content" => sonner_toast_with_multi_line_content().into_any(),
        "sonner-toast-with-rich-html-content" => sonner_toast_with_rich_html_content().into_any(),
        "sonner-top-center-position" => sonner_top_center_position().into_any(),
        "sonner-top-left-position" => sonner_top_left_position().into_any(),
        "sonner-top-right-position" => sonner_top_right_position().into_any(),
        "sonner-warning-toast" => sonner_warning_toast().into_any(),
        _ => ().into_any(),
    }
}

// <sonner-basic-promise-toast>
fn sonner_basic_promise_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            let pending = toast::loading("Loading...");
            set_timeout(move || { pending.success("Data loaded successfully"); }, Duration::from_secs(2));
        }>
            "Load Data"
        </Button>
    }
}
// </sonner-basic-promise-toast>

// <sonner-bottom-center-position>
fn sonner_bottom_center_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::BottomCenter);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-bottom-center-position>

// <sonner-bottom-left-position>
fn sonner_bottom_left_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::BottomLeft);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-bottom-left-position>

// <sonner-bottom-right-position>
fn sonner_bottom_right_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::BottomRight);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-bottom-right-position>

// <sonner-default-toast>
fn sonner_default_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("Event has been created");
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-default-toast>

// <sonner-error-toast>
fn sonner_error_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::error("Something went wrong");
        }>
            "Show Error"
        </Button>
    }
}
// </sonner-error-toast>

// <sonner-info-toast>
fn sonner_info_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::info("New updates are available");
        }>
            "Show Info"
        </Button>
    }
}
// </sonner-info-toast>

// <sonner-loading-toast>
fn sonner_loading_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            let pending = toast::loading("Processing your request...");
            set_timeout(move || pending.dismiss(), Duration::from_secs(5));
        }>
            "Show Loading"
        </Button>
    }
}
// </sonner-loading-toast>

// <sonner-non-dismissible-toast>
fn sonner_non_dismissible_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This toast cannot be dismissed").description("It closes itself after 5 seconds.").duration(5_000);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-non-dismissible-toast>

// <sonner-promise-toast-with-data>
fn sonner_promise_toast_with_data() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            let pending = toast::loading("Creating user...");
            set_timeout(
                move || {
                    let name = "John Doe";
                    pending.success(format!("{name} has been added"));
                },
                Duration::from_secs(2),
            );
        }>
            "Create User"
        </Button>
    }
}
// </sonner-promise-toast-with-data>

// <sonner-promise-toast-with-error>
fn sonner_promise_toast_with_error() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            let pending = toast::loading("Saving changes...");
            set_timeout(move || { pending.error("Error: Network error"); }, Duration::from_secs(2));
        }>
            "Save Changes"
        </Button>
    }
}
// </sonner-promise-toast-with-error>

// <sonner-success-toast>
fn sonner_success_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::success("Your changes have been saved");
        }>
            "Show Success"
        </Button>
    }
}
// </sonner-success-toast>

// <sonner-toast-with-action-and-cancel>
fn sonner_toast_with_action_and_cancel() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::warning("Delete this file?")
                .description("This can't be undone. Leave this alone to cancel.")
                .action("Delete", || { toast::success("File deleted"); })
                .duration(8_000);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-action-and-cancel>

// <sonner-toast-with-action-button>
fn sonner_toast_with_action_button() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("Event has been created").action("Undo", || { toast("Action clicked"); });
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-action-button>

// <sonner-toast-with-cancel-button>
fn sonner_toast_with_cancel_button() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("Do you want to continue?").action("Cancel", || { toast("Action cancelled"); });
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-cancel-button>

// <sonner-toast-with-custom-duration>
fn sonner_toast_with_custom_duration() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This toast stays for 10 seconds").duration(10_000);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-custom-duration>

// <sonner-toast-with-custom-icon>
fn sonner_toast_with_custom_icon() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::success("Payment successful").description("Your payment has been processed.");
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-custom-icon>

// <sonner-toast-with-description>
fn sonner_toast_with_description() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("Event has been created").description("Monday, January 3rd at 6:00pm");
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-description>

// <sonner-toast-with-multi-line-content>
fn sonner_toast_with_multi_line_content() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::success("Profile updated successfully").description("Your changes are saved and visible to your team. It can take a minute for them to show everywhere.");
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-multi-line-content>

// <sonner-toast-with-rich-html-content>
fn sonner_toast_with_rich_html_content() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("John Doe sent you a message").description("“Here are the new mockups.” · 2 minutes ago");
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-toast-with-rich-html-content>

// <sonner-top-center-position>
fn sonner_top_center_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::TopCenter);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-top-center-position>

// <sonner-top-left-position>
fn sonner_top_left_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::TopLeft);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-top-left-position>

// <sonner-top-right-position>
fn sonner_top_right_position() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast("This is a toast").position(ToastPosition::TopRight);
        }>
            "Show Toast"
        </Button>
    }
}
// </sonner-top-right-position>

// <sonner-warning-toast>
fn sonner_warning_toast() -> impl IntoView {
    // <Toaster /> is mounted once, near the root of the app.
    view! {
        <Button variant=Variant::Outline on:click=move |_| {
            toast::warning("Your session will expire soon");
        }>
            "Show Warning"
        </Button>
    }
}
// </sonner-warning-toast>
