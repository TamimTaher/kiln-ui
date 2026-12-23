use super::class::merge;
use leptos::prelude::*;

#[derive(Clone, Copy, Default, PartialEq)]
pub enum FieldOrientation {
    /// Label, control and hint stacked.
    #[default]
    Vertical,
    /// Control and label on one row, such as a checkbox.
    Horizontal,
    /// Stacked in a narrow `FieldGroup`, one row once it is wide enough.
    Responsive,
}

impl FieldOrientation {
    fn name(self) -> &'static str {
        match self {
            Self::Vertical => "vertical",
            Self::Horizontal => "horizontal",
            Self::Responsive => "responsive",
        }
    }

    fn class(self) -> &'static str {
        match self {
            FieldOrientation::Vertical => "flex-col",
            // With a FieldContent (label over a description), the control
            // lines up with the label's line instead of the block's middle.
            FieldOrientation::Horizontal => {
                concat!(
                    "flex-row items-center has-[>[data-slot=field-content]]:items-start [&>[data-slot=field-label]]:flex-auto ",
                    "[&>[data-slot=field-content]>:is([data-slot=field-label],[data-slot=field-title])]:leading-5 ",
                    "has-[>[data-slot=field-content]]:[&>:is([data-slot=checkbox],[data-slot=radio-group-item],input[type=checkbox],input[type=radio])]:mt-0.5! ",
                    "has-[>[data-slot=field-content]]:[&>[data-slot=switch]]:mt-[calc((1.25rem-18.4px)/2)] ",
                    "has-[>[data-slot=field-content]]:[&>[data-slot=switch][data-size=sm]]:mt-[calc((1.25rem-0.875rem)/2)]",
                )
            }
            FieldOrientation::Responsive => {
                "flex-col @md/field-group:flex-row @md/field-group:items-center \
                 @md/field-group:[&>*]:min-w-0 @md/field-group:[&>*]:flex-1"
            }
        }
    }
}

/// One form control with its label, a hint and an error, laid out together.
///
/// Field only arranges; it doesn't hold values or validate. Tie the label to
/// the control with `html_for` and the control's id. `invalid` and
/// `disabled` restyle the label and hint; put `aria-invalid` and `disabled`
/// on the control itself as well.
#[component]
pub fn Field(
    #[prop(optional)] orientation: FieldOrientation,
    #[prop(optional, into)] invalid: MaybeProp<bool>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            role="group"
            data-slot="field"
            data-orientation=orientation.name()
            data-invalid=move || invalid.get().unwrap_or(false).to_string()
            data-disabled=move || disabled.get().unwrap_or(false).to_string()
            class=merge(&format!("group/field flex w-full min-w-0 gap-2 {}", orientation.class()), &class)
        >
            {children()}
        </div>
    }
}

/// The label of a `Field`. Wrapping a whole horizontal `Field` in it makes a
/// choice card: a bordered box, tinted while its radio or checkbox is checked.
#[component]
pub fn FieldLabel(
    /// The id of the control it names.
    #[prop(optional, into)]
    html_for: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    // Tied to a control, it sits on a 14px line; a label holding its own
    // content keeps the roomier one.
    let lead = if html_for.is_some() { "leading-none" } else { "leading-snug" };
    view! {
        <label
            for=html_for
            data-slot="field-label"
            class=merge(&format!(
                "flex w-fit min-w-0 max-w-full select-none items-center gap-2 wrap-break-word text-sm font-medium {lead} group-data-[disabled=true]/field:opacity-50 group-data-[invalid=true]/field:text-destructive has-[>[data-slot=field]]:w-full has-[>[data-slot=field]]:cursor-pointer has-[>[data-slot=field]]:rounded-control has-[>[data-slot=field]]:border has-[>[data-slot=field]]:border-border has-[>[data-slot=field]]:p-3 has-[:checked]:border-primary/40 has-[:checked]:bg-primary/5 dark:has-[>[data-slot=field]]:border-input dark:has-[:checked]:bg-primary/10"), &class)
        >
            {children()}
        </label>
    }
}

