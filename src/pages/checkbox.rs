use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::checkbox::{Checkbox, CheckboxMotion};
use crate::ui::field::*;
use crate::ui::table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "checkbox",
    group: "Selection",
    title: "Checkbox",
    icon: crate::icons::NAV_CHECKBOX,
    summary: "One yes or no per box, for terms, filters and table rows, with a mixed state for a partly selected group.",
    intro: "A checkbox is a small box beside a label that someone ticks to say yes to one thing: accepting the terms, picking a filter, selecting a row in a table. Boxes in a list are independent of each other, and each ticked one goes in with the form when it's submitted. When the change should take effect the moment it's made, such as turning on notifications, use a Switch. When only one option of a few can be picked, use a Radio Group.",
    file: "src/ui/checkbox.rs",
    source: include_str!("../ui/checkbox.rs"),
    depends: &[],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::checkbox::Checkbox;

view! {
    <label class="inline-flex min-h-11 items-center gap-2">
        <Checkbox name="terms" />
        "Accept terms"
    </label>
}"#,
    a11y: "Use a wrapping label or match FieldLabel's `html_for` to the checkbox's `id`. Use `described_by` to associate help or errors with the input and `label` when a visible label will not fit. The native checkbox exposes its checked and mixed states and participates in form submission.",
    keys: &[
        ("Space", "Toggles the checkbox."),
    ],
    demos: &[
        ("animated", "Animated", "The fill grows first. Draw then traces the checkmark, while Pop scales it into view."),
        ("basic", "Basic", "The label toggles an uncontrolled checkbox. A form submits the named value when the box is checked."),
        ("checked_state", "Checked state", "The checkbox and the button update the same Rust signal. Use `default_checked` when the checkbox should manage its own checked state."),
        ("description", "Description", "FieldContent aligns the checkbox with the label above the helper text. The input uses `described_by` to announce the hint."),
        ("disabled", "Disabled", "The field dims its label, and the native disabled checkbox stays unchecked and skips the tab order."),
        ("choice_card", "Choice card", "Click anywhere in the card to toggle notifications. The card gets a selected border and background when checked."),
        ("group", "Group", "A fieldset gives four independent desktop preferences a shared legend and description."),
        ("invalid", "Invalid", "The checkbox starts with an associated error. Accepting the terms clears the error."),
        ("table", "Table", "Select individual members or use the header checkbox to select or clear all four. The header shows a dash for a partial selection."),
        ("rtl", "RTL", "Compare a plain checkbox, a checked field with a description, a disabled field, and a choice card in Arabic or Hebrew."),
    ],
    demo_source: include_str!("checkbox.rs"),
    render,
    api: &[(
        "Checkbox",
        &[
            ("id", "Option<String>", "None", "For a label's `html_for`."),
            ("name", "Option<String>", "None", "Posts the box with a form while it is checked."),
            ("value", "Option<String>", "\"on\"", "What the form sends."),
            ("default_checked", "bool", "false", "Checked at the start, and again after a form reset."),
            ("checked", "Option<Signal<bool>>", "None", "The caller's checked state. Update it in `on_checked_change` to accept a change."),
            ("on_checked_change", "Option<Callback<bool>>", "None", "Receives the checked state requested by the user."),
            ("indeterminate", "MaybeProp<bool>", "false", "A dash instead of a tick, for a partly selected group."),
            ("disabled", "MaybeProp<bool>", "false", "No toggling, faded."),
            ("invalid", "MaybeProp<bool>", "false", "A red border."),
            ("required", "bool", "false", "The form won't submit until it is checked."),
            ("label", "Option<String>", "None", "Its accessible name where no visible label fits."),
            ("labelled_by", "Option<String>", "None", "The id of the visible text to use as the accessible name."),
            ("described_by", "Option<String>", "None", "Space-separated ids of associated help or error text."),
            ("motion", "CheckboxMotion", "None", "Draws the check mark or pops it into view."),
            ("class", "String", "\"\"", "Extra classes for the wrapper."),
        ],
    )],
};

demos!(hero, animated, basic, checked_state, description, disabled, choice_card, group, invalid, table, rtl);

