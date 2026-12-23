use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::field::*;
use crate::ui::input::*;
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::select::*;
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use crate::ui::textarea::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "field",
    group: "Inputs",
    title: "Field",
    icon: crate::icons::NAV_FIELD,
    summary: "Form field layout: a label, the control, a hint and an error message, stacked or side by side, plus fieldsets and groups.",
    intro: "Field lays out a form control with its label, help text and validation messages. FieldGroup spaces related fields, and FieldSet groups them under a native legend. Use the same layout with inputs, selects, switches, checkboxes, radio groups and sliders.",
    file: "src/ui/field.rs",
    source: include_str!("../ui/field.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::field::{Field, FieldDescription, FieldLabel};
use crate::ui::input::Input;

view! {
    <Field>
        <FieldLabel html_for="name">"Name"</FieldLabel>
        <Input attr:id="name" attr:placeholder="Evil Rabbit" />
        <FieldDescription>"This is your public display name."</FieldDescription>
    </Field>
}"#,
    a11y: "Field is a `div` with `role=\"group\"` and adds no keys, so the control inside keeps its usual keyboard. `FieldLabel` is a native `<label>`: point it at the control with `html_for` and the control's id. Tie a description or error to the control with `attr:aria-describedby` so it's read with it. `invalid` on Field only restyles the label; put `aria-invalid` on the control too. `FieldError` is a polite live region, so an error that appears is read out. `FieldSet` renders a `<fieldset>`, and a screen reader announces its `FieldLegend` as people move into the group.",
    keys: &[("(none)", "Field adds no keys. Each control keeps its own.")],
    demos: &[
        ("input", "Input", "Username and password fields with help placed below and above the inputs."),
        ("invalid", "Invalid", "Edit the address to see its validation messages update. FieldError accepts one message or a list."),
        ("textarea", "Textarea", "A four-row feedback field with a visible label and persistent help."),
        ("select", "Select", "A department picker with a placeholder and descriptive help."),
        ("slider", "Slider", "A two-thumb slider with a live readout for the selected price range."),
        ("fieldset", "Fieldset", "Street address, city, and postal code grouped under an address legend."),
        ("checkbox", "Checkbox", "Four desktop preferences and a sync setting with a longer description."),
        ("radio", "Radio", "Monthly, yearly, and lifetime subscription plans, grouped under one legend."),
        ("switch", "Switch", "A simple switch and a described setting with a live preview."),
        ("choice_card", "Choice card", "Choose a compute environment by clicking either card or moving between its radio buttons."),
        ("group", "Group", "Two groups of notification preferences with a divider between them and a disabled setting."),
        ("responsive", "Responsive", "The label and description stack above the input in a narrow group, and sit beside it when the group has room."),
        ("rtl", "RTL", "An Arabic or Hebrew payment form with grouped fields, expiry pickers, a billing checkbox, and optional comments."),
    ],
    demo_source: include_str!("field.rs"),
    render,
    api: &[
        (
            "Field",
            &[
                ("orientation", "FieldOrientation", "Vertical", "`Vertical`, `Horizontal` or `Responsive`."),
                ("invalid", "MaybeProp<bool>", "false", "Destructive label. Also set `aria-invalid` on the control."),
                ("disabled", "MaybeProp<bool>", "false", "Fades the label and hint. Also disable the control."),
                ("class", "String", "\"\"", "Extra classes, such as a width."),
            ],
        ),
        ("FieldLabel", &[("html_for", "Option<String>", "None", "The id of the control it names.")]),
        ("FieldDescription", &[("id", "Option<String>", "None", "For the control's `aria-describedby`.")]),
        ("FieldError", &[
            ("id", "Option<String>", "None", "For the control's `aria-describedby`."),
            ("errors", "MaybeProp<Vec<String>>", "None", "Validation messages. Multiple distinct messages appear in a list."),
            ("class", "String", "\"\"", "Extra classes."),
            ("children", "Option<Children>", "None", "Custom error content."),
        ]),
        ("FieldGroup", &[("class", "String", "\"\"", "Stacks fields; a container for responsive fields.")]),
        ("FieldSet", &[("class", "String", "\"\"", "A native `<fieldset>`.")]),
        ("FieldLegend", &[("variant", "LegendVariant", "Legend", "`Legend` for a heading, `Label` for a question."), ("class", "String", "\"\"", "Extra classes.")]),
        ("FieldSeparator", &[("children", "Option<Children>", "None", "Optional text in the middle of the line."), ("class", "String", "\"\"", "Extra classes.")]),
        ("FieldContent / FieldTitle", &[("children", "Children", "required", "A label and hint beside a control; a card title."), ("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(
    hero, input, invalid, textarea, select, slider, fieldset, checkbox, radio, switch, choice_card, group,
    responsive, rtl,
);

// <switch>
fn switch() -> impl IntoView {
    let alerts = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <Field orientation=FieldOrientation::Horizontal class="w-fit">
                <FieldLabel html_for="field-mfa">"Multi-factor authentication"</FieldLabel>
                <Switch id="field-mfa" />
            </Field>
            <Field orientation=FieldOrientation::Horizontal class="rounded-lg border p-4">
                <FieldContent>
                    <FieldLabel html_for="field-stock-alerts">"Stock alerts"</FieldLabel>
                    <FieldDescription id="field-stock-alerts-hint">"Send an email when an item needs reordering."</FieldDescription>
                </FieldContent>
                <Switch id="field-stock-alerts" checked=alerts on_checked_change=move |on| alerts.set(on)
                    described_by="field-stock-alerts-hint" />
            </Field>
            <p class="text-sm text-muted-foreground" role="status">{move || if alerts.get() { "Stock alerts on" } else { "Stock alerts off" }}</p>
        </div>
    }
}
// </switch>

// <hero>
// Include demo: payment_form
fn hero() -> impl IntoView {
    payment_form(None, "en")
}
// </hero>

// <input>
fn input() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <Field>
                <FieldLabel html_for="field-username">"Username"</FieldLabel>
                <Input attr:id="field-username" attr:placeholder="Max Leiter" attr:aria-describedby="field-username-hint" />
                <FieldDescription id="field-username-hint">"Choose a unique username for your account."</FieldDescription>
            </Field>
            <Field>
                <FieldLabel html_for="field-password">"Password"</FieldLabel>
                <FieldDescription id="field-password-hint">"Must be at least 8 characters long."</FieldDescription>
                <Input attr:id="field-password" attr:r#type="password" attr:placeholder="••••••••"
                    attr:aria-describedby="field-password-hint" />
            </Field>
        </FieldGroup>
    }
}
// </input>

// <invalid>
fn invalid() -> impl IntoView {
    let email = RwSignal::new("jordan@example".to_owned());
    let errors = Signal::derive(move || {
        email.with(|value| {
            let (name, domain) = value.split_once('@').unwrap_or(("", ""));
            [
                name.trim().is_empty().then_some("Enter a name before the @ sign."),
                (!domain.split_once('.').is_some_and(|(name, suffix)| !name.is_empty() && !suffix.is_empty()))
                    .then_some("Use a complete domain, such as example.com."),
            ].into_iter().flatten().map(str::to_owned).collect::<Vec<_>>()
        })
    });
    let invalid = Signal::derive(move || !errors.with(Vec::is_empty));
    view! {
        <Field class="max-w-xs" invalid=invalid>
            <FieldLabel html_for="field-email">"Email"</FieldLabel>
            <Input
                attr:id="field-email"
                attr:r#type="email"
                prop:value=email
                attr:aria-invalid=move || invalid.get().to_string()
                attr:aria-describedby="field-email-error"
                on:input=move |event| email.set(event_target_value(&event))
            />
            <FieldError id="field-email-error" errors=errors />
        </Field>
    }
}
// </invalid>

// <textarea>
fn textarea() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="field-feedback">"Feedback"</FieldLabel>
            <Textarea attr:id="field-feedback" attr:rows="4" attr:placeholder="Your feedback helps us improve..."
                attr:aria-describedby="field-feedback-hint" />
            <FieldDescription id="field-feedback-hint">"Share your thoughts about our service."</FieldDescription>
        </Field>
    }
}
// </textarea>

