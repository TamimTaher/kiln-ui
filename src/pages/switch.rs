use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::switch::{Switch, SwitchSize};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "switch",
    group: "Selection",
    title: "Switch",
    icon: crate::icons::NAV_SWITCH,
    summary: "An on and off switch for settings that take effect the moment they change, in two sizes, with a label people can click.",
    intro: "A switch turns one setting on or off, and the change applies the moment it's flipped, with no save button under the row. It reads like a light switch, which makes it the control for a settings list: airplane mode, email alerts, sharing across devices. When the choice waits for a form to be submitted, or sits in a list where several can be picked, use a Checkbox. For a button that stays pressed, like bold in a text toolbar, use a Toggle.",
    file: "src/ui/switch.rs",
    source: include_str!("../ui/switch.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::field::*;
use crate::ui::switch::Switch;

view! {
    <Field class="w-fit" orientation=FieldOrientation::Horizontal>
        <Switch id="airplane-mode" />
        <FieldLabel html_for="airplane-mode">"Airplane Mode"</FieldLabel>
    </Field>
}"#,
    a11y: "The switch is a native checkbox with the switch role, so a screen reader announces it as a switch that is on or off, and the form gets its value with no hidden input. Name it with a FieldLabel whose `html_for` matches its `id`, which also makes the words clickable, or with `label` where no visible label fits.",
    keys: &[("Space", "Toggles the switch."), ("Enter", "Toggles the switch.")],
    demos: &[
        ("animated", "Animated", "Hold the switch with the pointer or Enter to stretch the thumb. On release it glides into its new position."),
        ("description", "Description", "A Share across devices setting with a line under its label saying that focus is shared between devices and turns off when you leave the app. The label and description sit in FieldContent on one side of the row and the switch on the other. Add the line when the label alone leaves out a consequence."),
        ("settings_list", "Settings list", "Marketing emails and Security emails as two rows of one bordered list, each with a label, a line of description and its switch, and security emails on to start. Every row is its own Field, and the list draws a rule between them. Reach for it on a notifications or privacy page, where each setting applies as soon as it's flipped."),
        ("choice_card", "Choice card", "Two settings drawn as cards, Share across devices and Enable notifications, each with a title, a description and its switch, with notifications on to start. A FieldLabel wraps each card's Field, so a click anywhere on the card flips its switch, and the card tints while it is on. Use cards when every setting needs a sentence of explanation."),
        ("disabled", "Disabled", "A switch labeled Disabled that can't be flipped. Switch gets `disabled` and its Field gets `disabled`, so both fade and clicks do nothing. Use it when the plan or role can't change the setting, and say why next to it, since off and disabled look alike at a glance."),
        ("invalid", "Invalid", "An Accept terms and conditions switch with a description saying the terms must be accepted to continue. `invalid` on Field and on Switch turns the label red and gives the track a red outline. Use it for a switch that blocks the next step, never for a preference that happens to be off."),
        ("sizes", "Sizes", "Two switches, Small and Default, each beside its label. `size` takes `SwitchSize::Sm` or `SwitchSize::Default`, and leaving it out gives the default. The small one fits a dense settings table or a row of secondary text."),
        ("rtl", "RTL", "Share across devices in Arabic or Hebrew. The label and description sit to the right of the switch, and the thumb slides left when it turns on."),
    ],
    demo_source: include_str!("switch.rs"),
    render,
    api: &[(
        "Switch",
        &[
            ("id", "Option<String>", "None", "For a label's `html_for`."),
            ("name", "Option<String>", "None", "Posts the switch with a form while it is on."),
            ("value", "Option<String>", "\"on\"", "What the form sends."),
            ("default_checked", "bool", "false", "On at the start, and again after a form reset."),
            ("checked", "Option<Signal<bool>>", "None", "Whether it is on, when you keep that."),
            ("on_checked_change", "Option<Callback<bool>>", "None", "Runs with the new state after each flip."),
            ("animated", "bool", "false", "Stretches and glides the thumb."),
            ("size", "SwitchSize", "Default", "`Sm` or `Default`."),
            ("disabled", "MaybeProp<bool>", "false", "No flipping, faded."),
            ("invalid", "MaybeProp<bool>", "false", "A red outline."),
            ("required", "bool", "false", "The form won't submit until it is on."),
            ("label", "Option<String>", "None", "Its accessible name where no visible label fits."),
            ("class", "String", "\"\"", "Extra classes for the wrapper."),
        ],
    )],
};

