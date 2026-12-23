use crate::site::Doc;
use crate::ui::password_text::PasswordText;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "password-text",
    group: "Interactive",
    title: "Password Text",
    icon: crate::icons::NAV_PROSE,
    summary: "A secret shown as dots, with an eye to press: the dots turn over into the characters one by one, and back.",
    intro: "Password Text shows something sensitive masked, a row of dots as long as the secret, with a small eye button after it. Press the eye and the dots flip to the real characters from the start of the row; press again and they flip back. Use it to show an API key, a recovery code or a Wi-Fi password that people need to read once and then hide. It's for showing a value, not typing one: for a password field, use an Input. Each place holds a dot and a character in the same cell and a CSS transition swaps them, each a beat behind the last. With reduced motion they swap at once.",
    file: "src/ui/password_text.rs",
    source: include_str!("../ui/password_text.rs"),
    depends: &[],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: "use crate::ui::password_text::PasswordText;

view! { <PasswordText text=\"hunter2\" /> }",
    a11y: "The eye is a button with a pressed state, named Show or Hide. While masked, screen readers hear that the value is hidden and how long it is, never the value; once shown they read it. Masking is visual: the value is in the page either way, so don't render a secret the viewer shouldn't have.",
    keys: &[("Enter", "Shows the value, or hides it again."), ("Space", "Shows the value, or hides it again.")],
    demos: &[
        ("controlled", "Controlled", "Pass a `revealed` signal to hold the state yourself: here the code hides itself again five seconds after it's shown."),
    ],
    demo_source: include_str!("password_text.rs"),
    render,
    api: &[
        (
            "PasswordText",
            &[
                ("text", "String", "required", "The secret."),
                ("revealed", "Option<RwSignal<bool>>", "None", "Holds whether the value shows. Without it the component keeps its own state."),
                ("class", "String", "\"\"", "Extra classes for the root element."),
            ],
        ),
    ],
};

demos!(hero, controlled);

// <hero>
fn hero() -> impl IntoView {
    view! { <PasswordText class="text-2xl" text="sk_live_9f2KxQ7m" /> }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let revealed = RwSignal::new(false);
    Effect::new(move |_| {
        if revealed.get() {
            set_timeout(move || { let _ = revealed.try_set(false); }, std::time::Duration::from_secs(5));
        }
    });
    view! {
        <p class="flex items-center gap-2 text-sm">
            <span class="text-muted-foreground">"Recovery code"</span>
            <PasswordText revealed=revealed text="7Q4M-92KD" />
        </p>
    }
}
// </controlled>
