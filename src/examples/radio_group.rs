//! Examples of Radio Group: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CREDIT_CARD, PHONE, WALLET};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::Button;
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldLabel, FieldLegend, FieldOrientation, FieldSet, FieldTitle, LegendVariant};
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "radio-group",
    title: "Radio Group",
    summary: "One choice out of a few: stacked, in a row, in a grid, with descriptions, icons, cards and prices, in a form, and disabled.",
    examples: &[
        ("radio-group-basic-radiogroup", "Basic Radio Group", "Standard", "Three stacked options with the first one chosen. Choosing another releases it."),
        ("radio-group-horizontal-radiogroup", "Horizontal Radio Group", "Layout", "The same three options in one row."),
        ("radio-group-radiogroup-in-form", "Radio Group in Form", "Form", "A question in a form with nothing chosen yet. The form reports the answer when you submit it."),
        ("radio-group-radiogroup-in-grid", "Radio Group in Grid", "Layout", "Six options in two columns, for when a single column would run long."),
        ("radio-group-radiogroup-with-cards", "Radio Group with Cards", "Layout", "Three plans as bordered rows. The whole row is the target, and the chosen one is outlined."),
        ("radio-group-radiogroup-with-custom-content", "Radio Group with Custom Content", "Advanced", "Three tiers as selectable rows, each with a price badge, a line of description and what it includes."),
        ("radio-group-radiogroup-with-descriptions", "Radio Group with Descriptions", "Standard", "Three densities, each with a muted line under its label that says what choosing it does."),
        ("radio-group-radiogroup-with-disabled-states", "Radio Group with Disabled States", "Form", "Three groups side by side: every option on, the whole group disabled, and one option disabled on its own."),
        ("radio-group-radiogroup-with-icons", "Radio Group with Icons", "Advanced", "Three ways to pay, each with an icon before its label."),
    ],
    source: include_str!("radio_group.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "radio-group-basic-radiogroup" => radio_group_basic_radiogroup().into_any(),
        "radio-group-horizontal-radiogroup" => radio_group_horizontal_radiogroup().into_any(),
        "radio-group-radiogroup-in-form" => radio_group_radiogroup_in_form().into_any(),
        "radio-group-radiogroup-in-grid" => radio_group_radiogroup_in_grid().into_any(),
        "radio-group-radiogroup-with-cards" => radio_group_radiogroup_with_cards().into_any(),
        "radio-group-radiogroup-with-custom-content" => radio_group_radiogroup_with_custom_content().into_any(),
        "radio-group-radiogroup-with-descriptions" => radio_group_radiogroup_with_descriptions().into_any(),
        "radio-group-radiogroup-with-disabled-states" => radio_group_radiogroup_with_disabled_states().into_any(),
        "radio-group-radiogroup-with-icons" => radio_group_radiogroup_with_icons().into_any(),
        _ => ().into_any(),
    }
}

// <radio-group-basic-radiogroup>
fn radio_group_basic_radiogroup() -> impl IntoView {
    view! {
        <RadioGroup class="w-fit" default_value="option-1" label="Options">
            <div class="flex items-center gap-3">
                <RadioGroupItem id="basic-radio-1" value="option-1" />
                <FieldLabel html_for="basic-radio-1">"Option 1"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="basic-radio-2" value="option-2" />
                <FieldLabel html_for="basic-radio-2">"Option 2"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="basic-radio-3" value="option-3" />
                <FieldLabel html_for="basic-radio-3">"Option 3"</FieldLabel>
            </div>
        </RadioGroup>
    }
}
// </radio-group-basic-radiogroup>

// <radio-group-horizontal-radiogroup>
fn radio_group_horizontal_radiogroup() -> impl IntoView {
    view! {
        <RadioGroup class="flex w-fit flex-wrap gap-6" default_value="option-1" label="Options">
            <div class="flex items-center gap-3">
                <RadioGroupItem id="row-radio-1" value="option-1" />
                <FieldLabel html_for="row-radio-1">"Option 1"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="row-radio-2" value="option-2" />
                <FieldLabel html_for="row-radio-2">"Option 2"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="row-radio-3" value="option-3" />
                <FieldLabel html_for="row-radio-3">"Option 3"</FieldLabel>
            </div>
        </RadioGroup>
    }
}
// </radio-group-horizontal-radiogroup>

