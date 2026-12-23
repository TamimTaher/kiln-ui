use leptos::prelude::*;

/// A native `<label>` for one form control. Its text names the control for
/// screen readers, and clicking it focuses an input or toggles a checkbox.
///
/// Point it at the control with `html_for` (the control's id), or put the
/// control inside it. The label fades when its control is disabled.
#[component]
pub fn Label(
    /// The id of the control it names. (`for` is a keyword in Rust.)
    #[prop(optional, into)]
    html_for: Option<String>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <label
            for=html_for
            class=format!(
                "flex select-none items-center gap-2 text-sm font-medium leading-none peer-disabled:cursor-not-allowed peer-disabled:opacity-50 has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50 {class}",
            )
        >
            {children()}
        </label>
    }
}
