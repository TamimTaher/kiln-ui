//! An autocomplete is a combobox whose answer is the typed text: the list
//! only suggests. It runs on the combobox's parts, under its own names.

use super::combobox::{root, BoxCtx, ComboboxLabel, Match};
use leptos::prelude::*;

pub use super::combobox::{
    ComboboxContent as AutocompleteContent, ComboboxEmpty as AutocompleteEmpty,
    ComboboxInput as AutocompleteInput, ComboboxItem as AutocompleteItem, ComboboxList as AutocompleteList,
    ComboboxValue as AutocompleteValue, FieldSize, Match as AutocompleteMatch,
};

/// A text field that suggests as people type, where whatever they type is
/// still a valid answer. Picking a suggestion fills the field; the arrow
/// keys write each highlighted one into it, and Escape puts the typed text
/// back.
#[component]
pub fn Autocomplete(
    /// The text in the field at the start.
    #[prop(optional, into)]
    default_input: String,
    /// Runs with the text after each keystroke, and after a pick.
    #[prop(optional, into)]
    on_input_change: Option<Callback<String>>,
    /// The suggestions picked at the start.
    #[prop(optional)]
    default_value: &'static [&'static str],
    /// The picked suggestions, when you keep them. Typed text that matches
    /// nothing never reaches it.
    #[prop(optional, into)]
    value: Option<Signal<Vec<String>>>,
    #[prop(optional, into)] on_value_change: Option<Callback<Vec<String>>>,
    /// Every pick is kept, the field clears after each one and the list
    /// stays open.
    #[prop(optional)]
    multiple: bool,
    /// Highlights the first match as you type and doesn't write suggestions
    /// into the field, so Enter picks the top match.
    #[prop(optional)]
    auto_highlight: bool,
    /// Picking leaves the typed text in the field, such as for links.
    #[prop(optional)]
    preserve: bool,
    #[prop(optional)] matching: Match,
    /// Shows at most this many matches.
    #[prop(optional)]
    limit: Option<usize>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] invalid: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let own = RwSignal::new(default_value.iter().map(|v| v.to_string()).collect::<Vec<_>>());
    let selected = value.unwrap_or_else(|| own.into());
    let set = Callback::new(move |next: Vec<String>| {
        if value.is_none() {
            own.set(next.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next);
        }
    });
    root(
        selected,
        set,
        default_input,
        multiple,
        auto_highlight,
        true,
        !auto_highlight,
        preserve,
        matching,
        limit,
        Signal::derive(move || disabled.get().unwrap_or(false)),
        Signal::derive(move || invalid.get().unwrap_or(false)),
        on_input_change,
        class,
        children,
    )
}

/// Suggestions under a heading, shown only while one of them matches.
#[component]
pub fn AutocompleteGroup(#[prop(into)] heading: String, children: Children) -> impl IntoView {
    view! {
        <super::combobox::ComboboxGroup>
            <ComboboxLabel>{heading}</ComboboxLabel>
            {children()}
        </super::combobox::ComboboxGroup>
    }
}

/// `text` with the typed letters marked, ignoring case.
#[component]
pub fn AutocompleteHighlight(#[prop(into)] text: String) -> impl IntoView {
    let ctx = expect_context::<BoxCtx>();
    move || {
        let query = ctx.query.get().to_lowercase();
        let lower = text.to_lowercase();
        // Byte offsets match only while lowercasing keeps lengths, as for
        // ASCII names; otherwise the text shows unmarked.
        match (!query.is_empty() && lower.len() == text.len()).then(|| lower.find(&query)).flatten() {
            Some(at) => {
                let end = at + query.len();
                view! {
                    <span>
                        {text[..at].to_string()}
                        <mark class="bg-transparent font-semibold text-foreground">{text[at..end].to_string()}</mark>
                        {text[end..].to_string()}
                    </span>
                }
                .into_any()
            }
            None => view! { <span>{text.clone()}</span> }.into_any(),
        }
    }
}
