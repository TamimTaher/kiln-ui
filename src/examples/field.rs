//! Examples of Field: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::checkbox::Checkbox;
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSeparator, FieldSet, FieldTitle, LegendVariant};
use crate::ui::input::Input;
use crate::ui::select::Select;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "field",
    title: "Field",
    summary: "A label, a control and its help, kept together: inputs, textareas, selects, checkboxes, radios, switches and sliders, stacked, side by side, in grids and in sets.",
    examples: &[
        ("field-checkbox-with-description", "Checkbox with Description", "Toggles", "A ticked box with a label and a line under it saying what it does."),
        ("field-choice-cards", "Choice Cards", "Advanced", "Two bordered cards to choose between, each a title and a note, with a radio at the end."),
        ("complex-multi-field-form", "Complex Multi-Field Form", "Advanced", "A small form in one set: two names on a row, an email across, and a country to choose."),
        ("field-group-with-separator", "Field Group with Separator", "Advanced", "Two sections of checkboxes with a rule between them. One box is ticked and locked."),
        ("field-fieldset-with-legend", "Fieldset with Legend", "Advanced", "A set of address fields under a legend and a line saying why they're asked for."),
        ("field-grid-layout", "Grid Layout", "Layouts", "Fields on a three-column grid: two names side by side, then a city across two columns with the state in the third."),
        ("field-horizontal-layout", "Horizontal Layout", "Layouts", "Two fields with each label beside its control."),
        ("field-horizontal-layout-input", "Horizontal Layout Input", "Basic Inputs", "A label of fixed width beside a text field, on one row."),
        ("field-input-with-description-above", "Input with Description Above", "Basic Inputs", "The rule for the value sits between the label and the field, where it's read first."),
        ("field-input-with-description-below", "Input with Description Below", "Basic Inputs", "A line of help under the field."),
        ("mixed-field-types-with-separators", "Mixed Field Types with Separators", "Advanced", "Contact fields, then a rule with words in it, then a box for anything else."),
        ("field-mixed-orientations", "Mixed Orientations", "Layouts", "A stacked text field, then a switch and a checkbox that each sit on one row with their label."),
        ("field-multiple-checkboxes", "Multiple Checkboxes", "Toggles", "Four checkboxes under one legend. Any number can be on."),
        ("field-multiple-inputs-in-group", "Multiple Inputs in Group", "Basic Inputs", "Three fields stacked in one group, evenly spaced."),
        ("field-multiple-selects", "Multiple Selects", "Selects", "Two selects stacked, each already set."),
        ("field-multiple-textareas-different-sizes", "Multiple Textareas - Different Sizes", "Text Areas", "Three textareas of two, four and eight rows, sized to what each is for."),
        ("field-nested-fields", "Nested Fields", "Layouts", "A shipping address: one field over another, then two sharing a row."),
        ("field-radio-buttons", "Radio Buttons", "Toggles", "Three ways to be notified under one legend. One is always chosen."),
        ("field-radio-with-descriptions", "Radio with Descriptions", "Toggles", "Three plans, each with its price on a muted line under the name."),
        ("field-range-slider", "Range Slider", "Advanced", "A budget as a range with two thumbs. The line above the track spells the range out."),
        ("field-responsive-layout", "Responsive Layout", "Layouts", "Labels above the fields while the group is narrow, and beside them once it is wide enough."),
        ("field-select-in-horizontal-layout", "Select in Horizontal Layout", "Selects", "A label beside a select that starts on a choice."),
        ("field-select-with-default-value", "Select with Default Value", "Selects", "A select that opens on a value, with a line under it saying what it is."),
        ("field-select-with-description", "Select with Description", "Selects", "A select with a placeholder until someone chooses, and a note under it."),
        ("field-select-with-groups", "Select with Groups", "Selects", "A select whose options are in two named groups."),
        ("field-select-with-helper-text-above", "Select with Helper Text Above", "Selects", "The note comes between the label and the select."),
        ("field-simple-checkbox", "Simple Checkbox", "Toggles", "One box and a sentence at normal weight beside it."),
        ("field-simple-input-with-label", "Simple Input with Label", "Basic Inputs", "A label above an email field."),
        ("field-simple-select", "Simple Select", "Selects", "A label above a select with a placeholder and five countries."),
        ("field-simple-slider", "Simple Slider", "Advanced", "A slider as a field: a title, a line that reads its value back, and the track."),
        ("field-simple-switch", "Simple Switch", "Toggles", "A label, then a switch, on one row."),
        ("field-simple-textarea", "Simple Textarea", "Text Areas", "A label above a textarea, with no hint."),
        ("field-switch-with-description", "Switch with Description", "Toggles", "A label and a note at the start of the row, and the switch at the end."),
        ("field-textarea-with-character-count", "Textarea with Character Count", "Text Areas", "A bio that stops at 500 characters, with a count under it that follows what you type."),
        ("field-textarea-with-description", "Textarea with Description", "Text Areas", "A textarea with a line of help under it."),
        ("field-textarea-with-detailed-instructions", "Textarea with Detailed Instructions", "Text Areas", "Instructions above the box, and a placeholder that shows the shape of a good answer."),
        ("field-textarea-with-helper-text-above", "Textarea with Helper Text Above", "Text Areas", "Two notes between the label and a tall box."),
        ("field-vertical-layout-default", "Vertical Layout (Default)", "Layouts", "The default arrangement: each label above its field, with a note under each."),
    ],
    source: include_str!("field.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "field-checkbox-with-description" => field_checkbox_with_description().into_any(),
        "field-choice-cards" => field_choice_cards().into_any(),
        "complex-multi-field-form" => complex_multi_field_form().into_any(),
        "field-group-with-separator" => field_group_with_separator().into_any(),
        "field-fieldset-with-legend" => field_fieldset_with_legend().into_any(),
        "field-grid-layout" => field_grid_layout().into_any(),
        "field-horizontal-layout" => field_horizontal_layout().into_any(),
        "field-horizontal-layout-input" => field_horizontal_layout_input().into_any(),
        "field-input-with-description-above" => field_input_with_description_above().into_any(),
        "field-input-with-description-below" => field_input_with_description_below().into_any(),
        "mixed-field-types-with-separators" => mixed_field_types_with_separators().into_any(),
        "field-mixed-orientations" => field_mixed_orientations().into_any(),
        "field-multiple-checkboxes" => field_multiple_checkboxes().into_any(),
        "field-multiple-inputs-in-group" => field_multiple_inputs_in_group().into_any(),
        "field-multiple-selects" => field_multiple_selects().into_any(),
        "field-multiple-textareas-different-sizes" => field_multiple_textareas_different_sizes().into_any(),
        "field-nested-fields" => field_nested_fields().into_any(),
        "field-radio-buttons" => field_radio_buttons().into_any(),
        "field-radio-with-descriptions" => field_radio_with_descriptions().into_any(),
        "field-range-slider" => field_range_slider().into_any(),
        "field-responsive-layout" => field_responsive_layout().into_any(),
        "field-select-in-horizontal-layout" => field_select_in_horizontal_layout().into_any(),
        "field-select-with-default-value" => field_select_with_default_value().into_any(),
        "field-select-with-description" => field_select_with_description().into_any(),
        "field-select-with-groups" => field_select_with_groups().into_any(),
        "field-select-with-helper-text-above" => field_select_with_helper_text_above().into_any(),
        "field-simple-checkbox" => field_simple_checkbox().into_any(),
        "field-simple-input-with-label" => field_simple_input_with_label().into_any(),
        "field-simple-select" => field_simple_select().into_any(),
        "field-simple-slider" => field_simple_slider().into_any(),
        "field-simple-switch" => field_simple_switch().into_any(),
        "field-simple-textarea" => field_simple_textarea().into_any(),
        "field-switch-with-description" => field_switch_with_description().into_any(),
        "field-textarea-with-character-count" => field_textarea_with_character_count().into_any(),
        "field-textarea-with-description" => field_textarea_with_description().into_any(),
        "field-textarea-with-detailed-instructions" => field_textarea_with_detailed_instructions().into_any(),
        "field-textarea-with-helper-text-above" => field_textarea_with_helper_text_above().into_any(),
        "field-vertical-layout-default" => field_vertical_layout_default().into_any(),
        _ => ().into_any(),
    }
}

