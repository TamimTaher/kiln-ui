use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "radio-group",
    group: "Selection",
    title: "Radio Group",
    icon: crate::icons::NAV_RADIO,
    summary: "Radio buttons where every option stays on screen, picking one clears the others, and the arrow keys move the choice.",
    intro: "A radio group shows every option at once and lets people pick exactly one, and picking another clears the first. It suits a short list where seeing the choices side by side helps the decision, such as a shipping speed, a billing period or a layout density. For a long list, a Select takes less room. When more than one option can be on at the same time, use a Checkbox for each.",
    file: "src/ui/radio_group.rs",
    source: include_str!("../ui/radio_group.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::field::*;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};

view! {
    <RadioGroup class="w-fit" default_value="comfortable">
        <Field orientation=FieldOrientation::Horizontal>
            <RadioGroupItem id="r1" value="default" />
            <FieldLabel html_for="r1">"Default"</FieldLabel>
        </Field>
        <Field orientation=FieldOrientation::Horizontal>
            <RadioGroupItem id="r2" value="comfortable" />
            <FieldLabel html_for="r2">"Comfortable"</FieldLabel>
        </Field>
    </RadioGroup>
}"#,
    a11y: "RadioGroup has the radiogroup role, and each RadioGroupItem is a native radio button sharing the group's `name`, so only the picked option is in the tab order and the browser moves the choice with the arrow keys. Each option needs a name, from a FieldLabel whose `html_for` matches its `id`, and the group needs one too, from a FieldSet and FieldLegend around it or `label` on it.",
    keys: &[
        ("Tab", "Moves focus to the checked radio, or the first one when none is checked."),
        ("Space", "When focus is on an unchecked radio, checks it."),
        ("Arrow Down", "Moves focus to the next radio and checks it."),
        ("Arrow Right", "Moves focus to the next radio and checks it."),
        ("Arrow Up", "Moves focus to the previous radio and checks it."),
        ("Arrow Left", "Moves focus to the previous radio and checks it."),
    ],
    demos: &[
        ("animated", "Animated", "The fill grows and the selected dot pops into place. Use the arrow keys or click a choice."),
        ("description", "Description", "Three density settings, Default, Comfortable and Compact, each with a short line under its name that says what it changes, and Comfortable picked to start. Each radio sits in a horizontal Field, with its name and that line stacked in a FieldContent beside it."),
        ("choice_card", "Choice card", "Three plans, Plus, Pro and Enterprise, drawn as cards with a title, a line on who each is for, and the radio at the end of the row. A FieldLabel wraps each card's Field, so a click anywhere on the card picks that plan, and the picked card tints. Use cards when each option is a decision of its own, like a pricing tier."),
        ("fieldset", "Fieldset", "A Subscription Plan question with three answers, monthly at $9.99, yearly at $99.99 and lifetime at $299.99, and a note that the longer plans cost less. FieldSet and FieldLegend render a real fieldset and legend, so a screen reader names the group as focus enters it."),
        ("horizontal", "Horizontal", "Three short options, Option 1 to Option 3, side by side in one row that wraps when the space runs out. Flex classes on RadioGroup replace its one-column grid, and nothing else changes. Use a row for two to four one-word answers, such as a billing period."),
        ("disabled", "Disabled", "Three options where the first, labeled Disabled, can't be picked, and Option 2 is selected to start. That item gets `disabled`, which fades its circle, and `disabled` on its Field fades its label. Disable one option when it exists but isn't available right now, such as a sold-out size."),
        ("invalid", "Invalid", "Notification preferences, Email only, SMS only or both, drawn in their error state under a legend and a description. `invalid` on each RadioGroupItem draws the circles red, and `invalid` on each Field turns the labels red. Show it after a failed submit, together with a message that says what has to change."),
        ("rtl", "RTL", "Choose a display density from three described options in Arabic or Hebrew. Controls start on the right beside their labels."),
    ],
    demo_source: include_str!("radio_group.rs"),
    render,
    api: &[
        (
            "RadioGroup",
            &[
                ("name", "Option<String>", "auto", "The form field name the radios share."),
                ("default_value", "Option<String>", "None", "The value picked at the start."),
                ("value", "Option<Signal<String>>", "None", "The picked value, when you keep it."),
                ("on_value_change", "Option<Callback<String>>", "None", "Runs with the newly picked value."),
                ("disabled", "MaybeProp<bool>", "false", "Disables every option."),
                ("label", "Option<String>", "None", "Names the group."),
                ("animated", "bool", "false", "Pops the selection indicator and scales the pressed radio."),
                ("class", "String", "\"\"", "Extra classes; flex classes make a row."),
            ],
        ),
        (
            "RadioGroupItem",
            &[
                ("value", "String", "", "What the form sends while it is picked."),
                ("id", "Option<String>", "None", "For a label's `html_for`."),
                ("disabled", "MaybeProp<bool>", "false", "This option can't be picked."),
                ("invalid", "MaybeProp<bool>", "false", "A red circle."),
                ("required", "bool", "false", "The form won't submit until one is picked."),
                ("label", "Option<String>", "None", "Its accessible name where no visible label fits."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
    ],
};

demos!(hero, animated, description, choice_card, fieldset, horizontal, disabled, invalid, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <RadioGroup class="w-fit" default_value="comfortable">
            <div class="flex items-center gap-3">
                <RadioGroupItem id="r1" value="default" />
                <FieldLabel html_for="r1">"Default"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="r2" value="comfortable" />
                <FieldLabel html_for="r2">"Comfortable"</FieldLabel>
            </div>
            <div class="flex items-center gap-3">
                <RadioGroupItem id="r3" value="compact" />
                <FieldLabel html_for="r3">"Compact"</FieldLabel>
            </div>
        </RadioGroup>
    }
}
// </hero>

// <description>
fn description() -> impl IntoView {
    view! {
        <RadioGroup class="w-fit" default_value="comfortable">
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="desc-r1" value="default" />
                <FieldContent>
                    <FieldLabel html_for="desc-r1">"Default"</FieldLabel>
                    <FieldDescription>"Standard spacing for most use cases."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="desc-r2" value="comfortable" />
                <FieldContent>
                    <FieldLabel html_for="desc-r2">"Comfortable"</FieldLabel>
                    <FieldDescription>"More space between elements."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="desc-r3" value="compact" />
                <FieldContent>
                    <FieldLabel html_for="desc-r3">"Compact"</FieldLabel>
                    <FieldDescription>"Minimal spacing for dense layouts."</FieldDescription>
                </FieldContent>
            </Field>
        </RadioGroup>
    }
}
// </description>

// <choice_card>
fn choice_card() -> impl IntoView {
    let plans = [
        ("plus-plan", "plus", "Plus", "For individuals and small teams."),
        ("pro-plan", "pro", "Pro", "For growing businesses."),
        ("enterprise-plan", "enterprise", "Enterprise", "For large teams and enterprises."),
    ];
    view! {
        <RadioGroup class="max-w-sm" default_value="plus">
            {plans
                .into_iter()
                .map(|(id, value, title, line)| {
                    view! {
                        <FieldLabel html_for=id>
                            <Field orientation=FieldOrientation::Horizontal>
                                <FieldContent>
                                    <FieldTitle>{title}</FieldTitle>
                                    <FieldDescription>{line}</FieldDescription>
                                </FieldContent>
                                <RadioGroupItem id=id value=value />
                            </Field>
                        </FieldLabel>
                    }
                })
                .collect_view()}
        </RadioGroup>
    }
}
// </choice_card>

// <fieldset>
fn fieldset() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend variant=LegendVariant::Label>"Subscription Plan"</FieldLegend>
            <FieldDescription>"Yearly and lifetime plans offer significant savings."</FieldDescription>
            <RadioGroup default_value="monthly">
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem id="plan-monthly" value="monthly" />
                    <FieldLabel html_for="plan-monthly" class="font-normal">"Monthly ($9.99/month)"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem id="plan-yearly" value="yearly" />
                    <FieldLabel html_for="plan-yearly" class="font-normal">"Yearly ($99.99/year)"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <RadioGroupItem id="plan-lifetime" value="lifetime" />
                    <FieldLabel html_for="plan-lifetime" class="font-normal">"Lifetime ($299.99)"</FieldLabel>
                </Field>
            </RadioGroup>
        </FieldSet>
    }
}
// </fieldset>