// <select>
fn select() -> impl IntoView {
    view! {
        <Field class="max-w-xs">
            <FieldLabel html_for="field-department">"Department"</FieldLabel>
            <Select label="Department" class="w-full" id="field-department" described_by="field-department-hint">
                <option value="" disabled=true selected=true>
                    "Choose department"
                </option>
                <option value="engineering">"Engineering"</option>
                <option value="design">"Design"</option>
                <option value="marketing">"Marketing"</option>
                <option value="sales">"Sales"</option>
                <option value="support">"Customer Support"</option>
                <option value="hr">"Human Resources"</option>
                <option value="finance">"Finance"</option>
                <option value="operations">"Operations"</option>
            </Select>
            <FieldDescription id="field-department-hint">"Select your department or area of work."</FieldDescription>
        </Field>
    }
}
// </select>

// <slider>
fn slider() -> impl IntoView {
    let price = RwSignal::new(vec![200.0, 800.0]);
    view! {
        <Field class="max-w-xs">
            <FieldTitle>"Price range"</FieldTitle>
            <FieldDescription id="field-price-hint">
                "Set your budget range "
                <output class="font-medium tabular-nums">{move || price.with(|range| format!("(${}–${}).", range[0], range[1]))}</output>
            </FieldDescription>
            <Slider value=price min=0.0 max=1000.0 step=10.0 label="Price range"
                attr:aria-describedby="field-price-hint" class="mt-2 w-full" />
        </Field>
    }
}
// </slider>

