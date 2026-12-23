//! Examples of Progress: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::progress::{Progress, ProgressLabel, ProgressValue};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "progress",
    title: "Progress",
    summary: "A bar for how far along something is: at five stages, in five heights, in the status colors, and with labels, counts and percentages around it.",
    examples: &[
        ("complete-progress", "Complete Progress", "Basic", "A bar filled to the end: the work is done."),
        ("progress-danger", "Danger", "Colored", "A quarter-full bar in the destructive color on a track tinted to match, for something running out or going wrong."),
        ("progress-default", "Default", "Sizes", "The bar at its own height, 60 percent full."),
        ("empty-progress", "Empty Progress", "Basic", "An empty track, before anything has started."),
        ("progress-extra-large", "Extra Large", "Sizes", "A 24-pixel track, for a screen where the bar is the main thing."),
        ("progress-extra-small", "Extra Small", "Sizes", "A hairline of 2 pixels, for a quiet indicator at the edge of a card."),
        ("progress-gradient", "Gradient", "Colored", "A fill that runs from the info color into the primary color."),
        ("half-progress", "Half Progress", "Basic", "A bar filled to the halfway point."),
        ("progress-info", "Info", "Colored", "A bar in the info color on a tinted track, for routine work in the background."),
        ("progress-large", "Large", "Sizes", "A 16-pixel track."),
        ("progress-multi-line-label", "Multi-line Label", "With Label", "A title, a line under it saying what is happening now, and the percentage, all above the bar."),
        ("quarter-progress", "Quarter Progress", "Basic", "A bar a quarter full, early in the task."),
        ("progress-small", "Small", "Sizes", "A 6-pixel track, a step up from the default hairline."),
        ("progress-success", "Success", "Colored", "A bar in the success color on a tinted track."),
        ("three-quarters-progress", "Three Quarters Progress", "Basic", "A bar three quarters full, close to the end."),
        ("progress-warning", "Warning", "Colored", "A half-full bar in the warning color on a tinted track."),
        ("progress-with-count", "With Count", "With Label", "A bar for 7 of 10 tasks, with the count above it in place of a percentage."),
        ("progress-with-label-above", "With Label Above", "With Label", "A bar with a word above it for what is underway, and no number."),
        ("progress-with-label-below", "With Label Below", "With Label", "A bar with a line of encouragement under it."),
        ("progress-with-percentage", "With Percentage", "With Label", "A label at the start of the row and the percentage at the end, above the bar."),
    ],
    source: include_str!("progress.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "complete-progress" => complete_progress().into_any(),
        "progress-danger" => progress_danger().into_any(),
        "progress-default" => progress_default().into_any(),
        "empty-progress" => empty_progress().into_any(),
        "progress-extra-large" => progress_extra_large().into_any(),
        "progress-extra-small" => progress_extra_small().into_any(),
        "progress-gradient" => progress_gradient().into_any(),
        "half-progress" => half_progress().into_any(),
        "progress-info" => progress_info().into_any(),
        "progress-large" => progress_large().into_any(),
        "progress-multi-line-label" => progress_multi_line_label().into_any(),
        "quarter-progress" => quarter_progress().into_any(),
        "progress-small" => progress_small().into_any(),
        "progress-success" => progress_success().into_any(),
        "three-quarters-progress" => three_quarters_progress().into_any(),
        "progress-warning" => progress_warning().into_any(),
        "progress-with-count" => progress_with_count().into_any(),
        "progress-with-label-above" => progress_with_label_above().into_any(),
        "progress-with-label-below" => progress_with_label_below().into_any(),
        "progress-with-percentage" => progress_with_percentage().into_any(),
        _ => ().into_any(),
    }
}

// <complete-progress>
fn complete_progress() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=100.0 class="w-full max-w-sm" />
    }
}
// </complete-progress>

// <progress-danger>
fn progress_danger() -> impl IntoView {
    view! {
        <Progress aria_label="Storage left" value=25.0 class="w-full max-w-sm [&_[data-slot=progress-indicator]]:bg-destructive [&_[data-slot=progress-track]]:bg-destructive/20" />
    }
}
// </progress-danger>

// <progress-default>
fn progress_default() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=60.0 class="w-full max-w-sm" />
    }
}
// </progress-default>

// <empty-progress>
fn empty_progress() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=0.0 class="w-full max-w-sm" />
    }
}
// </empty-progress>