// <field-checkbox-with-description>
fn field_checkbox_with_description() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-sm">
            <Checkbox id="sync-folders" default_checked=true />
            <FieldContent>
                <FieldLabel html_for="sync-folders">"Sync Desktop & Documents folders"</FieldLabel>
                <FieldDescription>"Your Desktop and Documents folders are synced with iCloud Drive."</FieldDescription>
            </FieldContent>
        </Field>
    }
}
// </field-checkbox-with-description>

// <field-choice-cards>
fn field_choice_cards() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-sm">
            <FieldLegend variant=LegendVariant::Label>"Compute Environment"</FieldLegend>
            <RadioGroup default_value="kubernetes" label="Compute environment">
                {[("env-kubernetes", "kubernetes", "Kubernetes", "Run GPU workloads on a K8s cluster."), ("env-vm", "vm", "Virtual Machine", "Access a VM with a GPU attached.")]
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
        </FieldSet>
    }
}
// </field-choice-cards>

// <complex-multi-field-form>
fn complex_multi_field_form() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-md">
            <FieldLegend>"Personal Information"</FieldLegend>
            <FieldGroup class="gap-4">
                <div class="grid grid-cols-2 gap-4">
                    <Field>
                        <FieldLabel html_for="multi-first">"First Name"</FieldLabel>
                        <Input attr:id="multi-first" attr:autocomplete="given-name" attr:placeholder="John" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="multi-last">"Last Name"</FieldLabel>
                        <Input attr:id="multi-last" attr:autocomplete="family-name" attr:placeholder="Doe" />
                    </Field>
                </div>
                <Field>
                    <FieldLabel html_for="multi-email">"Email"</FieldLabel>
                    <Input attr:id="multi-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="john@example.com" />
                </Field>
                <Field>
                    <FieldLabel html_for="multi-country">"Country"</FieldLabel>
                    <Select id="multi-country" label="Country" class="w-full">
                        <option value="">"Select country"</option>
                        <option value="us">"United States"</option>
                        <option value="uk">"United Kingdom"</option>
                        <option value="ca">"Canada"</option>
                        <option value="au">"Australia"</option>
                        <option value="de">"Germany"</option>
                    </Select>
                </Field>
            </FieldGroup>
        </FieldSet>
    }
}
// </complex-multi-field-form>