// <fieldset>
fn fieldset() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend>"Address information"</FieldLegend>
            <FieldDescription>"We need your address to deliver your order."</FieldDescription>
            <FieldGroup>
                <Field>
                    <FieldLabel html_for="field-street">"Street address"</FieldLabel>
                    <Input attr:id="field-street" attr:placeholder="123 Main St" />
                </Field>
                <div class="grid grid-cols-2 gap-3">
                    <Field>
                        <FieldLabel html_for="field-city">"City"</FieldLabel>
                        <Input attr:id="field-city" attr:placeholder="New York" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="field-postal">"Postal code"</FieldLabel>
                        <Input attr:id="field-postal" attr:placeholder="90502" />
                    </Field>
                </div>
            </FieldGroup>
        </FieldSet>
    }
}
// </fieldset>

// <checkbox>
fn checkbox() -> impl IntoView {
    let preferences = [
        ("field-hard-disks", "Hard disks"),
        ("field-external-disks", "External disks"),
        ("field-removable-media", "Removable media"),
        ("field-connected-servers", "Connected servers"),
    ];
    view! {
        <FieldGroup class="max-w-xs">
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Show these items on the desktop"</FieldLegend>
                <FieldGroup class="gap-3">
                    {preferences.map(|(id, name)| view! {
                        <Field orientation=FieldOrientation::Horizontal>
                            <Checkbox id=id />
                            <FieldLabel html_for=id class="font-normal">{name}</FieldLabel>
                        </Field>
                    }).collect_view()}
                </FieldGroup>
            </FieldSet>
            <FieldSeparator />
            <Field orientation=FieldOrientation::Horizontal>
                <Checkbox id="field-sync-folders" described_by="field-sync-hint" default_checked=true />
                <FieldContent>
                    <FieldLabel html_for="field-sync-folders">"Sync Desktop and Documents"</FieldLabel>
                    <FieldDescription id="field-sync-hint">"Keep these folders available on your other devices."</FieldDescription>
                </FieldContent>
            </Field>
        </FieldGroup>
    }
}
// </checkbox>