// <radio-group-radiogroup-in-form>
fn radio_group_radiogroup_in_form() -> impl IntoView {
    let choice = RwSignal::new(String::new());
    let sent = RwSignal::new(String::new());
    view! {
        <form
            class="flex w-full max-w-xs flex-col gap-4"
            on:submit=move |ev| {
                ev.prevent_default();
                sent.set(choice.get());
            }
        >
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Notify me about..."</FieldLegend>
                <RadioGroup name="notify" on_value_change=Callback::new(move |value| choice.set(value))>
                    <div class="flex items-center gap-3">
                        <RadioGroupItem id="notify-all" value="All new messages" />
                        <FieldLabel html_for="notify-all">"All new messages"</FieldLabel>
                    </div>
                    <div class="flex items-center gap-3">
                        <RadioGroupItem id="notify-mentions" value="Direct messages and mentions" />
                        <FieldLabel html_for="notify-mentions">"Direct messages and mentions"</FieldLabel>
                    </div>
                    <div class="flex items-center gap-3">
                        <RadioGroupItem id="notify-none" value="Nothing" />
                        <FieldLabel html_for="notify-none">"Nothing"</FieldLabel>
                    </div>
                </RadioGroup>
            </FieldSet>
            <Button attr:r#type="submit" class="w-fit">"Submit"</Button>
            <p class="text-sm text-muted-foreground" aria-live="polite">
                {move || sent.with(|sent| if sent.is_empty() { "Nothing submitted yet.".to_string() } else { format!("Submitted: {sent}") })}
            </p>
        </form>
    }
}
// </radio-group-radiogroup-in-form>

// <radio-group-radiogroup-in-grid>
fn radio_group_radiogroup_in_grid() -> impl IntoView {
    view! {
        <RadioGroup class="grid w-fit grid-cols-2 gap-x-8 gap-y-3" default_value="option-1" label="Options">
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-1" value="option-1" />
                <FieldLabel html_for="grid-radio-1">"Option 1"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-2" value="option-2" />
                <FieldLabel html_for="grid-radio-2">"Option 2"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-3" value="option-3" />
                <FieldLabel html_for="grid-radio-3">"Option 3"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-4" value="option-4" />
                <FieldLabel html_for="grid-radio-4">"Option 4"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-5" value="option-5" />
                <FieldLabel html_for="grid-radio-5">"Option 5"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="grid-radio-6" value="option-6" />
                <FieldLabel html_for="grid-radio-6">"Option 6"</FieldLabel>
            </div>
        </RadioGroup>
    }
}
// </radio-group-radiogroup-in-grid>