// <field-group-with-separator>
fn field_group_with_separator() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-sm">
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Responses"</FieldLegend>
                <FieldDescription>"Get notified when someone replies to you."</FieldDescription>
                <FieldGroup class="gap-3">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="responses-push" default_checked=true disabled=true />
                        <FieldLabel html_for="responses-push" class="font-normal">"Push notifications"</FieldLabel>
                    </Field>
                </FieldGroup>
            </FieldSet>
            <FieldSeparator />
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Tasks"</FieldLegend>
                <FieldDescription>"Get notified when a task you follow changes."</FieldDescription>
                <FieldGroup class="gap-3">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="tasks-push" />
                        <FieldLabel html_for="tasks-push" class="font-normal">"Push notifications"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="tasks-email" />
                        <FieldLabel html_for="tasks-email" class="font-normal">"Email notifications"</FieldLabel>
                    </Field>
                </FieldGroup>
            </FieldSet>
        </FieldGroup>
    }
}
// </field-group-with-separator>

// <field-fieldset-with-legend>
fn field_fieldset_with_legend() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-md">
            <FieldLegend>"Address Information"</FieldLegend>
            <FieldDescription>"We need your address to deliver your order."</FieldDescription>
            <FieldGroup class="gap-4">
                <Field>
                    <FieldLabel html_for="set-street">"Street Address"</FieldLabel>
                    <Input attr:id="set-street" attr:autocomplete="street-address" attr:placeholder="123 Main St" />
                </Field>
                <div class="grid grid-cols-2 gap-4">
                    <Field>
                        <FieldLabel html_for="set-city">"City"</FieldLabel>
                        <Input attr:id="set-city" attr:autocomplete="address-level2" attr:placeholder="New York" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="set-postal">"Postal Code"</FieldLabel>
                        <Input attr:id="set-postal" attr:autocomplete="postal-code" attr:placeholder="90502" />
                    </Field>
                </div>
            </FieldGroup>
        </FieldSet>
    }
}
// </field-fieldset-with-legend>

