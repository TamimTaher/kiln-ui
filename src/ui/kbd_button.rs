//! A Button that shows its keyboard shortcut in key caps after the label,
//! and tells screen readers with `aria-keyshortcuts`. It only shows the
//! shortcut; binding the keys is your app's job. With `show_on_hover` the
//! caps slide and fade in on hover and keyboard focus (only fade with
//! reduced motion), and keep their space while hidden.

use super::button::{Button, Size, Variant};
use super::kbd::{Kbd, KbdGroup};
use leptos::prelude::*;

/// A key as `aria-keyshortcuts` names it: the usual modifier glyphs by name.
fn key_name(key: &str) -> &str {
    match key {
        "Cmd" | "⌘" => "Meta",
        "Ctrl" | "⌃" => "Control",
        "Option" | "⌥" => "Alt",
        "⇧" => "Shift",
        other => other,
    }
}

/// Hidden keys slide in from the label's side on hover and keyboard focus.
const ON_HOVER: &str = "translate-x-(--kbd-button-shift) opacity-0 transition-[opacity,translate] duration-200 ease-out [--kbd-button-shift:-0.25rem] group-hover/button:translate-x-0 group-hover/button:opacity-100 group-focus-visible/button:translate-x-0 group-focus-visible/button:opacity-100 motion-reduce:translate-x-0 rtl:[--kbd-button-shift:0.25rem]";

#[component]
pub fn KbdButton(
    /// The keys as they should read, one cap each: `["⌘", "K"]`, `["N"]`.
    #[prop(optional)]
    shortcut: Vec<&'static str>,
    /// Shows the caps only while the button is hovered or focused.
    #[prop(optional)]
    show_on_hover: bool,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    #[prop(optional, into)] class: String,
    /// The label, before the shortcut.
    children: Children,
) -> impl IntoView {
    let spoken = (!shortcut.is_empty()).then(|| shortcut.iter().map(|key| key_name(key)).collect::<Vec<_>>().join("+"));
    let caps = (!shortcut.is_empty()).then(|| {
        view! {
            <span class=format!("ms-auto ps-1 {}", if show_on_hover { ON_HOVER } else { "" }) data-slot="kbd-button-shortcut">
                <KbdGroup>
                    // Tinted from the label's color, so they read on every variant.
                    {shortcut.iter().copied().map(|key| view! { <Kbd class="bg-current/15 text-current!">{key}</Kbd> }).collect_view()}
                </KbdGroup>
            </span>
        }
    });
    view! {
        // The label's wrapper takes the full width, so `ms-auto` can push
        // the caps to the end of a wide button.
        <Button attr:aria-keyshortcuts=spoken class=format!("[&>span]:w-full {class}") size=size variant=variant>
            {children()}
            {caps}
        </Button>
    }
}

#[cfg(test)]
mod tests {
    use super::key_name;

    #[test]
    fn modifier_glyphs_get_their_names() {
        assert_eq!(["⌘", "K"].map(key_name).join("+"), "Meta+K");
        assert_eq!(["Ctrl", "⇧", "S"].map(key_name).join("+"), "Control+Shift+S");
    }
}
