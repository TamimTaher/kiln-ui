use super::input::FIELD;
use leptos::prelude::*;

/// A native `<textarea>` in the field style. It grows with its text in
/// browsers that support CSS `field-sizing`, from a 64px minimum; elsewhere
/// it keeps its height and scrolls. Cap it with a class such as `max-h-40`.
///
/// Set everything else with `attr:`, such as `attr:placeholder`, and listen
/// with `on:input`. `attr:aria-invalid="true"` turns the border red.
#[component]
pub fn Textarea(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <textarea class=format!("field-sizing-content min-h-16 py-2 {FIELD} {class}")></textarea>
    }
}