// <hero>
// Include demo: checkbox_choice_component
fn hero() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-sm">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-hero-terms" name="terms" />
                <FieldLabel html_for="checkbox-hero-terms" class="min-h-6">"Accept terms"</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-hero-agreement" default_checked=true described_by="checkbox-hero-agreement-hint" />
                <FieldContent>
                    <FieldLabel html_for="checkbox-hero-agreement">"Include the usage agreement"</FieldLabel>
                    <FieldDescription id="checkbox-hero-agreement-hint">"Attach a copy of the agreement to your confirmation."</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <Checkbox id="checkbox-hero-disabled" disabled=true />
                <FieldLabel html_for="checkbox-hero-disabled">"Send text alerts"</FieldLabel>
            </Field>
            <CheckboxChoice id="checkbox-hero-choice" title="Enable notifications" description="Get an email when someone responds to your request." />
        </FieldGroup>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="terms-basic" name="terms-basic" />
                <FieldLabel html_for="terms-basic" class="min-h-6 pointer-coarse:min-h-11">"Accept terms"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
// </basic>

// <checked_state>
fn checked_state() -> impl IntoView {
    let enabled = RwSignal::new(false);
    view! {
        <FieldGroup class="max-w-xs gap-3">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-controlled-updates" checked=enabled on_checked_change=move |on| enabled.set(on) />
                <FieldLabel html_for="checkbox-controlled-updates" class="min-h-6">"Email me project updates"</FieldLabel>
            </Field>
            <Button variant=Variant::Outline size=Size::Sm class="self-start"
                on:click=move |_| enabled.update(|on| *on = !*on)>
                {move || if enabled.get() { "Turn updates off" } else { "Turn updates on" }}
            </Button>
        </FieldGroup>
    }
}
// </checked_state>

// <description>
fn description() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="terms-desc" name="terms-desc" default_checked=true described_by="terms-desc-hint" />
                <FieldContent>
                    <FieldLabel html_for="terms-desc">"Accept the service terms"</FieldLabel>
                    <FieldDescription id="terms-desc-hint">"You can read the terms again in your account settings."</FieldDescription>
                </FieldContent>
            </Field>
        </FieldGroup>
    }
}
// </description>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <Checkbox id="notifications" name="notifications" disabled=true />
                <FieldLabel html_for="notifications">"Notifications"</FieldLabel>
            </Field>
        </FieldGroup>
    }
}
// </disabled>

// <choice_card>
// Include demo: checkbox_choice_component
fn choice_card() -> impl IntoView {
    view! {
        <div class="w-full min-w-0 max-w-sm">
            <CheckboxChoice id="checkbox-choice" title="Enable notifications" description="Get an email when someone responds to your request." />
        </div>
    }
}
// </choice_card>

// <checkbox_choice_component>
#[component]
fn CheckboxChoice(id: &'static str, title: &'static str, description: &'static str) -> impl IntoView {
    let title_id = format!("{id}-title");
    let description_id = format!("{id}-description");
    view! {
        <label class="flex min-h-11 w-full min-w-0 cursor-pointer items-start gap-2.5 rounded-control border border-border p-3
                      hover:bg-muted/50 has-[:checked]:border-primary/40 has-[:checked]:bg-primary/5 dark:has-[:checked]:bg-primary/10">
            <Checkbox id=id class="mt-0.5" labelled_by=title_id.clone() described_by=description_id.clone() />
            <span class="grid min-w-0 gap-1">
                <span id=title_id class="text-sm leading-5 font-medium">{title}</span>
                <span id=description_id class="text-sm leading-normal text-muted-foreground">{description}</span>
            </span>
        </label>
    }
}
// </checkbox_choice_component>

// <group>
fn group() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs gap-3" attr:aria-describedby="desktop-preferences-hint">
            <FieldLegend variant=LegendVariant::Label>"Desktop items"</FieldLegend>
            <FieldDescription id="desktop-preferences-hint">"Choose what to show on your desktop."</FieldDescription>
            <FieldGroup class="gap-2">
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="hard-disks" name="hard-disks" default_checked=true />
                    <FieldLabel html_for="hard-disks" class="font-normal">"Hard disks"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="external-disks" name="external-disks" default_checked=true />
                    <FieldLabel html_for="external-disks" class="font-normal">"External disks"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="removable-media" name="removable-media" />
                    <FieldLabel html_for="removable-media" class="font-normal">"Removable media"</FieldLabel>
                </Field>
                <Field orientation=FieldOrientation::Horizontal>
                    <Checkbox id="servers" name="servers" />
                    <FieldLabel html_for="servers" class="font-normal">"Connected servers"</FieldLabel>
                </Field>
            </FieldGroup>
        </FieldSet>
    }
}
// </group>