// <radio>
fn radio() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend variant=LegendVariant::Label>"Subscription plan"</FieldLegend>
            <FieldDescription id="field-plan-hint">"Yearly and lifetime plans offer savings."</FieldDescription>
            <RadioGroup label="Subscription plan" default_value="monthly" attr:aria-describedby="field-plan-hint">
                {[
                    ("field-monthly", "monthly", "Monthly ($9.99/month)"),
                    ("field-yearly", "yearly", "Yearly ($99.99/year)"),
                    ("field-lifetime", "lifetime", "Lifetime ($299.99)"),
                ].map(|(id, value, label)| view! {
                    <Field orientation=FieldOrientation::Horizontal>
                        <RadioGroupItem id=id value=value />
                        <FieldLabel html_for=id class="font-normal">{label}</FieldLabel>
                    </Field>
                }).collect_view()}
            </RadioGroup>
        </FieldSet>
    }
}
// </radio>

// <choice_card>
fn choice_card() -> impl IntoView {
    view! {
        <FieldSet class="w-full max-w-xs">
            <FieldLegend variant=LegendVariant::Label>"Compute environment"</FieldLegend>
            <FieldDescription>"Choose where to run your workload."</FieldDescription>
            <RadioGroup default_value="kubernetes" label="Compute environment">
                {[
                    ("field-card-k8s", "kubernetes", "Kubernetes", "Run GPU workloads on a Kubernetes cluster."),
                    ("field-card-vm", "vm", "Virtual Machine", "Run a workload on a dedicated virtual machine."),
                ].map(|(id, value, title, description)| {
                    let title_id = format!("{id}-title");
                    let description_id = format!("{id}-description");
                    let labelled_by = title_id.clone();
                    let described_by = description_id.clone();
                    view! {
                        <FieldLabel html_for=id>
                            <Field orientation=FieldOrientation::Horizontal>
                                <FieldContent>
                                    <FieldTitle attr:id=title_id>{title}</FieldTitle>
                                    <FieldDescription id=description_id>{description}</FieldDescription>
                                </FieldContent>
                                <RadioGroupItem id=id value=value
                                    labelled_by=labelled_by described_by=described_by />
                            </Field>
                        </FieldLabel>
                    }
                }).collect_view()}
            </RadioGroup>
        </FieldSet>
    }
}
// </choice_card>

// <group>
fn group() -> impl IntoView {
    view! {
        <FieldGroup class="max-w-xs">
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Responses"</FieldLegend>
                <FieldDescription>"Get notified when a response is ready."</FieldDescription>
                <Field orientation=FieldOrientation::Horizontal disabled=true>
                    <Checkbox id="field-response-push" disabled=true default_checked=true />
                    <FieldLabel html_for="field-response-push" class="font-normal">"Push notifications"</FieldLabel>
                </Field>
            </FieldSet>
            <FieldSeparator />
            <FieldSet>
                <FieldLegend variant=LegendVariant::Label>"Tasks"</FieldLegend>
                <FieldDescription>"Get notified when your tasks are updated."</FieldDescription>
                <FieldGroup class="gap-3">
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="field-task-push" />
                        <FieldLabel html_for="field-task-push" class="font-normal">"Push notifications"</FieldLabel>
                    </Field>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="field-task-email" />
                        <FieldLabel html_for="field-task-email" class="font-normal">"Email notifications"</FieldLabel>
                    </Field>
                </FieldGroup>
            </FieldSet>
        </FieldGroup>
    }
}
// </group>