// <field-grid-layout>
fn field_grid_layout() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-md">
            <FieldLegend>"Personal Details"</FieldLegend>
            <div class="grid grid-cols-3 gap-4">
                <Field class="col-span-3 sm:col-span-1">
                    <FieldLabel html_for="grid-first">"First Name"</FieldLabel>
                    <Input attr:id="grid-first" attr:autocomplete="given-name" />
                </Field>
                <Field class="col-span-3 sm:col-span-2">
                    <FieldLabel html_for="grid-last">"Last Name"</FieldLabel>
                    <Input attr:id="grid-last" attr:autocomplete="family-name" />
                </Field>
                <Field class="col-span-2">
                    <FieldLabel html_for="grid-city">"City"</FieldLabel>
                    <Input attr:id="grid-city" attr:autocomplete="address-level2" />
                </Field>
                <Field>
                    <FieldLabel html_for="grid-state">"State"</FieldLabel>
                    <Input attr:id="grid-state" attr:autocomplete="address-level1" />
                </Field>
            </div>
        </FieldSet>
    }
}
// </field-grid-layout>

// <field-horizontal-layout>
fn field_horizontal_layout() -> impl IntoView {
    let language = RwSignal::new("en".to_string());
    view! {
        <FieldGroup class="w-full max-w-sm gap-4">
            <Field orientation=FieldOrientation::Horizontal>
                <FieldLabel html_for="row-username" class="w-24 shrink-0">"Username"</FieldLabel>
                <Input attr:id="row-username" attr:autocomplete="username" />
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <FieldLabel html_for="row-language" class="w-24 shrink-0">"Language"</FieldLabel>
                <Select id="row-language" label="Language" class="w-full" value=language on_change=Callback::new(move |next| language.set(next))>
                    <option value="en">"English"</option>
                    <option value="es">"Spanish"</option>
                    <option value="fr">"French"</option>
                </Select>
            </Field>
        </FieldGroup>
    }
}
// </field-horizontal-layout>

// <field-horizontal-layout-input>
fn field_horizontal_layout_input() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-sm">
            <FieldLabel html_for="display-name" class="w-28 shrink-0">"Display Name"</FieldLabel>
            <Input attr:id="display-name" attr:placeholder="John D." />
        </Field>
    }
}
// </field-horizontal-layout-input>

// <field-input-with-description-above>
fn field_input_with_description_above() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="above-password">"Password"</FieldLabel>
            <FieldDescription>"Must be at least 8 characters long."</FieldDescription>
            <Input attr:id="above-password" attr:r#type="password" attr:autocomplete="new-password" attr:placeholder="********" />
        </Field>
    }
}
// </field-input-with-description-above>

// <field-input-with-description-below>
fn field_input_with_description_below() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="below-username">"Username"</FieldLabel>
            <Input attr:id="below-username" attr:autocomplete="username" attr:placeholder="johndoe" />
            <FieldDescription>"Choose a unique username for your account."</FieldDescription>
        </Field>
    }
}
// </field-input-with-description-below>

// <mixed-field-types-with-separators>
fn mixed_field_types_with_separators() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-sm">
            <FieldLegend>"Contact Information"</FieldLegend>
            <FieldGroup class="gap-4">
                <Field>
                    <FieldLabel html_for="mixed-phone">"Phone"</FieldLabel>
                    <Input attr:id="mixed-phone" attr:r#type="tel" attr:autocomplete="tel" attr:placeholder="+1 (555) 000-0000" />
                </Field>
                <Field>
                    <FieldLabel html_for="mixed-email">"Email"</FieldLabel>
                    <Input attr:id="mixed-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="you@example.com" />
                </Field>
                <FieldSeparator>"Additional Details"</FieldSeparator>
                <Field>
                    <FieldLabel html_for="mixed-more">"Additional Information"</FieldLabel>
                    <Textarea attr:id="mixed-more" attr:rows="3" />
                </Field>
            </FieldGroup>
        </FieldSet>
    }
}
// </mixed-field-types-with-separators>

