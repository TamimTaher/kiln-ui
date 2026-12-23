use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::field::{Field, FieldDescription, FieldError, FieldLabel};
use crate::ui::select::*;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "select",
    group: "Selection",
    title: "Select",
    icon: crate::icons::NAV_SELECT,
    summary: "A styled option picker with grouped choices and standard form support.",
    intro: "Pass `<option>` elements for choices, `<optgroup>` elements for labeled groups, and `<hr>` for dividers. Import `select.css` for the Kiln picker. The browser handles keyboard navigation, screen-reader announcements, form submission, and the platform picker fallback.",
    file: "src/ui/select.rs",
    source: include_str!("../ui/select.rs"),
    depends: &[],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css")), 
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/select.css", include_str!("../ui/select.css")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::select::Select;

view! {
    <Select label="Fruit" placeholder="Select a fruit" on_change=move |fruit: String| save(fruit)>
        <option value="apple">"Apple"</option>
        <option value="pear">"Pear"</option>
    </Select>
}"#,
    a11y: "`label` is required and names the control for screen readers, since the component has no visible label of its own. Put visible text beside it if sighted users need it too. The browser handles the rest: the select is announced with its current value and the number of options.",
    keys: &[
        ("Enter", "Opens the list, and picks the highlighted option."),
        ("Space", "Opens the list."),
        ("Up / Down", "Moves through the options."),
        ("A letter", "Jumps to the next option that starts with it."),
        ("Escape", "Closes the list without changing the value."),
    ],
    demos: &[
        ("animated", "Animated", "The styled browser picker grows from its trigger and the picked value slides into place. Import `overlay_motion.css` when using the variant in your app."),
        ("animated_aligned", "Animated selected-row placement", "The picker fades in with the chosen row aligned to the trigger. Its checkmark pops into place."),
        ("on_change", "On change", "`on_change` runs with the new value each time the choice changes. Here it writes the value into a signal, and the line below shows it. Mark an `<option>` with `selected` to choose where the select starts."),
        ("alignment", "Align item with trigger", "Switch between aligning the selected item with the trigger and opening below the trigger edge."),
        ("scrollable", "Scrollable picker", "Browse a long list of numbered lockers with the keyboard or pointer."),
        ("disabled", "Disabled select", "Disable the entire control or individual choices that are temporarily unavailable."),
        ("invalid", "Invalid select", "Associate the explanation with the field and clear the invalid state when the choice is corrected."),
        ("rtl", "Right-to-left picker", "Open simple and grouped pickers in Arabic or Hebrew, with each list aligned to the right-hand start of its trigger."),
        ("groups", "Groups", "Label each group with `<optgroup>` and add a divider between groups with `<hr>`. A disabled option remains visible."),
        ("mono", "Short values", "Use `SelectSize::Sm` and `font-mono` for a compact currency picker."),
    ],
    demo_source: include_str!("select.rs"),
    render,
    api: &[(
        "Select",
        &[
            ("label", "String", "required", "Names the control for screen readers."),
            ("placeholder", "Option<String>", "None", "Shows a prompt before the first choice. A required field stays invalid until a value is chosen."),
            ("value", "Option<Signal<String>>", "None", "Sets the selected value from application state."),
            ("on_change", "Option<Callback<String>>", "None", "Runs with the new value when the choice changes."),
            ("id", "Option<String>", "None", "The select's id, for a label."),
            ("name / required", "Option<String> / bool", "None / false", "Native form submission and validation."),
            ("disabled / invalid", "MaybeProp<bool>", "false", "Disable the control or display an invalid state."),
            ("described_by", "Option<String>", "None", "ID of a hint or validation message."),
            ("picker", "Signal<SelectPicker>", "Edge", "Pass a value or a signal. `Selection` aligns short ungrouped lists with the current choice. `Native` uses the platform picker."),
            ("animated", "bool", "false", "Animates the styled picker, checkmark and selected value."),
            ("check_animation", "SelectCheckAnimation", "Draw", "Choose `Draw` or `Pop` for an animated selection."),
            ("size", "SelectSize", "Md", "Use `Sm` for compact controls."),
            ("class", "String", "\"\"", "Extra classes for the box, such as `font-mono` or `w-full`."),
            ("children", "Children", "required", "Choices, option groups, and optional `<hr>` dividers."),
        ],
    )],
};

demos!(hero, animated, animated_aligned, on_change, alignment, groups, scrollable, disabled, invalid, rtl, mono);

// <animated_aligned>
fn animated_aligned() -> impl IntoView {
    view! {
        <Select animated=true check_animation=SelectCheckAnimation::Pop picker=SelectPicker::Selection label="Animated view layout" class="w-52">
            <option value="board">"Board"</option>
            <option value="list" selected=true>"List"</option>
            <option value="calendar">"Calendar"</option>
        </Select>
    }
}
// </animated_aligned>

// <alignment>
fn alignment() -> impl IntoView {
    let align = RwSignal::new(true);
    let picker = Signal::derive(move || if align.get() { SelectPicker::Selection } else { SelectPicker::Edge });
    view! {
        <div class="grid w-full max-w-56 gap-4">
            <div class="flex flex-wrap items-center justify-between gap-2">
                <FieldLabel html_for="select-align-toggle">"Align item with trigger"</FieldLabel>
                <Switch id="select-align-toggle" checked=align on_checked_change=move |value| align.set(value) />
            </div>
            <Select label="View layout" picker=picker class="w-full" size=SelectSize::Sm>
                <option value="board">"Board"</option><option value="list" selected=true>"List"</option><option value="calendar">"Calendar"</option>
            </Select>
        </div>
    }
}
// </alignment>