// <responsive>
fn responsive() -> impl IntoView {
    let feedback = RwSignal::new("");
    view! {
        <form aria-labelledby="field-responsive-title" class="w-full max-w-lg"
            on:submit=move |event: leptos::ev::SubmitEvent| {
                event.prevent_default();
                feedback.set("Profile preview submitted.");
            }
            on:reset=move |_| feedback.set("")>
            <FieldSet>
                <FieldLegend attr:id="field-responsive-title">"Profile"</FieldLegend>
                <FieldDescription>"Fill in your profile information."</FieldDescription>
                <FieldGroup>
                    <Field orientation=FieldOrientation::Responsive>
                        <FieldContent>
                            <FieldLabel html_for="field-responsive-name">"Name"</FieldLabel>
                            <FieldDescription id="field-responsive-hint">"Shown on your public profile."</FieldDescription>
                        </FieldContent>
                        <Input attr:id="field-responsive-name" attr:name="name" attr:required=true
                            attr:aria-describedby="field-responsive-hint" attr:placeholder="Evil Rabbit" />
                    </Field>
                    <Field orientation=FieldOrientation::Responsive>
                        <Button attr:r#type="submit">"Submit"</Button>
                        <Button variant=Variant::Outline attr:r#type="reset">"Cancel"</Button>
                    </Field>
                    <p role="status" class="text-sm text-muted-foreground empty:hidden">{feedback}</p>
                </FieldGroup>
            </FieldSet>
        </form>
    }
}
// </responsive>

// <rtl>
// Include demo: payment_form
fn rtl() -> impl IntoView {
    payment_form(Some(RtlLanguage::current()), "rtl")
}
// </rtl>