// <field-mixed-orientations>
fn field_mixed_orientations() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-sm gap-4">
            <Field>
                <FieldLabel html_for="project-name">"Project Name"</FieldLabel>
                <Input attr:id="project-name" attr:value="My Project" />
                <FieldDescription>"Your team sees this name."</FieldDescription>
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="justify-between">
                <FieldLabel html_for="project-public">"Make project public"</FieldLabel>
                <Switch id="project-public" />
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="project-archive" />
                <FieldLabel html_for="project-archive" class="font-normal">"Archive this project when complete"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
// </field-mixed-orientations>

// <field-multiple-checkboxes>
fn field_multiple_checkboxes() -> impl IntoView {
    view! {
        <FieldSet class="w-fit">
            <FieldLegend variant=LegendVariant::Label>"Show these items on the desktop"</FieldLegend>
            <FieldGroup class="gap-3">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="desktop-hard" default_checked=true />
                    <FieldLabel html_for="desktop-hard" class="font-normal">"Hard disks"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="desktop-external" />
                    <FieldLabel html_for="desktop-external" class="font-normal">"External disks"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="desktop-cds" />
                    <FieldLabel html_for="desktop-cds" class="font-normal">"CDs, DVDs, and iPods"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="desktop-servers" />
                    <FieldLabel html_for="desktop-servers" class="font-normal">"Connected servers"</FieldLabel>
                </Field>
            </FieldGroup>
        </FieldSet>
    }
}
// </field-multiple-checkboxes>

// <field-multiple-inputs-in-group>
fn field_multiple_inputs_in_group() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs gap-4">
            <Field>
                <FieldLabel html_for="group-first">"First Name"</FieldLabel>
                <Input attr:id="group-first" attr:autocomplete="given-name" attr:placeholder="John" />
            </Field>
            <Field>
                <FieldLabel html_for="group-last">"Last Name"</FieldLabel>
                <Input attr:id="group-last" attr:autocomplete="family-name" attr:placeholder="Doe" />
            </Field>
            <Field>
                <FieldLabel html_for="group-email">"Email"</FieldLabel>
                <Input attr:id="group-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="john@example.com" />
            </Field>
        </FieldGroup>
    }
}
// </field-multiple-inputs-in-group>

// <field-multiple-selects>
fn field_multiple_selects() -> impl IntoView {
    let language = RwSignal::new("en".to_string());
    let currency = RwSignal::new("usd".to_string());
    view! {
        <FieldGroup class="w-full max-w-xs gap-4">
            <Field>
                <FieldLabel html_for="two-language">"Language"</FieldLabel>
                <Select id="two-language" label="Language" class="w-full" value=language on_change=Callback::new(move |next| language.set(next))>
                    <option value="en">"English"</option>
                    <option value="es">"Spanish"</option>
                    <option value="fr">"French"</option>
                </Select>
            </Field>
            <Field>
                <FieldLabel html_for="two-currency">"Currency"</FieldLabel>
                <Select id="two-currency" label="Currency" class="w-full" value=currency on_change=Callback::new(move |next| currency.set(next))>
                    <option value="usd">"USD ($)"</option>
                    <option value="eur">"EUR (€)"</option>
                    <option value="gbp">"GBP (£)"</option>
                </Select>
            </Field>
        </FieldGroup>
    }
}
// </field-multiple-selects>

// <field-multiple-textareas-different-sizes>
fn field_multiple_textareas_different_sizes() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-sm gap-4">
            <Field>
                <FieldLabel html_for="size-note">"Short Note"</FieldLabel>
                <Textarea attr:id="size-note" attr:rows="2" attr:placeholder="Brief note" />
            </Field>
            <Field>
                <FieldLabel html_for="size-comment">"Comment"</FieldLabel>
                <Textarea attr:id="size-comment" attr:rows="4" attr:placeholder="Your comment" />
            </Field>
            <Field>
                <FieldLabel html_for="size-essay">"Essay"</FieldLabel>
                <Textarea attr:id="size-essay" attr:rows="8" attr:placeholder="Write your essay" />
            </Field>
        </FieldGroup>
    }
}
// </field-multiple-textareas-different-sizes>

