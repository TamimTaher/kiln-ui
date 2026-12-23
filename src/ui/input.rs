use leptos::prelude::*;

// Shared by `Input` and `Textarea`, so the two always look alike.
pub(super) const FIELD: &str = "w-full min-w-0 rounded-control border border-border bg-transparent \
    px-2.5 text-sm outline-none transition-[color,box-shadow] placeholder:text-muted-foreground \
    focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 \
    disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive \
    aria-invalid:ring-destructive/20 dark:border-input dark:bg-input/30 \
    dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40";

/// A native text `<input>`. Set everything else with `attr:`, such as
/// `attr:placeholder` and `attr:aria-label`, and listen with `on:input`.
/// `attr:aria-invalid="true"` turns the border red.
#[component]
pub fn Input(#[prop(optional, into)] class: String) -> impl IntoView {
    // `file:` styles the browser's own button when `type` is `file`.
    view! {
        <input class=format!(
            "h-8 {FIELD} file:me-2 file:h-full file:border-0 file:bg-transparent file:text-sm file:font-medium file:text-foreground {class}",
        ) />
    }
}