// <payment_form>
fn payment_form(language: Option<RtlLanguage>, example: &str) -> impl IntoView {
    let t = move |en, ar, he| language.map_or(en, |lang| lang.text(ar, he));
    let heading = t("Payment method", "طريقة الدفع", "אמצעי תשלום");
    let billing = t("Billing address", "عنوان الفوترة", "כתובת לחיוב");
    let month = t("Month", "الشهر", "חודש");
    let year = t("Year", "السنة", "שנה");
    let id = |part: &str| format!("field-{example}-{part}");
    let form_name = id("payment");
    let heading_id = form_name.clone();
    let name_id = id("name");
    let card_id = id("card");
    let hint_id = id("card-hint");
    let card_hint_id = hint_id.clone();
    let month_id = id("month");
    let year_id = id("year");
    let security_id = id("security");
    let same_billing_id = id("same-billing");
    let billing_id = StoredValue::new(id("billing"));
    let comments_id = id("comments");
    let feedback = RwSignal::new("");
    let same_billing = RwSignal::new(true);
    view! {
        <form dir=if language.is_some() { "rtl" } else { "ltr" }
            lang=language.map_or("en", RtlLanguage::code)
            aria-labelledby=form_name autocomplete="off" class="w-full max-w-md"
            on:submit=move |event: leptos::ev::SubmitEvent| {
                event.prevent_default();
                feedback.set(t("Payment preview submitted.", "تمت معاينة نموذج الدفع.", "טופס התשלום הוצג בתצוגה מקדימה."));
            }
            on:reset=move |_| {
                feedback.set("");
                same_billing.set(true);
            }>
            <FieldGroup>
                <FieldSet>
                    <FieldLegend attr:id=heading_id>{heading}</FieldLegend>
                    <FieldDescription>{t("Use sample details for this preview.", "استخدم بيانات تجريبية في هذا المثال.", "השתמשו בפרטי דוגמה בטופס זה.")}</FieldDescription>
                    <FieldGroup>
                        <Field>
                            <FieldLabel html_for=name_id.clone()>{t("Name on card", "الاسم على البطاقة", "שם בעל הכרטיס")}</FieldLabel>
                            <Input attr:id=name_id attr:dir="auto" attr:required=true
                                attr:placeholder=t("Riley Chen", "مريم حسن", "נועה כהן") />
                        </Field>
                        <Field>
                            <FieldLabel html_for=card_id.clone()>{t("Card number", "رقم البطاقة", "מספר הכרטיס")}</FieldLabel>
                            <Input attr:id=card_id attr:dir="ltr" attr:inputmode="numeric" attr:required=true
                                attr:placeholder="0000 0000 0000 0000" attr:pattern="[0-9٠-٩۰-۹]{4} ?[0-9٠-٩۰-۹]{4} ?[0-9٠-٩۰-۹]{4} ?[0-9٠-٩۰-۹]{4}"
                                attr:aria-describedby=hint_id />
                            <FieldDescription id=card_hint_id>
                                {t("Enter 16 sample digits.", "أدخل 16 رقمًا في حقل المعاينة.", "הזינו 16 ספרות בשדה ההדגמה.")}
                            </FieldDescription>
                        </Field>
                        <div class="grid grid-cols-2 gap-3 @xs/field-group:grid-cols-3">
                            <Field>
                                <FieldLabel html_for=month_id.clone()>{month}</FieldLabel>
                                <Select id=month_id label=month picker=SelectPicker::Edge class="w-full" required=true>
                                    <option value="" disabled=true selected=true>"MM"</option>
                                    {(1..=12).map(|month| {
                                        let month = format!("{month:02}");
                                        let label = month.clone();
                                        view! { <option value=month>{label}</option> }
                                    }).collect_view()}
                                </Select>
                            </Field>
                            <Field>
                                <FieldLabel html_for=year_id.clone()>{year}</FieldLabel>
                                <Select id=year_id label=year picker=SelectPicker::Edge class="w-full" required=true>
                                    <option value="" disabled=true selected=true>"YYYY"</option>
                                    {(2026..=2036).map(|year| {
                                        let year = year.to_string();
                                        let label = year.clone();
                                        view! { <option value=year>{label}</option> }
                                    }).collect_view()}
                                </Select>
                            </Field>
                            <Field class="col-span-2 @xs/field-group:col-span-1">
                                <FieldLabel html_for=security_id.clone()>{t("Security code", "رمز الأمان", "קוד אבטחה")}</FieldLabel>
                                <Input attr:id=security_id attr:inputmode="numeric" attr:dir="ltr"
                                    attr:placeholder="000" attr:pattern="[0-9٠-٩۰-۹]{3,4}" attr:maxlength="4" attr:required=true />
                            </Field>
                        </div>
                    </FieldGroup>
                </FieldSet>
                <FieldSeparator />
                <FieldSet>
                    <FieldLegend>{billing}</FieldLegend>
                    <FieldDescription>{t("The address associated with this payment method.", "العنوان المرتبط بطريقة الدفع.", "הכתובת המשויכת לאמצעי התשלום.")}</FieldDescription>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id=same_billing_id.clone() checked=same_billing on_checked_change=move |checked| same_billing.set(checked) />
                        <FieldLabel html_for=same_billing_id>{t("Same as shipping address", "نفس عنوان الشحن", "זהה לכתובת למשלוח")}</FieldLabel>
                    </Field>
                    <Show when=move || !same_billing.get()>
                        <Field>
                            <FieldLabel html_for=billing_id.get_value()>{billing}</FieldLabel>
                            <Input attr:id=billing_id.get_value() attr:dir="auto" attr:required=true />
                        </Field>
                    </Show>
                </FieldSet>
                <Field>
                    <FieldLabel html_for=comments_id.clone()>{t("Comments", "ملاحظات إضافية", "הערות נוספות")}</FieldLabel>
                    <Textarea attr:id=comments_id attr:dir="auto" attr:rows="3"
                        attr:placeholder=t("Add any comments", "أضف ملاحظاتك هنا", "אפשר להוסיף הערות כאן") />
                </Field>
                <div class="flex flex-wrap gap-2">
                    <Button attr:r#type="submit">{t("Preview payment", "معاينة الدفع", "תצוגת תשלום מקדימה")}</Button>
                    <Button variant=Variant::Outline attr:r#type="reset">{t("Reset", "إعادة تعيين", "איפוס")}</Button>
                </div>
                <p role="status" class="text-sm text-muted-foreground empty:hidden">{feedback}</p>
            </FieldGroup>
        </form>
    }
}
// </payment_form>