// <field-nested-fields>
fn field_nested_fields() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-md">
            <FieldLegend>"Shipping Address"</FieldLegend>
            <FieldDescription>"Where should we send your order?"</FieldDescription>
            <FieldGroup class="gap-4">
                <Field>
                    <FieldLabel html_for="ship-street">"Street Address"</FieldLabel>
                    <Input attr:id="ship-street" attr:autocomplete="address-line1" />
                </Field>
                <Field>
                    <FieldLabel html_for="ship-apartment">"Apartment, suite, etc."</FieldLabel>
                    <Input attr:id="ship-apartment" attr:autocomplete="address-line2" />
                </Field>
                <div class="grid grid-cols-2 gap-4">
                    <Field>
                        <FieldLabel html_for="ship-city">"City"</FieldLabel>
                        <Input attr:id="ship-city" attr:autocomplete="address-level2" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="ship-zip">"ZIP Code"</FieldLabel>
                        <Input attr:id="ship-zip" attr:autocomplete="postal-code" />
                    </Field>
                </div>
            </FieldGroup>
        </FieldSet>
    }
}
// </field-nested-fields>

// <field-radio-buttons>
fn field_radio_buttons() -> impl IntoView {
    view! {
        <FieldSet class="w-fit">
            <FieldLegend variant=LegendVariant::Label>"Notification Method"</FieldLegend>
            <RadioGroup default_value="email" label="Notification method">
                {[("method-email", "email", "Email"), ("method-sms", "sms", "SMS"), ("method-push", "push", "Push Notification")]
                    .map(|(id, value, title)| view! {
                        <div class="flex items-center gap-3">
                            <RadioGroupItem id=id value=value />
                            <FieldLabel html_for=id class="font-normal">{title}</FieldLabel>
                        </div>
                    })
                    .collect_view()}
            </RadioGroup>
        </FieldSet>
    }
}
// </field-radio-buttons>

// <field-radio-with-descriptions>
fn field_radio_with_descriptions() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend variant=LegendVariant::Label>"Subscription Plan"</FieldLegend>
            <RadioGroup default_value="monthly" label="Subscription plan">
                {[("plan-monthly", "monthly", "Monthly", "$9.99/month"), ("plan-yearly", "yearly", "Yearly", "$99.99/year"), ("plan-lifetime", "lifetime", "Lifetime", "$299.99")]
                    .map(|(id, value, title, price)| view! {
                        <Field orientation=FieldOrientation::Horizontal>
                            <RadioGroupItem id=id value=value />
                            <FieldContent>
                                <FieldLabel html_for=id>{title}</FieldLabel>
                                <FieldDescription>{price}</FieldDescription>
                            </FieldContent>
                        </Field>
                    })
                    .collect_view()}
            </RadioGroup>
        </FieldSet>
    }
}
// </field-radio-with-descriptions>

// <field-range-slider>
fn field_range_slider() -> impl IntoView {
    let budget: RwSignal<Vec<f64>> = RwSignal::new(vec![200.0, 800.0]);
    view! {
        <Field class="max-w-xs">
            <FieldTitle>"Price Range"</FieldTitle>
            <FieldDescription>{move || budget.with(|budget| format!("Set your budget range (${} - ${})", budget[0], budget[1]))}</FieldDescription>
            <Slider label="Price range" value=budget max=1000.0 step=10.0 />
        </Field>
    }
}
// </field-range-slider>

// <field-responsive-layout>
fn field_responsive_layout() -> impl IntoView {
    view! {
        <FieldGroup class="@container w-full max-w-lg gap-4">
            {[("responsive-display", "Display Name", "name"), ("responsive-username", "Username", "username")]
                .map(|(id, title, kind)| view! {
                    <div class="flex flex-col gap-2 @md:flex-row @md:items-center">
                        <FieldLabel html_for=id class="@md:w-32 @md:shrink-0">{title}</FieldLabel>
                        <Input attr:id=id attr:autocomplete=kind />
                    </div>
                })
                .collect_view()}
        </FieldGroup>
    }
}
// </field-responsive-layout>

