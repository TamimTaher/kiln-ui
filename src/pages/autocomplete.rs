use crate::icons::{Icon, APPLE};
use crate::site::Doc;
use crate::ui::autocomplete::*;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::field::*;
use crate::ui::input_group::InputGroupAddon;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "autocomplete",
    group: "Selection",
    title: "Autocomplete",
    icon: crate::icons::NAV_AUTOCOMPLETE,
    summary: "Suggestions that narrow as people type, in a field that keeps their own text as the answer, with async loading.",
    intro: "An autocomplete is a text field that suggests as people type, where whatever they type is still a valid answer: a search box, a city, a tag. Picking a suggestion fills the field, and ignoring the list leaves their text alone. When the answer has to be one of the options, use a Combobox. For a short, fixed list with no typing at all, a Select is simpler.",
    file: "src/ui/autocomplete.rs",
    source: include_str!("../ui/autocomplete.rs"),
    depends: &["combobox"],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::autocomplete::*;

view! {
    <Autocomplete>
        <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" />
        <AutocompleteContent>
            <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
            <AutocompleteList>
                <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
            </AutocompleteList>
        </AutocompleteContent>
    </Autocomplete>
}"#,
    a11y: "The input has the combobox role and `aria-autocomplete` set to both, because moving through the suggestions writes each one into the field, and focus stays in the input while `aria-activedescendant` reports the highlighted one. Name the field with `label` on AutocompleteInput, or an `id` that a FieldLabel's `html_for` points at, as With field does.",
    keys: &[
        ("Arrow Down", "When the list is closed, opens it. In the open list, highlights the next suggestion and writes it into the field, and past the last one, puts back the text you typed."),
        ("Arrow Up", "When the list is closed, opens it. In the open list, highlights the previous suggestion and writes it into the field, and above the first one, puts back the text you typed."),
        ("Home", "In the open list, highlights the first suggestion and writes it into the field."),
        ("End", "In the open list, highlights the last suggestion and writes it into the field."),
        ("Enter", "Picks the highlighted suggestion and closes the list. With nothing highlighted, the typed text stays and the form can submit."),
        ("Esc", "Closes the list and puts back the text you typed."),
    ],
    demos: &[
        ("async_search", "Async", "A stand-in for a movie API: each keystroke passes the text to a search that waits 300 milliseconds and returns the titles that contain it. The list shows Start typing to search. at first, Searching... during a request and No results found. on a miss. An answer that arrives after newer typing is dropped."),
        ("autohighlight", "Autohighlight", "`auto_highlight` highlights the first match as you type and Enter picks it, while the field keeps exactly what you typed. The arrow keys move the highlight without writing suggestions into the field. Use it where the top match is usually right."),
        ("context", "Context", "A size field, Small, Medium or Large, under a line that reads Selected: and the picked label, or None before anything is picked, from AutocompleteValue. Use it when nearby markup should follow the field and you'd rather not keep a copy of the value yourself."),
        ("controlled", "Controlled", "The fruit value lives in your own signal, starts as banana, and the line under the field prints it. `value` is a list even for one choice. Typed text that matches nothing never reaches it, which only holds suggestions that were picked."),
        ("creatable", "Creatable", "Bug, Feature and Docs to start with. Type a label that isn't there and the list offers + Create with your text, and picking it turns that row into a real option marked (new). Use it for tags and labels, where the list suggests rather than limits."),
        ("custom_object", "Custom object", "Three countries with a flag, a name and a code. `label` is the name, the text to match and to fill in, and `value` is the code to keep. Use this whenever the id you store and the text people read differ."),
        ("disabled", "Disabled", "`disabled` on Autocomplete fades the fruit field and stops both typing and opening. Use it when the field waits on an earlier answer, and say why next to it."),
        ("dynamic", "Dynamic", "The suggestions are built, not looked up: each keystroke makes three email addresses from the text so far, at gmail.com, yahoo.com and shadcn.io. There are no suggestions until the first keystroke. Use it when suggestions come from the input itself."),
        ("group", "Group", "Nine countries under three headings, North America, Europe and Asia, from AutocompleteGroup. Filtering runs across all of them, and a heading shows only while its group has a match."),
        ("highlight", "Highlight", "Four names, with the typed letters marked inside each suggestion by AutocompleteHighlight, ignoring case. A contains match can land mid-word, as ohn does in Bob Johnson, and the mark shows why that row is in the list."),
        ("inline", "Inline", "Sea animals matched with `AutocompleteMatch::StartsWith`, so only names that begin with the typed letters stay. Press the arrow keys and the highlighted animal is written into the field, and Escape puts your text back."),
        ("invalid", "Invalid", "`invalid` on Autocomplete puts `aria-invalid` on the input, which turns the field's border red and tells screen readers the value is wrong. Pair it with a sentence under the field, shown after a submit."),
        ("limit_results", "Limit results", "Ten US cities with `limit` set to 5, so the popup shows at most five matches at a time. The rest are still searched, and typing more letters brings a city that missed the first five into view."),
        ("links", "Links", "Three suggestions that are links, GitHub, MDN Web Docs and React. Picking one, by click or Enter, opens it in a new tab, and `preserve` keeps the query in the field instead of swapping in the label."),
        ("multiple", "Multiple", "Six programming languages with `multiple` set, so every pick is kept, the field clears after each one and the list stays open for the next. The picks show above the field, with None selected before the first."),
        ("rehydrate", "Rehydrate", "The value starts as C-3PO while the character list is still empty, and the list arrives 800 milliseconds later, the way a saved value often loads before its options. The field shows the pick once its option exists."),
        ("root_provider", "Root provider", "A Focus input button sits outside the field and focuses it when pressed, through the input's `id`. Use it when a toolbar or a shortcut elsewhere on the page has to drive the field."),
        ("size_lg", "Size lg", "`size` set to `FieldSize::Lg` on AutocompleteInput gives the field a 36 pixel height, with `show_clear` and `show_trigger` on."),
        ("size_md", "Size md", "`Md` is the default, so leaving `size` off gives the same 32 pixel field, shown here with `show_clear` and `show_trigger` on."),
        ("size_sm", "Size sm", "`size` set to `FieldSize::Sm` gives the field a 28 pixel height, for a toolbar, a dialog or a filter row where the default would dominate."),
        ("with_clear_button", "With clear button", "`show_clear` on AutocompleteInput adds a button that empties the field. It only appears while there's text, which is why it shows here, where the field starts on Apple."),
        ("with_field", "With field", "A country field with a label and a description about shipping estimates. The label points at the input with `html_for` and the input's `id`. A placeholder is no substitute for the label, because it disappears as soon as someone types."),
        ("with_start_icon", "With start icon", "An apple icon sits at the start of the field, an InputGroupAddon passed as a child of AutocompleteInput. The placeholder goes away once someone types, so `label` names the field for screen readers."),
        ("with_trigger", "With trigger", "`show_trigger` adds the chevron button that opens the full list without typing. Turn it on for a short list people also browse, and leave it off for a field that should look like search."),
    ],
    demo_source: include_str!("autocomplete.rs"),
    render,
    api: &[
        (
            "Autocomplete",
            &[
                ("default_input", "String", "\"\"", "The text at the start."),
                ("on_input_change", "Option<Callback<String>>", "None", "Runs with the text after each keystroke and pick."),
                ("default_value", "&'static [&'static str]", "&[]", "The suggestions picked at the start."),
                ("value", "Option<Signal<Vec<String>>>", "None", "The picked suggestions, when you keep them."),
                ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Runs with the picks after each change."),
                ("multiple", "bool", "false", "Keeps every pick and clears the field."),
                ("auto_highlight", "bool", "false", "Highlights the top match; the arrows don't fill the field."),
                ("preserve", "bool", "false", "A pick leaves the typed text alone."),
                ("matching", "AutocompleteMatch", "Contains", "`Contains` or `StartsWith`."),
                ("limit", "Option<usize>", "None", "The most matches shown."),
                ("disabled", "MaybeProp<bool>", "false", "No typing, no list."),
                ("invalid", "MaybeProp<bool>", "false", "A red border."),
            ],
        ),
        (
            "AutocompleteInput",
            &[
                ("label", "Option<String>", "None", "Its accessible name."),
                ("placeholder", "Option<String>", "None", "Text shown while empty."),
                ("id", "Option<String>", "None", "For a label's `html_for`."),
                ("show_trigger", "Option<bool>", "false", "The chevron that opens the list."),
                ("show_clear", "bool", "false", "A button that empties the field."),
                ("size", "FieldSize", "Md", "`Sm`, `Md` or `Lg`."),
            ],
        ),
        ("AutocompleteItem", &[("value", "String", "", "What a pick holds."), ("label", "Option<String>", "value", "The text matched and filled in.")]),
        ("AutocompleteGroup", &[("heading", "String", "", "The group's heading.")]),
        ("AutocompleteHighlight", &[("text", "String", "", "Text with the typed letters marked.")]),
        ("AutocompleteValue", &[("placeholder", "String", "\"\"", "Shown before anything is picked.")]),
    ],
};

