//! Examples of Checkbox: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldOrientation};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "checkbox",
    title: "Checkbox",
    summary: "Boxes to tick: one alone, lists down and across, a parent over its children, with descriptions, struck-through to-dos, and disabled.",
    examples: &[
        ("custom-indicator-checkbox", "Custom Indicator Checkbox", "Standard", "A checkbox that fills green when ticked, in place of the primary color."),
        ("disabled-checkbox", "Disabled Checkbox", "Standard", "Two boxes that can't be changed, one empty and one ticked. Their labels fade with them."),
        ("horizontal-list-checkbox", "Horizontal List Checkbox", "Standard", "The weekdays in a row that wraps, each with its own box."),
        ("indeterminate-checkbox", "Indeterminate Checkbox", "Standard", "A box that starts on the dash, the mark for some but not all. Ticking it settles it."),
        ("checkbox-nested-list", "Checkbox Nested List", "Standard", "A parent box over three features. It is ticked when all of them are, shows a dash when only some are, and ticking it sets all three."),
        ("right-aligned-checkbox", "Right Aligned Checkbox", "Standard", "Three settings with the label at the start of the row and the box at the end."),
        ("simple-checkbox", "Simple Checkbox", "Standard", "One box and its label, for a single yes or no."),
        ("todo-style-checkbox", "Todo Style Checkbox", "Standard", "A task that is struck through and muted once its box is ticked."),
        ("vertical-list-checkbox", "Vertical List Checkbox", "Standard", "Five languages stacked, one to a line. Any number can be ticked."),
        ("checkbox-with-description", "Checkbox with Description", "Standard", "A box whose label has a muted line under it saying what ticking it means."),
        ("checkbox-with-subtitle", "Checkbox with Subtitle", "Standard", "A label with a muted word after it on the same line."),
        ("checkbox-with-subtitle-and-description", "Checkbox with Subtitle and Description", "Standard", "Both: a muted word beside the label and a sentence under it."),
    ],
    source: include_str!("checkbox.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "custom-indicator-checkbox" => custom_indicator_checkbox().into_any(),
        "disabled-checkbox" => disabled_checkbox().into_any(),
        "horizontal-list-checkbox" => horizontal_list_checkbox().into_any(),
        "indeterminate-checkbox" => indeterminate_checkbox().into_any(),
        "checkbox-nested-list" => checkbox_nested_list().into_any(),
        "right-aligned-checkbox" => right_aligned_checkbox().into_any(),
        "simple-checkbox" => simple_checkbox().into_any(),
        "todo-style-checkbox" => todo_style_checkbox().into_any(),
        "vertical-list-checkbox" => vertical_list_checkbox().into_any(),
        "checkbox-with-description" => checkbox_with_description().into_any(),
        "checkbox-with-subtitle" => checkbox_with_subtitle().into_any(),
        "checkbox-with-subtitle-and-description" => checkbox_with_subtitle_and_description().into_any(),
        _ => ().into_any(),
    }
}

// <custom-indicator-checkbox>
fn custom_indicator_checkbox() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="custom-indicator" class="[&_input:checked]:border-green-600 [&_input:checked]:bg-green-600 [&_input:checked~span]:text-white" />
            <FieldLabel html_for="custom-indicator">"Custom green checkmark"</FieldLabel>
        </Field>
    }
}
// </custom-indicator-checkbox>

// <disabled-checkbox>
fn disabled_checkbox() -> impl IntoView {
    view! {
        <FieldGroup class="w-fit gap-3">
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <Checkbox id="disabled-unchecked" disabled=true />
                <FieldLabel html_for="disabled-unchecked">"Disabled unchecked"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <Checkbox id="disabled-checked" default_checked=true disabled=true />
                <FieldLabel html_for="disabled-checked">"Disabled checked"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
// </disabled-checkbox>

// <horizontal-list-checkbox>
fn horizontal_list_checkbox() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-x-6 gap-y-3">
            {["Monday", "Tuesday", "Wednesday", "Thursday", "Friday"]
                .map(|day| view! {
                    <Field orientation=FieldOrientation::Horizontal class="w-fit">
                        <Checkbox id=format!("day-{day}") />
                        <FieldLabel html_for=format!("day-{day}")>{day}</FieldLabel>
                    </Field>
                })
                .collect_view()}
        </div>
    }
}
// </horizontal-list-checkbox>

// <indeterminate-checkbox>
fn indeterminate_checkbox() -> impl IntoView {
    let mixed = RwSignal::new(true);
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="indeterminate" indeterminate=mixed on_checked_change=Callback::new(move |_| mixed.set(false)) />
            <FieldLabel html_for="indeterminate">"Indeterminate state"</FieldLabel>
        </Field>
    }
}
// </indeterminate-checkbox>