/// A line of help under (or above) the control.
#[component]
pub fn FieldDescription(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <p
            id=id
            data-slot="field-description"
            class=merge("min-w-0 wrap-break-word text-sm leading-normal text-muted-foreground group-data-[disabled=true]/field:opacity-50 [&>a]:underline [&>a]:underline-offset-4", &class)
        >
            {children()}
        </p>
    }
}

/// What to fix, in the destructive color. Announced when it appears.
#[component]
pub fn FieldError(
    #[prop(optional, into)] id: Option<String>,
    #[prop(optional, into)] errors: MaybeProp<Vec<String>>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let content = children.map_or_else(
        || {
            (move || {
                let mut seen = std::collections::HashSet::new();
                let messages = errors.get().unwrap_or_default().into_iter()
                    .filter(|message| !message.trim().is_empty() && seen.insert(message.clone()))
                    .collect::<Vec<_>>();
                if messages.len() < 2 {
                    return messages.into_iter().next().into_any();
                }
                view! {
                    <ul class="ms-4 list-disc">
                        {messages.into_iter().map(|message| view! { <li>{message}</li> }).collect_view()}
                    </ul>
                }.into_any()
            }).into_any()
        },
        |children| children(),
    );
    view! {
        <div id=id data-slot="field-error" aria-live="polite" class=merge("text-sm text-destructive", &class)>
            {content}
        </div>
    }
}

/// Stacks fields with an even gap. Responsive fields go side by side once
/// the group is wide enough.
#[component]
pub fn FieldGroup(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div
            data-slot="field-group"
            // A size container can't take its width from its content, so a
            // `w-fit` group would shrink to nothing; it drops the container.
            class=merge(
                if class.split_whitespace().any(|c| c == "w-fit") {
                    "flex w-full min-w-0 flex-col gap-6"
                } else {
                    "@container/field-group flex w-full min-w-0 flex-col gap-5"
                },
                &class,
            )
        >
            {children()}
        </div>
    }
}

/// A native `<fieldset>` for fields that answer one question, such as an
/// address. A screen reader announces its `FieldLegend` on the way in.
#[component]
pub fn FieldSet(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <fieldset
            data-slot="field-set"
            class=format!("m-0 flex min-w-0 flex-col gap-4 border-0 p-0 {class}")
        >
            {children()}
        </fieldset>
    }
}

#[derive(Clone, Copy, Default, PartialEq)]
pub enum LegendVariant {
    /// A heading for the set.
    #[default]
    Legend,
    /// Label-sized, for a single question such as a radio group.
    Label,
}

/// The title of a `FieldSet`.
#[component]
pub fn FieldLegend(
    #[prop(optional)] variant: LegendVariant,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let (variant, size) = match variant {
        LegendVariant::Legend => ("legend", "text-base"),
        LegendVariant::Label => ("label", "text-sm"),
    };
    view! {
        <legend data-slot="field-legend" data-variant=variant class=merge(&format!("mb-1 max-w-full p-0 font-medium {size}"), &class)>
            {children()}
        </legend>
    }
}

/// A line between fields, with optional text in the middle.
#[component]
pub fn FieldSeparator(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let gap = if children.is_some() { "gap-3" } else { "" };
    view! {
        <div
            role="separator"
            data-slot="field-separator"
            class=merge(&format!("relative flex items-center {gap} text-sm text-muted-foreground before:h-px before:flex-1 before:bg-border after:h-px after:flex-1 after:bg-border"), &class)
        >
            {children.map(|children| children())}
        </div>
    }
}

/// Groups a label and its description beside a control in a horizontal field.
#[component]
pub fn FieldContent(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="field-content" class=merge("flex min-w-0 flex-1 flex-col gap-1.5 leading-snug", &class)>{children()}</div> }
}

/// A label-styled title, for the text of a choice card.
#[component]
pub fn FieldTitle(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! { <div data-slot="field-title" class=merge("flex w-fit max-w-full min-w-0 items-center gap-2 text-sm font-medium leading-snug", &class)>{children()}</div> }
}