demos!(
    hero, async_search, autohighlight, context, controlled, creatable, custom_object, disabled, dynamic,
    group, highlight, inline, invalid, limit_results, links, multiple, rehydrate, root_provider, size_lg,
    size_md, size_sm, with_clear_button, with_field, with_start_icon, with_trigger,
);

// <hero>
fn hero() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </hero>

// <async_search>
fn async_search() -> impl IntoView {
    let movies = [
        "The Shawshank Redemption", "The Godfather", "The Dark Knight", "Pulp Fiction", "Forrest Gump",
        "Inception", "Fight Club", "The Matrix", "Goodfellas", "Interstellar",
    ];
    let query = RwSignal::new(String::new());
    let results = RwSignal::new(Vec::new());
    let loading = RwSignal::new(false);
    // Stands in for a request: answers after 300 ms, unless newer typing
    // has made it stale.
    let search = move |text: String| {
        query.set(text.clone());
        if text.is_empty() {
            results.set(Vec::new());
            return;
        }
        loading.set(true);
        set_timeout(
            move || {
                if query.get_untracked() == text {
                    let lower = text.to_lowercase();
                    results.set(movies.into_iter().filter(|m| m.to_lowercase().contains(&lower)).collect());
                    loading.set(false);
                }
            },
            Duration::from_millis(300),
        );
    };
    let status = move || {
        if loading.get() {
            Some("Searching...")
        } else if query.get().is_empty() {
            Some("Start typing to search.")
        } else if results.get().is_empty() {
            Some("No results found.")
        } else {
            None
        }
    };
    view! {
        <Autocomplete on_input_change=search>
            <AutocompleteInput label="Search movies" placeholder="Search movies..." />
            <AutocompleteContent>
                {move || status().map(|line| view! { <p class="py-2 text-center text-sm text-muted-foreground">{line}</p> })}
                <AutocompleteList>
                    <For each=move || results.get() key=|title| *title let:title>
                        <AutocompleteItem value=title>{title}</AutocompleteItem>
                    </For>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </async_search>

// <autohighlight>
fn autohighlight() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    view! {
        <Autocomplete auto_highlight=true>
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </autohighlight>

// <context>
fn context() -> impl IntoView {
    let sizes = [("sm", "Small"), ("md", "Medium"), ("lg", "Large")];
    view! {
        <div class="flex flex-col gap-2">
            <Autocomplete>
                <p class="text-sm text-muted-foreground">"Selected: " <AutocompleteValue placeholder="None" /></p>
                <AutocompleteInput label="Size" placeholder="Pick a size" />
                <AutocompleteContent>
                    <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                    <AutocompleteList>
                        {sizes.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
        </div>
    }
}
// </context>

// <controlled>
fn controlled() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    let picked = RwSignal::new(vec!["banana".to_string()]);
    let pick = move |values: Vec<String>| picked.set(values);
    view! {
        <div class="flex flex-col gap-2">
            <Autocomplete value=picked on_value_change=pick>
                <AutocompleteInput label="Fruit" placeholder="e.g. Apple" />
                <AutocompleteContent>
                    <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                    <AutocompleteList>
                        {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
            <p class="text-sm text-muted-foreground">
                "Value: " {move || picked.get().into_iter().next().unwrap_or_else(|| "none".to_string())}
            </p>
        </div>
    }
}
// </controlled>

// <creatable>
fn creatable() -> impl IntoView {
    let labels = RwSignal::new(vec!["Bug".to_string(), "Feature".to_string(), "Docs".to_string()]);
    let created = RwSignal::new(Vec::<String>::new());
    let text = RwSignal::new(String::new());
    let picked = RwSignal::new(Vec::<String>::new());
    // A pick of the Create row adds its text as a real option.
    let pick = move |values: Vec<String>| match values.first().and_then(|v| v.strip_prefix("create:")) {
        Some(name) => {
            labels.update(|labels| labels.push(name.to_string()));
            created.update(|created| created.push(name.to_string()));
            picked.set(vec![name.to_string()]);
        }
        None => picked.set(values),
    };
    let create_row = move || {
        let typed = text.get();
        let known = labels.with(|labels| labels.iter().any(|l| l.eq_ignore_ascii_case(&typed)));
        (!typed.is_empty() && !known).then(|| {
            view! {
                <AutocompleteItem value=format!("create:{typed}") label=typed.clone()>
                    {format!("+ Create “{typed}”")}
                </AutocompleteItem>
            }
        })
    };
    view! {
        <Autocomplete value=picked on_value_change=pick on_input_change=move |now: String| text.set(now)>
            <AutocompleteInput label="Label" placeholder="Add a label" />
            <AutocompleteContent>
                <AutocompleteList>
                    <For each=move || labels.get() key=|label| label.clone() let:label>
                        <AutocompleteItem value=label.clone()>
                            {label.clone()}
                            {move || created.get().contains(&label).then_some(" (new)")}
                        </AutocompleteItem>
                    </For>
                    {create_row}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </creatable>

// <custom_object>
fn custom_object() -> impl IntoView {
    let countries = [("us", "🇺🇸", "United States"), ("gb", "🇬🇧", "United Kingdom"), ("ca", "🇨🇦", "Canada")];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Country" placeholder="Search countries" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {countries
                        .map(|(code, flag, name)| {
                            view! {
                                <AutocompleteItem value=code label=name>
                                    {flag}
                                    <span class="flex-1">{name}</span>
                                    <span class="text-xs text-muted-foreground">{code.to_uppercase()}</span>
                                </AutocompleteItem>
                            }
                        })
                        .collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </custom_object>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Autocomplete disabled=true>
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" />
            <AutocompleteContent>
                <AutocompleteList>
                    <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </disabled>

// <dynamic>
fn dynamic() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let emails = move || {
        let name = text.get();
        let name = name.split('@').next().unwrap_or_default().to_string();
        if name.is_empty() {
            Vec::new()
        } else {
            ["gmail.com", "yahoo.com", "shadcn.io"].map(|domain| format!("{name}@{domain}")).to_vec()
        }
    };
    view! {
        <Autocomplete on_input_change=move |now: String| text.set(now)>
            <AutocompleteInput label="Email" placeholder="Enter your email" />
            <AutocompleteContent>
                <AutocompleteList>
                    <For each=emails key=|email| email.clone() let:email>
                        <AutocompleteItem value=email.clone()>{email}</AutocompleteItem>
                    </For>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </dynamic>

// <group>
fn group() -> impl IntoView {
    let regions = [
        ("North America", ["United States", "Canada", "Mexico"]),
        ("Europe", ["France", "Germany", "Italy"]),
        ("Asia", ["Japan", "China", "India"]),
    ];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Country" placeholder="Search countries" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {regions
                        .map(|(region, countries)| {
                            view! {
                                <AutocompleteGroup heading=region>
                                    {countries.map(|name| view! { <AutocompleteItem value=name>{name}</AutocompleteItem> }).collect_view()}
                                </AutocompleteGroup>
                            }
                        })
                        .collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </group>

// <highlight>
fn highlight() -> impl IntoView {
    let names = ["Alice Smith", "Bob Johnson", "Charlie Brown", "Diana Prince"];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Search people" placeholder="Search people" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {names
                        .map(|name| view! { <AutocompleteItem value=name><AutocompleteHighlight text=name /></AutocompleteItem> })
                        .collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </highlight>

// <inline>
fn inline() -> impl IntoView {
    let animals = ["Dolphin", "Jellyfish", "Octopus", "Seahorse", "Seal", "Shark", "Starfish", "Whale"];
    view! {
        <Autocomplete matching=AutocompleteMatch::StartsWith>
            <AutocompleteInput label="Sea animal" placeholder="e.g. Shark" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {animals.map(|name| view! { <AutocompleteItem value=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </inline>

// <invalid>
fn invalid() -> impl IntoView {
    view! {
        <Autocomplete invalid=true>
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" />
            <AutocompleteContent>
                <AutocompleteList>
                    <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                    <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </invalid>

// <limit_results>
fn limit_results() -> impl IntoView {
    let cities = [
        "New York", "Los Angeles", "Chicago", "Houston", "Phoenix", "Philadelphia", "San Antonio", "San Diego",
        "Dallas", "San Jose",
    ];
    view! {
        <Autocomplete limit=5>
            <AutocompleteInput label="City" placeholder="Search cities" show_trigger=true />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {cities.map(|name| view! { <AutocompleteItem value=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </limit_results>

// <links>
fn links() -> impl IntoView {
    let sites = [
        ("https://github.com", "GitHub"),
        ("https://developer.mozilla.org", "MDN Web Docs"),
        ("https://react.dev", "React"),
    ];
    // A pick opens the link; the field keeps the query.
    let open = move |values: Vec<String>| {
        if let Some(url) = values.first() {
            let _ = window().open_with_url_and_target(url, "_blank");
        }
    };
    // Nothing stays picked, so the same link can be opened again.
    let none = Signal::stored(Vec::<String>::new());
    view! {
        <Autocomplete preserve=true value=none on_value_change=open>
            <AutocompleteInput label="Search links" placeholder="Search links" />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {sites
                        .map(|(url, name)| {
                            view! {
                                <AutocompleteItem value=url label=name>
                                    <a
                                        href=url
                                        target="_blank"
                                        rel="noreferrer"
                                        class="flex-1"
                                        on:click=|ev: leptos::ev::MouseEvent| ev.prevent_default()
                                    >
                                        {name}
                                    </a>
                                </AutocompleteItem>
                            }
                        })
                        .collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </links>

// <multiple>
fn multiple() -> impl IntoView {
    let languages = ["JavaScript", "TypeScript", "Python", "Rust", "Go", "Java"];
    let picked = RwSignal::new(Vec::<String>::new());
    let pick = move |values: Vec<String>| picked.set(values);
    let shown = move || {
        let picked = picked.get();
        if picked.is_empty() { "None selected".to_string() } else { picked.join(", ") }
    };
    view! {
        <div class="flex flex-col gap-2">
            <p class="text-sm text-muted-foreground">{shown}</p>
            <Autocomplete multiple=true value=picked on_value_change=pick>
                <AutocompleteInput label="Languages" placeholder="Add languages" />
                <AutocompleteContent>
                    <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                    <AutocompleteList>
                        {languages.map(|name| view! { <AutocompleteItem value=name>{name}</AutocompleteItem> }).collect_view()}
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
        </div>
    }
}
// </multiple>

// <rehydrate>
fn rehydrate() -> impl IntoView {
    let characters = RwSignal::new(Vec::new());
    // The options load after the saved value.
    set_timeout(
        move || characters.set(vec!["Luke Skywalker", "C-3PO", "R2-D2", "Darth Vader", "Leia Organa"]),
        Duration::from_millis(800),
    );
    view! {
        <Autocomplete default_value=&["C-3PO"]>
            <AutocompleteInput label="Character" placeholder="Search characters" />
            <AutocompleteContent>
                <AutocompleteList>
                    <For each=move || characters.get() key=|name| *name let:name>
                        <AutocompleteItem value=name>{name}</AutocompleteItem>
                    </For>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </rehydrate>

// <root_provider>
fn root_provider() -> impl IntoView {
    let focus = move |_: leptos::ev::MouseEvent| {
        let field = document().get_element_by_id("provider-fruit").and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(field) = field {
            let _ = field.focus();
        }
    };
    view! {
        <div class="flex flex-col gap-2">
            <Button variant=Variant::Outline size=Size::Sm on:click=focus>"Focus input"</Button>
            <Autocomplete>
                <AutocompleteInput id="provider-fruit" label="Search fruits" placeholder="e.g. Apple" />
                <AutocompleteContent>
                    <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                    <AutocompleteList>
                        <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                        <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
                        <AutocompleteItem value="cherry" label="Cherry">"Cherry"</AutocompleteItem>
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
        </div>
    }
}
// </root_provider>

// <size_lg>
fn size_lg() -> impl IntoView {
    view! {
        <Autocomplete default_input="Apple">
            <AutocompleteInput label="Search fruits" size=FieldSize::Lg show_clear=true show_trigger=true />
            <AutocompleteContent>
                <AutocompleteList>
                    <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                    <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </size_lg>

// <size_md>
fn size_md() -> impl IntoView {
    view! {
        <Autocomplete default_input="Apple">
            <AutocompleteInput label="Search fruits" show_clear=true show_trigger=true />
            <AutocompleteContent>
                <AutocompleteList>
                    <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                    <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </size_md>

// <size_sm>
fn size_sm() -> impl IntoView {
    view! {
        <Autocomplete default_input="Apple">
            <AutocompleteInput label="Search fruits" size=FieldSize::Sm show_clear=true show_trigger=true />
            <AutocompleteContent>
                <AutocompleteList>
                    <AutocompleteItem value="apple" label="Apple">"Apple"</AutocompleteItem>
                    <AutocompleteItem value="banana" label="Banana">"Banana"</AutocompleteItem>
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </size_sm>

// <with_clear_button>
fn with_clear_button() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    view! {
        <Autocomplete default_input="Apple">
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" show_clear=true />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </with_clear_button>

// <with_field>
fn with_field() -> impl IntoView {
    let countries = ["Brazil", "Canada", "France", "Germany", "Japan", "Mexico"];
    view! {
        <Field class="w-full max-w-xs">
            <FieldLabel html_for="ship-country">"Country"</FieldLabel>
            <Autocomplete>
                <AutocompleteInput id="ship-country" placeholder="Search countries" />
                <AutocompleteContent>
                    <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                    <AutocompleteList>
                        {countries.map(|name| view! { <AutocompleteItem value=name>{name}</AutocompleteItem> }).collect_view()}
                    </AutocompleteList>
                </AutocompleteContent>
            </Autocomplete>
            <FieldDescription>"We use it to estimate shipping."</FieldDescription>
        </Field>
    }
}
// </with_field>

// <with_start_icon>
fn with_start_icon() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Search fruits" placeholder="Search fruits">
                <InputGroupAddon>
                    <Icon d=APPLE />
                </InputGroupAddon>
            </AutocompleteInput>
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </with_start_icon>

// <with_trigger>
fn with_trigger() -> impl IntoView {
    let fruits = [("apple", "Apple"), ("banana", "Banana"), ("cherry", "Cherry"), ("date", "Date")];
    view! {
        <Autocomplete>
            <AutocompleteInput label="Search fruits" placeholder="e.g. Apple" show_trigger=true />
            <AutocompleteContent>
                <AutocompleteEmpty>"No results found."</AutocompleteEmpty>
                <AutocompleteList>
                    {fruits.map(|(value, name)| view! { <AutocompleteItem value=value label=name>{name}</AutocompleteItem> }).collect_view()}
                </AutocompleteList>
            </AutocompleteContent>
        </Autocomplete>
    }
}
// </with_trigger>
