use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::prelude::*;

pub const EYE: &str = "M2.5 12s3.5-6.5 9.5-6.5S21.5 12 21.5 12s-3.5 6.5-9.5 6.5S2.5 12 2.5 12z\
    M12 9.5a2.5 2.5 0 1 0 0 5a2.5 2.5 0 0 0 0-5z";
pub const EYE_OFF: &str = "M4 4l16 16M9.9 5.8A9.6 9.6 0 0 1 12 5.5c6 0 9.5 6.5 9.5 6.5a16 16 0 0 1-2.6 3.4\
    M6.2 7.4A15.5 15.5 0 0 0 2.5 12s3.5 6.5 9.5 6.5a9 9 0 0 0 4-1M9.9 9.9a2.5 2.5 0 0 0 3.5 3.5";

#[derive(Clone, Copy, Default, PartialEq)]
pub enum PasswordInputSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl PasswordInputSize {
    fn height(self) -> &'static str {
        match self {
            PasswordInputSize::Sm => "h-7",
            PasswordInputSize::Md => "h-8",
            PasswordInputSize::Lg => "h-9",
        }
    }
}

/// A password field with an eye button that shows and hides what was typed.
///
/// The input is a real `type="password"` field while hidden and
/// `type="text"` while shown, so password managers and screen readers treat
/// it as a password. Read what was typed with `on:input` on the component.
#[component]
pub fn PasswordInput(
    /// Whether the password shows, when you hold it. Pair it with
    /// `on_visibility_change`.
    #[prop(optional, into)]
    visible: Option<Signal<bool>>,
    /// Runs with the new state when the eye button is pressed.
    #[prop(optional, into)]
    on_visibility_change: Option<Callback<bool>>,
    /// The starting text.
    #[prop(optional, into)]
    default_value: String,
    #[prop(optional, into)] placeholder: Option<String>,
    /// The input's id, for a `<label for>`.
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] name: Option<String>,
    /// `"current-password"` to sign in (the default), `"new-password"` to
    /// sign up or reset, so the browser offers to generate one.
    #[prop(into, default = "current-password".to_string())]
    autocomplete: String,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Red border and `aria-invalid` on the input.
    #[prop(optional, into)]
    invalid: MaybeProp<bool>,
    #[prop(optional)] size: PasswordInputSize,
    /// Icon while the password is hidden, as an SVG path. A crossed-out eye
    /// by default.
    #[prop(default = EYE_OFF)]
    hidden_icon: &'static str,
    /// Icon while the password shows. An eye by default.
    #[prop(default = EYE)]
    shown_icon: &'static str,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let shown = RwSignal::new(visible.map(|visible| visible.get_untracked()).unwrap_or(false));
    if let Some(visible) = visible {
        Effect::new(move |_| shown.set(visible.get()));
    }
    let disabled = move || disabled.get().unwrap_or(false);
    let toggle = move |_| {
        let next = !shown.get_untracked();
        shown.set(next);
        if let Some(on_change) = on_visibility_change {
            on_change.run(next);
        }
    };
    view! {
        <div
            data-slot="password-input"
            class=format!(
                "flex w-full min-w-0 items-center rounded-control border border-border pe-1 has-[input:focus-visible]:border-ring has-[input:focus-visible]:ring-3 has-[input:focus-visible]:ring-ring/50 has-[input[aria-invalid=true]]:border-destructive has-[input[aria-invalid=true]]:ring-destructive/20 has-[input:disabled]:opacity-50 dark:border-input dark:bg-input/30 dark:has-[input[aria-invalid=true]]:border-destructive/50 {} {class}",
                size.height(),
            )
        >
            <input
                id=id
                name=name
                r#type=move || if shown.get() { "text" } else { "password" }
                value=default_value
                placeholder=placeholder
                autocomplete=autocomplete
                spellcheck="false"
                autocapitalize="off"
                disabled=disabled
                aria-invalid=move || invalid.get().unwrap_or(false).then_some("true")
                class="h-full min-w-0 flex-1 bg-transparent ps-2.5 pe-1.5 text-sm outline-none placeholder:text-muted-foreground disabled:cursor-not-allowed"
            />
            <Button
                variant=Variant::Ghost
                size=Size::IconXs
                disabled=Signal::derive(disabled)
                attr:aria-label="Show password"
                attr:aria-pressed=move || shown.get().to_string()
                // Keep focus in the input when the eye is clicked.
                on:mousedown=|ev| ev.prevent_default()
                on:click=toggle
            >
                {move || view! { <Icon d=if shown.get() { shown_icon } else { hidden_icon } /> }}
            </Button>
        </div>
    }
}