demos!(hero, animated, description, settings_list, choice_card, disabled, invalid, sizes, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Field class="w-fit" orientation=FieldOrientation::Horizontal>
            <Switch id="airplane-mode" />
            <FieldLabel html_for="airplane-mode">"Airplane Mode"</FieldLabel>
        </Field>
    }
}
// </hero>

// <description>
fn description() -> impl IntoView {
    view! {
        <Field class="max-w-sm" orientation=FieldOrientation::Horizontal>
            <FieldContent>
                <FieldLabel html_for="switch-focus-mode">"Share across devices"</FieldLabel>
                <FieldDescription>
                    "Focus is shared across devices, and turns off when you leave the app."
                </FieldDescription>
            </FieldContent>
            <Switch id="switch-focus-mode" />
        </Field>
    }
}
// </description>

// <settings_list>
fn settings_list() -> impl IntoView {
    view! {
        <div class="flex flex-col divide-y divide-border rounded-[10px] border border-border bg-background">
            <Field class="p-4" orientation=FieldOrientation::Horizontal>
                <FieldContent>
                    <FieldLabel html_for="switch-settings-list-marketing">"Marketing emails"</FieldLabel>
                    <FieldDescription>"Receive emails about new products"</FieldDescription>
                </FieldContent>
                <Switch id="switch-settings-list-marketing" />
            </Field>
            <Field class="p-4" orientation=FieldOrientation::Horizontal>
                <FieldContent>
                    <FieldLabel html_for="switch-settings-list-security">"Security emails"</FieldLabel>
                    <FieldDescription>"Receive emails about account security"</FieldDescription>
                </FieldContent>
                <Switch id="switch-settings-list-security" default_checked=true />
            </Field>
        </div>
    }
}
// </settings_list>

// <choice_card>
fn choice_card() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-sm">
            <FieldLabel html_for="switch-share">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Share across devices"</FieldTitle>
                        <FieldDescription>
                            "Focus is shared across devices, and turns off when you leave the app."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="switch-share" />
                </Field>
            </FieldLabel>
            <FieldLabel html_for="switch-notifications">
                <Field orientation=FieldOrientation::Horizontal>
                    <FieldContent>
                        <FieldTitle>"Enable notifications"</FieldTitle>
                        <FieldDescription>
                            "Receive notifications when focus mode is enabled or disabled."
                        </FieldDescription>
                    </FieldContent>
                    <Switch id="switch-notifications" default_checked=true />
                </Field>
            </FieldLabel>
        </FieldGroup>
    }
}
// </choice_card>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Field class="w-fit" orientation=FieldOrientation::Horizontal disabled=true>
            <Switch id="switch-disabled-unchecked" disabled=true />
            <FieldLabel html_for="switch-disabled-unchecked">"Disabled"</FieldLabel>
        </Field>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <Field class="max-w-sm" orientation=FieldOrientation::Horizontal invalid=true>
            <FieldContent>
                <FieldLabel html_for="switch-terms">"Accept terms and conditions"</FieldLabel>
                <FieldDescription>"You must accept the terms and conditions to continue."</FieldDescription>
            </FieldContent>
            <Switch id="switch-terms" invalid=true />
        </Field>
    }
}
// </invalid>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <FieldGroup class="w-full max-w-[10rem]">
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="switch-size-sm" size=SwitchSize::Sm />
                <FieldLabel html_for="switch-size-sm">"Small"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Switch id="switch-size-default" />
                <FieldLabel html_for="switch-size-default">"Default"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
// </sizes>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <Field class="max-w-sm" orientation=FieldOrientation::Horizontal attr:dir="rtl" attr:lang=lang.code()>
            <FieldContent>
                <FieldLabel html_for="switch-focus-mode-rtl">{lang.text("المشاركة عبر الأجهزة", "שיתוף בין מכשירים")}</FieldLabel>
                <FieldDescription id="switch-focus-mode-rtl-hint">
                    {lang.text("يتم مشاركة التركيز عبر الأجهزة، ويتم إيقاف تشغيله عند مغادرة التطبيق.",
                        "מצב ריכוז משותף בין המכשירים ומתבטל ביציאה מהיישום.")}
                </FieldDescription>
            </FieldContent>
            <Switch id="switch-focus-mode-rtl" described_by="switch-focus-mode-rtl-hint" />
        </Field>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <div class="grid gap-4">
            <label class="flex items-center gap-3 text-sm"><Switch animated=true />"Delivery updates"</label>
            <label class="flex items-center gap-3 text-sm"><Switch animated=true size=SwitchSize::Sm />"Compact switch"</label>
        </div>
    }
}
// </animated>