// <field-select-in-horizontal-layout>
fn field_select_in_horizontal_layout() -> impl IntoView {
    let theme = RwSignal::new("system".to_string());
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-xs">
            <FieldLabel html_for="row-theme" class="w-20 shrink-0">"Theme"</FieldLabel>
            <Select id="row-theme" label="Theme" class="w-full" value=theme on_change=Callback::new(move |next| theme.set(next))>
                <option value="light">"Light"</option>
                <option value="dark">"Dark"</option>
                <option value="system">"System"</option>
            </Select>
        </Field>
    }
}
// </field-select-in-horizontal-layout>

// <field-select-with-default-value>
fn field_select_with_default_value() -> impl IntoView {
    let status = RwSignal::new("active".to_string());
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="account-status">"Status"</FieldLabel>
            <Select id="account-status" label="Status" class="w-full" value=status on_change=Callback::new(move |next| status.set(next))>
                <option value="active">"Active"</option>
                <option value="pending">"Pending"</option>
                <option value="suspended">"Suspended"</option>
                <option value="inactive">"Inactive"</option>
            </Select>
            <FieldDescription>"Current account status."</FieldDescription>
        </Field>
    }
}
// </field-select-with-default-value>

// <field-select-with-description>
fn field_select_with_description() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="department">"Department"</FieldLabel>
            <Select id="department" label="Department" class="w-full">
                <option value="">"Choose department"</option>
                <option value="engineering">"Engineering"</option>
                <option value="design">"Design"</option>
                <option value="marketing">"Marketing"</option>
                <option value="sales">"Sales"</option>
                <option value="hr">"Human Resources"</option>
            </Select>
            <FieldDescription>"Select your primary area of work."</FieldDescription>
        </Field>
    }
}
// </field-select-with-description>

// <field-select-with-groups>
fn field_select_with_groups() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="timezone">"Timezone"</FieldLabel>
            <Select id="timezone" label="Timezone" class="w-full">
                <option value="">"Select timezone"</option>
                <optgroup label="North America">
                    <option value="est">"Eastern Time"</option>
                    <option value="cst">"Central Time"</option>
                    <option value="pst">"Pacific Time"</option>
                </optgroup>
                <optgroup label="Europe">
                    <option value="gmt">"Greenwich Mean Time"</option>
                    <option value="cet">"Central European Time"</option>
                </optgroup>
            </Select>
            <FieldDescription>"Choose your local timezone."</FieldDescription>
        </Field>
    }
}
// </field-select-with-groups>

// <field-select-with-helper-text-above>
fn field_select_with_helper_text_above() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="priority">"Priority Level"</FieldLabel>
            <FieldDescription>"Higher priority items will be processed first."</FieldDescription>
            <Select id="priority" label="Priority Level" class="w-full">
                <option value="">"Select priority"</option>
                <option value="low">"Low"</option>
                <option value="medium">"Medium"</option>
                <option value="high">"High"</option>
                <option value="urgent">"Urgent"</option>
            </Select>
        </Field>
    }
}
// </field-select-with-helper-text-above>

// <field-simple-checkbox>
fn field_simple_checkbox() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal>
            <Checkbox id="agree-terms" />
            <FieldLabel html_for="agree-terms" class="font-normal">"I agree to the terms and conditions"</FieldLabel>
        </Field>
    }
}
// </field-simple-checkbox>

// <field-simple-input-with-label>
fn field_simple_input_with_label() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="simple-email">"Email"</FieldLabel>
            <Input attr:id="simple-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="you@example.com" />
        </Field>
    }
}
// </field-simple-input-with-label>

// <field-simple-select>
fn field_simple_select() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="simple-country">"Country"</FieldLabel>
            <Select id="simple-country" label="Country" class="w-full">
                <option value="">"Select a country"</option>
                <option value="us">"United States"</option>
                <option value="uk">"United Kingdom"</option>
                <option value="ca">"Canada"</option>
                <option value="au">"Australia"</option>
                <option value="de">"Germany"</option>
            </Select>
        </Field>
    }
}
// </field-simple-select>