// <progress-extra-large>
fn progress_extra_large() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=60.0 class="w-full max-w-sm [&_[data-slot=progress-track]]:h-6" />
    }
}
// </progress-extra-large>

// <progress-extra-small>
fn progress_extra_small() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=60.0 class="w-full max-w-sm [&_[data-slot=progress-track]]:h-0.5" />
    }
}
// </progress-extra-small>

// <progress-gradient>
fn progress_gradient() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=65.0 class="w-full max-w-sm [&_[data-slot=progress-indicator]]:bg-linear-to-r [&_[data-slot=progress-indicator]]:from-info [&_[data-slot=progress-indicator]]:to-primary" />
    }
}
// </progress-gradient>

// <half-progress>
fn half_progress() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=50.0 class="w-full max-w-sm" />
    }
}
// </half-progress>

// <progress-info>
fn progress_info() -> impl IntoView {
    view! {
        <Progress aria_label="Syncing" value=60.0 class="w-full max-w-sm [&_[data-slot=progress-indicator]]:bg-info [&_[data-slot=progress-track]]:bg-info/20" />
    }
}
// </progress-info>

// <progress-large>
fn progress_large() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=60.0 class="w-full max-w-sm [&_[data-slot=progress-track]]:h-4" />
    }
}
// </progress-large>

// <progress-multi-line-label>
fn progress_multi_line_label() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <div class="flex items-end justify-between gap-3 text-sm">
                <div>
                    <p id="setup-label" class="font-medium">"Project Setup"</p>
                    <p class="text-muted-foreground">"Installing dependencies"</p>
                </div>
                <span class="tabular-nums text-muted-foreground">"35%"</span>
            </div>
            <Progress value=35.0 attr:aria-labelledby="setup-label" />
        </div>
    }
}
// </progress-multi-line-label>

// <quarter-progress>
fn quarter_progress() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=25.0 class="w-full max-w-sm" />
    }
}
// </quarter-progress>

// <progress-small>
fn progress_small() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=60.0 class="w-full max-w-sm [&_[data-slot=progress-track]]:h-1.5" />
    }
}
// </progress-small>

// <progress-success>
fn progress_success() -> impl IntoView {
    view! {
        <Progress aria_label="Profile complete" value=70.0 class="w-full max-w-sm [&_[data-slot=progress-indicator]]:bg-success [&_[data-slot=progress-track]]:bg-success/20" />
    }
}
// </progress-success>

// <three-quarters-progress>
fn three_quarters_progress() -> impl IntoView {
    view! {
        <Progress aria_label="Progress" value=75.0 class="w-full max-w-sm" />
    }
}
// </three-quarters-progress>

// <progress-warning>
fn progress_warning() -> impl IntoView {
    view! {
        <Progress aria_label="Quota used" value=50.0 class="w-full max-w-sm [&_[data-slot=progress-indicator]]:bg-warning [&_[data-slot=progress-track]]:bg-warning/20" />
    }
}
// </progress-warning>

// <progress-with-count>
fn progress_with_count() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <div class="flex justify-between text-sm">
                <span id="tasks-label" class="font-medium">"Tasks completed"</span>
                <span class="tabular-nums text-muted-foreground">"7 of 10"</span>
            </div>
            <Progress value=7.0 max=10.0 attr:aria-labelledby="tasks-label" attr:aria-valuetext="7 of 10" />
        </div>
    }
}
// </progress-with-count>

// <progress-with-label-above>
fn progress_with_label_above() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <span id="upload-label" class="text-sm font-medium">"Uploading..."</span>
            <Progress value=45.0 attr:aria-labelledby="upload-label" />
        </div>
    }
}
// </progress-with-label-above>

// <progress-with-label-below>
fn progress_with_label_below() -> impl IntoView {
    view! {
        <div class="flex w-full max-w-sm flex-col gap-2">
            <Progress value=80.0 attr:aria-labelledby="almost-label" />
            <span id="almost-label" class="text-sm text-muted-foreground">"Almost there!"</span>
        </div>
    }
}
// </progress-with-label-below>

// <progress-with-percentage>
fn progress_with_percentage() -> impl IntoView {
    view! {
        <Progress value=65.0 class="w-full max-w-sm">
            <ProgressLabel>"Progress"</ProgressLabel>
            <ProgressValue />
        </Progress>
    }
}
// </progress-with-percentage>