// <checkbox-nested-list>
fn checkbox_nested_list() -> impl IntoView {
    let features = [
        ("Analytics dashboard", RwSignal::new(true)),
        ("Advanced reporting", RwSignal::new(false)),
        ("Data export", RwSignal::new(false)),
    ];
    let count = move || features.iter().filter(|feature| feature.1.get()).count();
    view! {
        <FieldGroup class="w-fit gap-3">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox
                    id="features-all"
                    checked=Signal::derive(move || count() == 3)
                    indeterminate=Signal::derive(move || (1..3).contains(&count()))
                    on_checked_change=Callback::new(move |on| features.iter().for_each(|feature| feature.1.set(on)))
                />
                <FieldLabel html_for="features-all">"Select all features"</FieldLabel>
            </Field>
            <div class="flex flex-col gap-3 ps-6">
                {features
                    .map(|(title, on)| view! {
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id=format!("feature-{title}") checked=on on_checked_change=Callback::new(move |now| on.set(now)) />
                            <FieldLabel html_for=format!("feature-{title}") class="font-normal">{title}</FieldLabel>
                        </Field>
                    })
                    .collect_view()}
            </div>
        </FieldGroup>
    }
}
// </checkbox-nested-list>

// <right-aligned-checkbox>
fn right_aligned_checkbox() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs gap-3">
            {["Email notifications", "Push notifications", "SMS notifications"]
                .map(|title| view! {
                    <Field orientation=FieldOrientation::Horizontal class="justify-between">
                        <FieldLabel html_for=format!("right-{title}")>{title}</FieldLabel>
                        <Checkbox id=format!("right-{title}") />
                    </Field>
                })
                .collect_view()}
        </FieldGroup>
    }
}
// </right-aligned-checkbox>

// <simple-checkbox>
fn simple_checkbox() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="simple-terms" />
            <FieldLabel html_for="simple-terms">"Accept terms and conditions"</FieldLabel>
        </Field>
    }
}
// </simple-checkbox>

// <todo-style-checkbox>
fn todo_style_checkbox() -> impl IntoView {
    let done = RwSignal::new(false);
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="todo-docs" on_checked_change=Callback::new(move |on| done.set(on)) />
            <FieldLabel html_for="todo-docs">
                <span class="transition-colors" class:line-through=move || done.get() class:text-muted-foreground=move || done.get()>
                    "Complete the project documentation"
                </span>
            </FieldLabel>
        </Field>
    }
}
// </todo-style-checkbox>

// <vertical-list-checkbox>
fn vertical_list_checkbox() -> impl IntoView {
    view! {
        <FieldGroup class="w-fit gap-3">
            {["JavaScript", "TypeScript", "Python", "Java", "C#"]
                .map(|language| view! {
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id=format!("language-{language}") />
                        <FieldLabel html_for=format!("language-{language}")>{language}</FieldLabel>
                    </Field>
                })
                .collect_view()}
        </FieldGroup>
    }
}
// </vertical-list-checkbox>

// <checkbox-with-description>
fn checkbox_with_description() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-sm">
            <Checkbox id="marketing-emails" described_by="marketing-emails-hint" />
            <FieldContent>
                <FieldLabel html_for="marketing-emails">"Marketing emails"</FieldLabel>
                <FieldDescription id="marketing-emails-hint">"Receive emails about new products, features and updates."</FieldDescription>
            </FieldContent>
        </Field>
    }
}
// </checkbox-with-description>

// <checkbox-with-subtitle>
fn checkbox_with_subtitle() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="enable-notifications" />
            <FieldLabel html_for="enable-notifications">
                "Enable notifications"
                <span class="font-normal text-muted-foreground">"Recommended"</span>
            </FieldLabel>
        </Field>
    }
}
// </checkbox-with-subtitle>

// <checkbox-with-subtitle-and-description>
fn checkbox_with_subtitle_and_description() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-sm">
            <Checkbox id="security-alerts" described_by="security-alerts-hint" />
            <FieldContent>
                <FieldLabel html_for="security-alerts">
                    "Security alerts"
                    <span class="font-normal text-muted-foreground">"Recommended"</span>
                </FieldLabel>
                <FieldDescription id="security-alerts-hint">"Get notified about security updates and threats to your account."</FieldDescription>
            </FieldContent>
        </Field>
    }
}
// </checkbox-with-subtitle-and-description>