// <invalid>
fn invalid() -> impl IntoView {
    let invalid = RwSignal::new(true);
    view! {
        <FieldGroup class="max-w-xs">
            <Field orientation=FieldOrientation::Horizontal invalid=invalid>
                <Checkbox id="terms-invalid" name="terms-invalid" invalid=invalid required=true
                    described_by="terms-invalid-error" on_checked_change=move |on: bool| invalid.set(!on) />
                <FieldContent>
                    <FieldLabel html_for="terms-invalid">"Accept the terms"</FieldLabel>
                    <Show when=move || invalid.get()>
                        <FieldError id="terms-invalid-error">"Accept the terms to continue."</FieldError>
                    </Show>
                </FieldContent>
            </Field>
        </FieldGroup>
    }
}
// </invalid>

// <rtl>
// Include demo: checkbox_choice_component
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <FieldGroup class="w-full max-w-sm" attr:dir="rtl" attr:lang=lang.code()>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="terms-rtl" name="terms" />
                <FieldLabel html_for="terms-rtl">{lang.text("قبول الشروط", "אישור התנאים")}</FieldLabel>
            </Field>
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="checkbox-rtl-updates" default_checked=true described_by="checkbox-rtl-updates-hint" />
                <FieldContent>
                    <FieldLabel html_for="checkbox-rtl-updates">{lang.text("تلقي تحديثات الطلب", "קבלת עדכונים על ההזמנה")}</FieldLabel>
                    <FieldDescription id="checkbox-rtl-updates-hint">{lang.text("سنخبرك عند تغير حالة الشحنة.", "נעדכן אותך כשמצב המשלוח ישתנה.")}</FieldDescription>
                </FieldContent>
            </Field>
            <Field orientation=FieldOrientation::Horizontal disabled=true>
                <Checkbox id="checkbox-rtl-inherited" disabled=true />
                <FieldLabel html_for="checkbox-rtl-inherited">{lang.text("تنبيهات الفريق إلزامية", "התראות לצוות הן חובה")}</FieldLabel>
            </Field>
            <CheckboxChoice id="checkbox-rtl-reminders"
                title=lang.text("تفعيل التذكيرات", "הפעלת תזכורות")
                description=lang.text("احصل على تنبيه قبل موعد التسليم.", "קבלו התראה לפני מועד המסירה.") />
        </FieldGroup>
    }
}
// </rtl>

// <table>
fn table() -> impl IntoView {
    let rows = [
        ("Avery Chen", "avery@example.com", "Admin"),
        ("Jordan Silva", "jordan@example.com", "Member"),
        ("Priya Mehta", "priya@example.com", "Member"),
        ("Robin Kim", "robin@example.com", "Editor"),
    ];
    let selected = RwSignal::new([true, false, false, false]);
    let all = Signal::derive(move || selected.get().iter().all(|&on| on));
    let some = Signal::derive(move || !all.get() && selected.get().iter().any(|&on| on));
    view! {
        <div class="w-full min-w-0 max-w-xl">
            <Table label="Team members" focusable=true>
                <TableHeader>
                    <TableRow>
                        <TableHead class="w-10" attr:scope="col" attr:aria-label="Selection">
                            <Checkbox
                                name="select-all"
                                label="Select all rows"
                                checked=all
                                indeterminate=some
                                on_checked_change=move |on| selected.update(|values| values.fill(on))
                            />
                        </TableHead>
                        <TableHead attr:scope="col">"Name"</TableHead>
                        <TableHead attr:scope="col">"Email"</TableHead>
                        <TableHead attr:scope="col">"Role"</TableHead>
                    </TableRow>
                </TableHeader>
                <TableBody>
                    {rows
                        .into_iter()
                        .enumerate()
                        .map(|(i, (name, email, role))| {
                            let on = Signal::derive(move || selected.get()[i]);
                            view! {
                                <TableRow attr:data-state=move || on.get().then_some("selected")>
                                    <TableCell>
                                        <Checkbox
                                            name=format!("row-{i}")
                                            label=format!("Select {name}")
                                            checked=on
                                            on_checked_change=move |now: bool| selected.update(|rows| rows[i] = now)
                                        />
                                    </TableCell>
                                    <TableCell class="font-medium">{name}</TableCell>
                                    <TableCell>{email}</TableCell>
                                    <TableCell>{role}</TableCell>
                                </TableRow>
                            }
                        })
                        .collect_view()}
                </TableBody>
            </Table>
        </div>
    }
}
// </table>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <div class="grid gap-4">
            <label class="flex items-center gap-2 text-sm"><Checkbox motion=CheckboxMotion::Draw />"Draw the check mark"</label>
            <label class="flex items-center gap-2 text-sm"><Checkbox motion=CheckboxMotion::Pop />"Pop the check mark"</label>
        </div>
    }
}
// </animated>