// <field-simple-slider>
fn field_simple_slider() -> impl IntoView {
    let volume: RwSignal<Vec<f64>> = RwSignal::new(vec![50.0]);
    view! {
        <Field class="max-w-xs">
            <FieldTitle>"Volume"</FieldTitle>
            <FieldDescription>{move || format!("Current volume: {}%", volume.get()[0])}</FieldDescription>
            <Slider label="Volume" value=volume />
        </Field>
    }
}
// </field-simple-slider>

// <field-simple-switch>
fn field_simple_switch() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="w-fit">
            <FieldLabel html_for="field-airplane">"Airplane Mode"</FieldLabel>
            <Switch id="field-airplane" />
        </Field>
    }
}
// </field-simple-switch>

// <field-simple-textarea>
fn field_simple_textarea() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="simple-message">"Message"</FieldLabel>
            <Textarea attr:id="simple-message" attr:rows="4" attr:placeholder="Type your message here." />
        </Field>
    }
}
// </field-simple-textarea>

// <field-switch-with-description>
fn field_switch_with_description() -> impl IntoView {
    view! {
        <Field orientation=FieldOrientation::Horizontal class="max-w-sm">
            <FieldContent>
                <FieldLabel html_for="mfa">"Multi-factor authentication"</FieldLabel>
                <FieldDescription>"Enable it and we'll email you a one-time code each time you sign in."</FieldDescription>
            </FieldContent>
            <Switch id="mfa" />
        </Field>
    }
}
// </field-switch-with-description>

// <field-textarea-with-character-count>
fn field_textarea_with_character_count() -> impl IntoView {
    let length = RwSignal::new(0);
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="field-bio">"Bio"</FieldLabel>
            <Textarea
                attr:id="field-bio"
                attr:rows="4"
                attr:maxlength="500"
                attr:placeholder="Tell us about yourself"
                attr:aria-describedby="field-bio-count"
                on:input=move |ev| length.set(event_target_value(&ev).chars().count())
            />
            <FieldDescription id="field-bio-count" class="text-end tabular-nums">{move || format!("{}/500", length.get())}</FieldDescription>
        </Field>
    }
}
// </field-textarea-with-character-count>

// <field-textarea-with-description>
fn field_textarea_with_description() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="field-feedback">"Feedback"</FieldLabel>
            <Textarea attr:id="field-feedback" attr:rows="4" attr:placeholder="Your feedback helps us improve" />
            <FieldDescription>"Share your thoughts about our service."</FieldDescription>
        </Field>
    }
}
// </field-textarea-with-description>

// <field-textarea-with-detailed-instructions>
fn field_textarea_with_detailed_instructions() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="issue">"Issue Description"</FieldLabel>
            <FieldDescription>"Include the steps to reproduce the problem. We review every report within 24 hours."</FieldDescription>
            <Textarea attr:id="issue" attr:rows="5" attr:placeholder="1. Go to...
        2. Click on...
        3. See the error" />
        </Field>
    }
}
// </field-textarea-with-detailed-instructions>

// <field-textarea-with-helper-text-above>
fn field_textarea_with_helper_text_above() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="long-description">"Description"</FieldLabel>
            <FieldDescription>"Provide a detailed description. Markdown is supported."</FieldDescription>
            <Textarea attr:id="long-description" attr:rows="6" attr:placeholder="## Overview" />
        </Field>
    }
}
// </field-textarea-with-helper-text-above>

// <field-vertical-layout-default>
fn field_vertical_layout_default() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-xs gap-4">
            <Field>
                <FieldLabel html_for="stack-name">"Name"</FieldLabel>
                <Input attr:id="stack-name" attr:autocomplete="name" />
                <FieldDescription>"This is your public display name."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel html_for="stack-email">"Email"</FieldLabel>
                <Input attr:id="stack-email" attr:r#type="email" attr:autocomplete="email" />
                <FieldDescription>"We'll never share your email."</FieldDescription>
            </Field>
        </FieldGroup>
    }
}
// </field-vertical-layout-default>
