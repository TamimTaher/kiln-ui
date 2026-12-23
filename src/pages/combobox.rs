use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, GLOBE};
use crate::site::Doc;
use crate::ui::combobox::*;
use crate::ui::field::*;
use crate::ui::input_group::InputGroupAddon;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "combobox",
    group: "Selection",
    title: "Combobox",
    icon: crate::icons::NAV_COMBOBOX,
    summary: "A text field that filters a long list as people type, with chips for several picks, grouped options and an empty state.",
    intro: "A combobox is a text field with a list under it: type a few letters, the list narrows to the options that match, and the arrow keys or the pointer pick one. Reach for it when the list is too long to scan, such as countries, time zones or the people on a team. For a handful of fixed options, a Select is quicker. When any typed text is a valid answer and the list only suggests, use an Autocomplete.",
    file: "src/ui/combobox.rs",
    source: include_str!("../ui/combobox.rs"),
    depends: &["input-group"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css")), ("src/ui/icon.rs", include_str!("../ui/icon.rs")), ("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::UI_WEB],
    usage: r#"use crate::ui::combobox::*;

view! {
    <Combobox>
        <ComboboxInput label="Framework" placeholder="Select a framework" />
        <ComboboxContent>
            <ComboboxEmpty>"No items found."</ComboboxEmpty>
            <ComboboxList>
                <ComboboxItem value="Next.js">"Next.js"</ComboboxItem>
                <ComboboxItem value="SvelteKit">"SvelteKit"</ComboboxItem>
                <ComboboxItem value="Astro">"Astro"</ComboboxItem>
            </ComboboxList>
        </ComboboxContent>
    </Combobox>
}"#,
    a11y: "The input has the combobox role and reports `aria-expanded`, and focus stays in it while the arrow keys move a highlight through the list, which it reports with `aria-activedescendant`. Name the field with `label` on ComboboxInput, or an `id` for a FieldLabel's `html_for`. ComboboxLabel is a group's heading, not the field's label.",
    keys: &[
        ("Arrow Down", "When the list is closed, opens it. When it's open, moves the highlight to the next option."),
        ("Arrow Up", "When the list is closed, opens it. When it's open, moves the highlight to the previous option."),
        ("Enter", "Selects the highlighted option. With nothing highlighted, closes the list and lets the form submit."),
        ("Esc", "Closes the list. When the list is already closed, clears the text and the selection."),
        ("Home / End", "Move the text cursor to the start or end of the input."),
        ("Backspace", "In a multiple combobox, removes the last chip when the input is empty."),
    ],
    demos: &[
        ("animated", "Animated", "The options arrive in sequence as the popup grows from the field. Pick an option to see its checkmark draw before the popup closes. Import `overlay_motion.css` when using the variant in your app."),
        ("animated_multiple", "Animated multiple selection", "Pick or unpick options to see their checkmarks pop. The popup stays open while you make several selections."),
        ("basic", "Basic", "Five front-end frameworks in a text field. Type nu and only Nuxt.js is left. Type a word that matches none of them and ComboboxEmpty says No items found. One choice from a flat list, the starting point for every demo below."),
        ("multiple", "Multiple", "Next.js starts as a chip, every framework you pick joins it, and the text field sits at the end of the row. Each chip has its own remove button, and Backspace in the empty field removes the last one. The list opens under the whole row. Use it for tags or filters, where several answers are normal."),
        ("clear", "Clear", "The field starts on Next.js, and `show_clear` on ComboboxInput adds a button that empties it, shown in place of the chevron. Offer it when an empty answer is allowed. Leave it off a required field."),
        ("groups", "Groups", "Eighteen time zones under three headings, Americas, Europe and Asia/Pacific, with a separator between the groups and No timezones found. when nothing matches. Each heading is a ComboboxLabel at the top of its ComboboxGroup, and a group hides while none of its options match."),
        ("custom_values", "Custom values", "Search by framework name. The selection exposes the stable identifier stored by the application."),
        ("custom", "Custom", "Nineteen countries, each row with the name over the continent and the country code. Typing still matches on the name alone, given as `label`, so the second line is there to read, not to search."),
        ("invalid", "Invalid", "The framework field starts with an associated error message. Choosing a framework clears the error."),
        ("disabled", "Disabled", "The framework field, shown but switched off. `disabled` on Combobox disables the text field and its chevron, so nothing can be typed and the list can't open."),
        ("auto_highlight", "Auto highlight", "`auto_highlight` on Combobox highlights the first match as soon as you type, so Enter picks it with no arrow key first. Turn it on when the top match is nearly always the one people want."),
        ("popup", "Popup", "A button that reads Select country opens a popup with its own search field above 19 countries, because ComboboxInput sits inside ComboboxContent with `show_trigger` off. Closed, the control looks like a Select. The prompt is also the first row of the list, so picking it resets the choice."),
        ("input_group", "Input group", "A globe icon sits at the start of the field, an InputGroupAddon passed to ComboboxInput, over the grouped time zones. Add an icon when it says what the field is for faster than the placeholder."),
        ("rtl", "RTL", "Pick multiple categories in Arabic or Hebrew. The chips, text field, and list run right to left, and each remove button has a localized accessible name."),
    ],
    demo_source: include_str!("combobox.rs"),
    render,
    api: &[
        (
            "Combobox",
            &[
                ("default_value", "&'static [&'static str]", "&[]", "The values picked at the start."),
                ("value", "Option<Signal<Vec<String>>>", "None", "The picked values, when you keep them."),
                ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Runs with the picks after each change."),
                ("multiple", "bool", "false", "Several picks, as chips."),
                ("auto_highlight", "bool", "false", "Highlights the first match while typing."),
                ("disabled", "MaybeProp<bool>", "false", "No typing, no list."),
                ("invalid", "MaybeProp<bool>", "false", "A red border."),
            ],
        ),
        (
            "ComboboxInput",
            &[
                ("label", "Option<String>", "None", "Its accessible name."),
                ("placeholder", "Option<String>", "None", "Text shown while empty."),
                ("id", "Option<String>", "None", "For a label's `html_for`."),
                ("described_by", "Option<String>", "None", "Space-separated IDs for associated help or errors."),
                ("show_trigger", "bool", "true", "The chevron that opens the list."),
                ("show_clear", "bool", "false", "A button that empties the field."),
                ("children", "Option<Children>", "None", "Addons, such as a start icon."),
            ],
        ),
        (
            "ComboboxItem",
            &[
                ("value", "String", "", "What the selection holds."),
                ("label", "Option<String>", "value", "The text matched and shown in the field."),
                ("disabled", "MaybeProp<bool>", "false", "Can't be picked."),
            ],
        ),
        ("ComboboxValue", &[("placeholder", "String", "\"\"", "Shown before anything is picked.")]),
        ("ComboboxChipsInput", &[("label", "Option<String>", "None", "Its accessible name."), ("placeholder", "Option<String>", "None", "Text shown while empty.")]),
        ("ComboboxChips", &[
            ("class", "String", "\"\"", "Extra classes."),
            ("remove_label", "Option<Callback<String, String>>", "None", "Formats each remove button's accessible name from its chip label."),
        ]),
        ("ComboboxContent", &[
            ("class", "String", "\"\"", "Extra classes."),
            ("animated", "bool", "false", "Animates the popup and its option marks."),
            ("check_animation", "ComboboxCheckAnimation", "Draw", "Choose `Draw` or `Pop` for selected options in an animated popup."),
        ]),
        ("ComboboxList / ComboboxGroup / ComboboxLabel / ComboboxEmpty / ComboboxTrigger", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, animated_multiple, basic, multiple, clear, groups, custom_values, custom, invalid, disabled, auto_highlight, popup, input_group, rtl);

// <hero>
fn hero() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <Combobox>
            <ComboboxInput label="Framework" placeholder="Select a framework" />
            <ComboboxContent>
                <ComboboxEmpty>"No items found."</ComboboxEmpty>
                <ComboboxList>
                    {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxInput animated=true label="Animated framework picker" placeholder="Select a framework" />
            <ComboboxContent animated=true>
                <ComboboxEmpty>"No frameworks found."</ComboboxEmpty>
                <ComboboxList>
                    { ["Leptos", "Dioxus", "Yew", "Sycamore"].map(|name| view! {
                        <ComboboxItem value=name>{name}</ComboboxItem>
                    }).collect_view() }
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </animated>

// <animated_multiple>
fn animated_multiple() -> impl IntoView {
    view! {
        <div class="w-full max-w-xs">
            <Combobox multiple=true auto_highlight=true>
                <ComboboxChips><ComboboxChipsInput label="Rust frameworks" placeholder="Add a framework" /></ComboboxChips>
                <ComboboxContent animated=true check_animation=ComboboxCheckAnimation::Pop>
                    <ComboboxEmpty>"No frameworks found."</ComboboxEmpty>
                    <ComboboxList>
                        {["Leptos", "Dioxus", "Yew", "Sycamore"].map(|name| view! { <ComboboxItem value=name>{name}</ComboboxItem> }).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </div>
    }
}
// </animated_multiple>

// <basic>
fn basic() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <Combobox>
            <ComboboxInput label="Framework" placeholder="Select a framework" />
            <ComboboxContent>
                <ComboboxEmpty>"No items found."</ComboboxEmpty>
                <ComboboxList>
                    {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </basic>

// <multiple>
fn multiple() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <div class="w-full max-w-xs">
            <Combobox multiple=true auto_highlight=true default_value=&["Next.js"]>
                <ComboboxChips>
                    <ComboboxChipsInput label="Frameworks" placeholder="Add framework" />
                </ComboboxChips>
                <ComboboxContent>
                    <ComboboxEmpty>"No items found."</ComboboxEmpty>
                    <ComboboxList>
                        {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </div>
    }
}
// </multiple>

// <clear>
fn clear() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <Combobox default_value=&["Next.js"]>
            <ComboboxInput label="Framework" placeholder="Select a framework" show_clear=true />
            <ComboboxContent>
                <ComboboxEmpty>"No items found."</ComboboxEmpty>
                <ComboboxList>
                    {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </clear>

// <groups>
/// The time zones, grouped by region. Input group uses them too.
fn timezone_list() -> impl IntoView {
    let timezones = [
        ("Americas", ["(GMT-5) New York", "(GMT-8) Los Angeles", "(GMT-6) Chicago", "(GMT-5) Toronto", "(GMT-8) Vancouver", "(GMT-3) São Paulo"]),
        ("Europe", ["(GMT+0) London", "(GMT+1) Paris", "(GMT+1) Berlin", "(GMT+1) Rome", "(GMT+1) Madrid", "(GMT+1) Amsterdam"]),
        ("Asia/Pacific", ["(GMT+9) Tokyo", "(GMT+8) Shanghai", "(GMT+8) Singapore", "(GMT+4) Dubai", "(GMT+11) Sydney", "(GMT+9) Seoul"]),
    ];
    timezones
        .into_iter()
        .enumerate()
        .map(|(index, (region, zones))| {
            view! {
                <ComboboxGroup>
                    <ComboboxLabel>{region}</ComboboxLabel>
                    {zones.map(|zone| view! { <ComboboxItem value=zone>{zone}</ComboboxItem> }).collect_view()}
                    {(index != 2).then(|| view! { <ComboboxSeparator /> })}
                </ComboboxGroup>
            }
        })
        .collect_view()
}

fn groups() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxInput label="Timezone" placeholder="Select a timezone" />
            <ComboboxContent>
                <ComboboxEmpty>"No timezones found."</ComboboxEmpty>
                <ComboboxList>{timezone_list()}</ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </groups>

// <custom_values>
fn custom_values() -> impl IntoView {
    let options = [("leptos", "Leptos"), ("dioxus", "Dioxus"), ("yew", "Yew"), ("sycamore", "Sycamore")];
    let selected = RwSignal::new(Vec::<String>::new());
    view! {
        <div class="w-full max-w-60">
            <FieldLabel html_for="combobox-framework-id" class="mb-2">"Rust framework"</FieldLabel>
            <Combobox value=selected on_value_change=move |values| selected.set(values)>
                <ComboboxInput id="combobox-framework-id" placeholder="Search frameworks" class="w-full" />
                <ComboboxContent>
                    <ComboboxEmpty>"No frameworks found."</ComboboxEmpty>
                    <ComboboxList>
                        {options.map(|(value, label)| view! {
                            <ComboboxItem value=value label=label>{label}</ComboboxItem>
                        }).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <p role="status" class="mt-2 flex flex-wrap gap-x-1.5 text-xs text-muted-foreground">
                "Saved value"
                <code class="text-foreground">{move || selected.get().first().cloned().unwrap_or_else(|| "None".into())}</code>
            </p>
        </div>
    }
}
// </custom_values>

// <custom>
/// Countries with a continent and a code. Popup uses them too.
const COUNTRIES: [(&str, &str, &str, &str); 19] = [
    ("argentina", "Argentina", "South America", "ar"), ("australia", "Australia", "Oceania", "au"),
    ("brazil", "Brazil", "South America", "br"), ("canada", "Canada", "North America", "ca"),
    ("china", "China", "Asia", "cn"), ("colombia", "Colombia", "South America", "co"),
    ("egypt", "Egypt", "Africa", "eg"), ("france", "France", "Europe", "fr"),
    ("germany", "Germany", "Europe", "de"), ("italy", "Italy", "Europe", "it"),
    ("japan", "Japan", "Asia", "jp"), ("kenya", "Kenya", "Africa", "ke"),
    ("mexico", "Mexico", "North America", "mx"), ("new-zealand", "New Zealand", "Oceania", "nz"),
    ("nigeria", "Nigeria", "Africa", "ng"), ("south-africa", "South Africa", "Africa", "za"),
    ("south-korea", "South Korea", "Asia", "kr"), ("united-kingdom", "United Kingdom", "Europe", "gb"),
    ("united-states", "United States", "North America", "us"),
];

fn custom() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxInput label="Country" placeholder="Search countries..." />
            <ComboboxContent>
                <ComboboxEmpty>"No countries found."</ComboboxEmpty>
                <ComboboxList>
                    {COUNTRIES
                        .map(|(value, name, continent, code)| {
                            view! {
                                <ComboboxItem value=value label=name>
                                    <div class="flex flex-col">
                                        <span class="font-medium">{name}</span>
                                        <span class="text-xs text-muted-foreground">
                                            {format!("{continent} · {}", code.to_uppercase())}
                                        </span>
                                    </div>
                                </ComboboxItem>
                            }
                        })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </custom>

// <invalid>
fn invalid() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    let invalid = RwSignal::new(true);
    view! {
        <Field invalid=invalid class="max-w-60 gap-2">
            <FieldLabel html_for="combobox-invalid">"Framework"</FieldLabel>
            <Combobox invalid=invalid on_value_change={move |values: Vec<String>| invalid.set(values.is_empty())}>
                <ComboboxInput id="combobox-invalid" placeholder="Select a framework" described_by="combobox-invalid-error" class="w-full" />
                <ComboboxContent>
                    <ComboboxEmpty>"No items found."</ComboboxEmpty>
                    <ComboboxList>
                        {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
            <Show when=move || invalid.get()>
                <FieldError id="combobox-invalid-error">"Choose a framework to continue."</FieldError>
            </Show>
        </Field>
    }
}
// </invalid>

// <disabled>
fn disabled() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <Combobox disabled=true>
            <ComboboxInput label="Framework" placeholder="Select a framework" />
            <ComboboxContent>
                <ComboboxList>
                    {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </disabled>

// <auto_highlight>
fn auto_highlight() -> impl IntoView {
    let frameworks = ["Next.js", "SvelteKit", "Nuxt.js", "Remix", "Astro"];
    view! {
        <Combobox auto_highlight=true>
            <ComboboxInput label="Framework" placeholder="Select a framework" />
            <ComboboxContent>
                <ComboboxEmpty>"No items found."</ComboboxEmpty>
                <ComboboxList>
                    {frameworks.map(|item| view! { <ComboboxItem value=item>{item}</ComboboxItem> }).collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </auto_highlight>

// <popup>
fn popup() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxTrigger class="w-64">
                <ComboboxValue placeholder="Select country" />
            </ComboboxTrigger>
            <ComboboxContent>
                <ComboboxInput label="Search countries" placeholder="Search" show_trigger=false />
                <ComboboxEmpty>"No countries found."</ComboboxEmpty>
                <ComboboxList>
                    <ComboboxItem value="" label="Select country">"Select country"</ComboboxItem>
                    {COUNTRIES
                        .map(|(value, name, _, _)| view! { <ComboboxItem value=value label=name>{name}</ComboboxItem> })
                        .collect_view()}
                </ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </popup>

// <input_group>
fn input_group() -> impl IntoView {
    view! {
        <Combobox>
            <ComboboxInput label="Timezone" placeholder="Select a timezone">
                <InputGroupAddon>
                    <Icon d=GLOBE />
                </InputGroupAddon>
            </ComboboxInput>
            <ComboboxContent>
                <ComboboxEmpty>"No timezones found."</ComboboxEmpty>
                <ComboboxList>{timezone_list()}</ComboboxList>
            </ComboboxContent>
        </Combobox>
    }
}
// </input_group>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let categories = [
        ("technology", lang.text("التكنولوجيا", "טכנולוגיה")),
        ("design", lang.text("التصميم", "עיצוב")),
        ("business", lang.text("الأعمال", "עסקים")),
        ("marketing", lang.text("التسويق", "שיווק")),
        ("education", lang.text("التعليم", "חינוך")),
        ("health", lang.text("الصحة", "בריאות")),
    ];
    view! {
        <Field class="mx-auto w-full max-w-xs" attr:dir="rtl" attr:lang=lang.code()>
            <FieldLabel html_for="categories-rtl">{lang.text("الفئات", "קטגוריות")}</FieldLabel>
            <Combobox multiple=true auto_highlight=true default_value=&["technology"]>
                <ComboboxChips remove_label=move |name: String| format!("{} {name}", lang.text("إزالة", "הסרה של"))>
                    <ComboboxChipsInput id="categories-rtl" placeholder=lang.text("أضف فئات", "הוספת קטגוריות") />
                </ComboboxChips>
                <ComboboxContent attr:dir="rtl" attr:lang=lang.code()>
                    <ComboboxEmpty>{lang.text("لم يتم العثور على فئات.", "לא נמצאו קטגוריות.")}</ComboboxEmpty>
                    <ComboboxList>
                        {categories
                            .map(|(value, name)| view! { <ComboboxItem value=value label=name>{name}</ComboboxItem> })
                            .collect_view()}
                    </ComboboxList>
                </ComboboxContent>
            </Combobox>
        </Field>
    }
}
// </rtl>