// <radio-group-radiogroup-with-cards>
fn radio_group_radiogroup_with_cards() -> impl IntoView {
    let plans = [
        ("card-plan-starter", "starter", "Starter Plan", "For a side project or a first launch."),
        ("card-plan-pro", "pro", "Professional Plan", "For a growing team that ships every week."),
        ("card-plan-enterprise", "enterprise", "Enterprise Plan", "For large teams with their own requirements."),
    ];
    view! {
        <RadioGroup class="w-full max-w-sm" default_value="starter" label="Plan">
            {plans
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
    }
}
// </radio-group-radiogroup-with-cards>

// <radio-group-radiogroup-with-custom-content>
fn radio_group_radiogroup_with_custom_content() -> impl IntoView {
    let tiers = [
        ("tier-free", "free", "Free", "$0/mo", "Try it out.", ["1 project", "Community support"]),
        ("tier-pro", "pro", "Pro", "$12/mo", "For work you get paid for.", ["Unlimited projects", "Email support"]),
        ("tier-enterprise", "enterprise", "Enterprise", "$49/mo", "For the whole company.", ["Single sign-on", "A named contact"]),
    ];
    view! {
        <RadioGroup class="w-full max-w-sm" default_value="pro" label="Tier">
            {tiers
                .map(|(id, value, title, price, line, features)| view! {
                    <FieldLabel html_for=id>
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>
                                    {title}
                                    <Badge variant=BadgeVariant::Secondary>{price}</Badge>
                                </FieldTitle>
                                <FieldDescription>{line}</FieldDescription>
                                <ul class="mt-1 flex list-disc flex-col gap-0.5 ps-4 text-sm font-normal text-muted-foreground">
                                    {features.map(|feature| view! { <li>{feature}</li> }).collect_view()}
                                </ul>
                            </FieldContent>
                            <RadioGroupItem id=id value=value />
                        </Field>
                    </FieldLabel>
                })
                .collect_view()}
        </RadioGroup>
    }
}
// </radio-group-radiogroup-with-custom-content>

// <radio-group-radiogroup-with-descriptions>
fn radio_group_radiogroup_with_descriptions() -> impl IntoView {
    let densities = [
        ("density-default", "default", "Default", "Standard spacing for most screens."),
        ("density-comfortable", "comfortable", "Comfortable", "More room between rows."),
        ("density-compact", "compact", "Compact", "Tight rows that show more at once."),
    ];
    view! {
        <RadioGroup class="w-full max-w-xs" default_value="comfortable" label="Density">
            {densities
                .map(|(id, value, title, line)| view! {
                    <Field orientation=FieldOrientation::Horizontal>
                        <RadioGroupItem id=id value=value />
                        <FieldContent>
                            <FieldLabel html_for=id>{title}</FieldLabel>
                            <FieldDescription>{line}</FieldDescription>
                        </FieldContent>
                    </Field>
                })
                .collect_view()}
        </RadioGroup>
    }
}
// </radio-group-radiogroup-with-descriptions>

// <radio-group-radiogroup-with-disabled-states>
fn radio_group_radiogroup_with_disabled_states() -> impl IntoView {
    view! {
        <div class="flex flex-wrap gap-10">
            <div class="flex flex-col gap-3">
                <p class="text-sm font-medium">"Regular State"</p>
                <RadioGroup default_value="1" label="Regular state">
                    <div class="flex items-center gap-3"><RadioGroupItem id="regular-1" value="1" /><FieldLabel html_for="regular-1">"Option 1"</FieldLabel></div>
                    <div class="flex items-center gap-3"><RadioGroupItem id="regular-2" value="2" /><FieldLabel html_for="regular-2">"Option 2"</FieldLabel></div>
                </RadioGroup>
            </div>
            <div class="flex flex-col gap-3">
                <p class="text-sm font-medium">"Disabled State"</p>
                <RadioGroup default_value="1" disabled=true label="Disabled state">
                    <Field orientation=FieldOrientation::Horizontal disabled=true><RadioGroupItem id="disabled-1" value="1" /><FieldLabel html_for="disabled-1">"Option 1"</FieldLabel></Field>
                    <Field orientation=FieldOrientation::Horizontal disabled=true><RadioGroupItem id="disabled-2" value="2" /><FieldLabel html_for="disabled-2">"Option 2"</FieldLabel></Field>
                </RadioGroup>
            </div>
            <div class="flex flex-col gap-3">
                <p class="text-sm font-medium">"Mixed State"</p>
                <RadioGroup default_value="1" label="Mixed state">
                    <div class="flex items-center gap-3"><RadioGroupItem id="mixed-1" value="1" /><FieldLabel html_for="mixed-1">"Option 1"</FieldLabel></div>
                    <Field orientation=FieldOrientation::Horizontal disabled=true><RadioGroupItem id="mixed-2" value="2" disabled=true /><FieldLabel html_for="mixed-2">"Option 2"</FieldLabel></Field>
                    <div class="flex items-center gap-3"><RadioGroupItem id="mixed-3" value="3" /><FieldLabel html_for="mixed-3">"Option 3"</FieldLabel></div>
                </RadioGroup>
            </div>
        </div>
    }
}
// </radio-group-radiogroup-with-disabled-states>

// <radio-group-radiogroup-with-icons>
fn radio_group_radiogroup_with_icons() -> impl IntoView {
    let methods = [
        ("pay-card", "card", CREDIT_CARD, "Credit Card"),
        ("pay-wallet", "wallet", WALLET, "Digital Wallet"),
        ("pay-mobile", "mobile", PHONE, "Mobile Payment"),
    ];
    view! {
        <RadioGroup class="w-fit" default_value="card" label="Payment method">
            {methods
                .map(|(id, value, icon, title)| view! {
                    <div class="flex items-center gap-3">
                        <RadioGroupItem id=id value=value />
                        <FieldLabel html_for=id class="[&_svg]:size-4 [&_svg]:text-muted-foreground">
                            <Icon d=icon />
                            {title}
                        </FieldLabel>
                    </div>
                })
                .collect_view()}
        </RadioGroup>
    }
}
// </radio-group-radiogroup-with-icons>