// <horizontal>
fn horizontal() -> impl IntoView {
    view! {
        <RadioGroup class="flex w-fit flex-row flex-wrap gap-4" default_value="option-1">
            <Field class="w-fit" orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="horizontal-option-1" value="option-1" />
                <FieldLabel html_for="horizontal-option-1">"Option 1"</FieldLabel>
            </Field>
            <Field class="w-fit" orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="horizontal-option-2" value="option-2" />
                <FieldLabel html_for="horizontal-option-2">"Option 2"</FieldLabel>
            </Field>
            <Field class="w-fit" orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="horizontal-option-3" value="option-3" />
                <FieldLabel html_for="horizontal-option-3">"Option 3"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
// </horizontal>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <RadioGroup class="w-fit" default_value="option2">
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <RadioGroupItem id="disabled-1" value="option1" disabled=true />
                <FieldLabel html_for="disabled-1" class="font-normal">"Disabled"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="disabled-2" value="option2" />
                <FieldLabel html_for="disabled-2" class="font-normal">"Option 2"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <RadioGroupItem id="disabled-3" value="option3" />
                <FieldLabel html_for="disabled-3" class="font-normal">"Option 3"</FieldLabel>
            </Field>
        </RadioGroup>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    let options = [("invalid-email", "email", "Email only"), ("invalid-sms", "sms", "SMS only"), ("invalid-both", "both", "Both Email & SMS")];
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend variant=LegendVariant::Label>"Notification Preferences"</FieldLegend>
            <FieldDescription>"Choose how you want to receive notifications."</FieldDescription>
            <RadioGroup default_value="email">
                {options
                    .into_iter()
                    .map(|(id, value, text)| {
                        view! {
                            <Field orientation=FieldOrientation::Horizontal invalid=true>
                                <RadioGroupItem id=id value=value invalid=true />
                                <FieldLabel html_for=id class="font-normal">{text}</FieldLabel>
                            </Field>
                        }
                    })
                    .collect_view()}
            </RadioGroup>
        </FieldSet>
    }
}
// </invalid>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <RadioGroup class="w-fit" default_value="comfortable" label=lang.text("كثافة العرض", "צפיפות תצוגה")
            attr:dir="rtl" attr:lang=lang.code()>
            <Field orientation=FieldOrientation::Horizontal attr:aria-describedby="r1-rtl-hint">
                <RadioGroupItem id="r1-rtl" value="default" />
                <FieldContent>
                    <FieldLabel html_for="r1-rtl">{lang.text("افتراضي", "ברירת מחדל")}</FieldLabel>
                    <FieldDescription id="r1-rtl-hint">
                        {lang.text("تباعد قياسي لمعظم حالات الاستخدام.", "ריווח רגיל שמתאים לרוב השימושים.")}
                    </FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:aria-describedby="r2-rtl-hint">
                <RadioGroupItem id="r2-rtl" value="comfortable" />
                <FieldContent>
                    <FieldLabel html_for="r2-rtl">{lang.text("مريح", "מרווח")}</FieldLabel>
                    <FieldDescription id="r2-rtl-hint">{lang.text("مساحة أكبر بين العناصر.", "יותר מקום בין הפריטים.")}</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal attr:aria-describedby="r3-rtl-hint">
                <RadioGroupItem id="r3-rtl" value="compact" />
                <FieldContent>
                    <FieldLabel html_for="r3-rtl">{lang.text("مضغوط", "צפוף")}</FieldLabel>
                    <FieldDescription id="r3-rtl-hint">{lang.text("تباعد أدنى للتخطيطات الكثيفة.", "ריווח קטן לתצוגה צפופה.")}</FieldDescription>
                </FieldContent>
            </Field>
        </RadioGroup>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <RadioGroup animated=true label="Delivery speed" default_value="standard" class="w-fit">
            <label class="flex items-center gap-2 text-sm"><RadioGroupItem value="standard" />"Standard"</label>
            <label class="flex items-center gap-2 text-sm"><RadioGroupItem value="express" />"Express"</label>
        </RadioGroup>
    }
}
// </animated>