// <scrollable>
fn scrollable() -> impl IntoView {
    view! {
        <Field class="w-full max-w-60">
            <FieldLabel html_for="select-locker">"Workshop locker"</FieldLabel>
            <Select id="select-locker" label="Workshop locker" name="locker" placeholder="Select a locker">
                {(1..=36).map(|number| view! {
                    <option value=number.to_string()>{format!("Locker {number:02}")}</option>
                }).collect_view()}
            </Select>
        </Field>
    }
}
// </scrollable>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xs gap-3">
            <Field disabled=true>
                <FieldLabel html_for="select-disabled-room">"Room assignment locked"</FieldLabel>
                <Select id="select-disabled-room" label="Room assignment locked" picker=SelectPicker::Edge disabled=true>
                    <option value="studio">"Studio"</option>
                </Select>
            </Field>
            <Field>
                <FieldLabel html_for="select-available-room">"Available room"</FieldLabel>
                <Select id="select-available-room" label="Available room" picker=SelectPicker::Edge>
                    <option value="studio">"Studio"</option>
                    <option value="library" disabled=true>"Library · booked"</option>
                    <option value="hall">"Hall"</option>
                </Select>
            </Field>
        </div>
    }
}
// </disabled>

// <invalid>
fn invalid() -> impl IntoView {
    let invalid = RwSignal::new(true);
    view! {
        <Field class="max-w-xs" invalid=invalid>
            <FieldLabel html_for="select-invalid-site">"Workshop site"</FieldLabel>
            <Select id="select-invalid-site" label="Workshop site" placeholder="Choose a site" described_by="select-site-error" required=true
                picker=SelectPicker::Edge invalid=invalid on_change=move |value: String| invalid.set(value.is_empty())>
                <option value="north">"North campus"</option>
                <option value="south">"South campus"</option>
            </Select>
            <FieldError id="select-site-error">
                {move || if invalid.get() { "Choose a site to continue." } else { "" }}
            </FieldError>
        </Field>
    }
}
// </invalid>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let city = lang.text("المدينة", "עיר");
    let produce = lang.text("المنتجات الطازجة", "תוצרת טרייה");
    view! {
        <div class="grid w-full max-w-xs gap-4" dir="rtl" lang=lang.code()>
            <Field>
                <FieldLabel html_for="select-arabic-city">{city}</FieldLabel>
                <Select id="select-arabic-city" label=city placeholder=lang.text("اختر مدينة", "בחרו עיר") described_by="select-city-hint">
                    <option value="amman">{lang.text("عمّان", "עמאן")}</option>
                    <option value="beirut">{lang.text("بيروت", "ביירות")}</option>
                    <option value="doha">{lang.text("الدوحة", "דוחה")}</option>
                </Select>
                <FieldDescription id="select-city-hint">{lang.text("اختر مدينة الورشة.", "בחרו את העיר שבה תתקיים הסדנה.")}</FieldDescription>
            </Field>
            <Field>
                <FieldLabel html_for="select-rtl-produce">{produce}</FieldLabel>
                <Select id="select-rtl-produce" label=produce picker=SelectPicker::Edge>
                    <optgroup label=lang.text("الفواكه", "פירות")>
                        <option value="pear">{lang.text("كمثرى", "אגס")}</option>
                        <option value="peach">{lang.text("خوخ", "אפרסק")}</option>
                    </optgroup>
                    <hr />
                    <optgroup label=lang.text("الخضروات", "ירקות")>
                        <option value="carrot">{lang.text("جزر", "גזר")}</option>
                        <option value="cucumber">{lang.text("خيار", "מלפפון")}</option>
                    </optgroup>
                </Select>
            </Field>
        </div>
    }
}
// </rtl>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Select label="Fruit" placeholder="Select a fruit" class="w-44 max-w-full">
            <option value="apple">"Apple"</option>
            <option value="banana">"Banana"</option>
            <option value="cherry">"Cherry"</option>
            <option value="grape">"Grape"</option>
        </Select>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Select animated=true label="Sort order" class="w-52">
            <option value="recent">"Most recent"</option>
            <option value="oldest">"Oldest first"</option>
            <option value="name">"Name"</option>
        </Select>
    }
}
// </animated>

// <on_change>
fn on_change() -> impl IntoView {
    let (plan, set_plan) = signal("team".to_string());
    view! {
        <div class="grid justify-items-center gap-3">
            <Select label="Plan" on_change=move |value: String| set_plan.set(value)>
                <option value="free">"Free"</option>
                <option value="team" selected=true>
                    "Team"
                </option>
                <option value="business">"Business"</option>
            </Select>
            <p class="text-sm text-muted-foreground">"Chosen value: " {plan}</p>
        </div>
    }
}
// </on_change>

// <groups>
fn groups() -> impl IntoView {
    view! {
        <Select label="Time zone" placeholder="Choose a time zone" class="w-48 max-w-full">
            <optgroup label="Europe">
                <option value="london">"London"</option>
                <option value="berlin">"Berlin"</option>
            </optgroup>
            <hr />
            <optgroup label="Asia">
                <option value="dhaka">"Dhaka"</option>
                <option value="tokyo">"Tokyo"</option>
                <option value="other" disabled=true>
                    "More coming soon"
                </option>
            </optgroup>
        </Select>
    }
}
// </groups>

// <mono>
fn mono() -> impl IntoView {
    view! {
        <Select label="Currency" class="font-mono" size=SelectSize::Sm>
            <option value="$">"$"</option>
            <option value="€">"€"</option>
            <option value="£">"£"</option>
        </Select>
    }
}
// </mono>
