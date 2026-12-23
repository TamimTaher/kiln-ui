use crate::site::{Doc, BUTTONS_SECTION};
use crate::ui::button::{Size, Variant};
use crate::ui::github_stars_button::GithubStarsButton;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "github-stars-button",
    group: BUTTONS_SECTION,
    title: "GitHub Stars Button",
    icon: crate::icons::MOUSE_POINTER_CLICK,
    summary: "A link to a GitHub repository with its star count beside the label, counted up from zero when it loads.",
    intro: "It's a link to the repository, styled as a button, with a star, a label and the star count after a divider. The count runs up from zero to the real number when it arrives, and it's shortened the way GitHub does it: 21.4k, 1.2M. Give it `repo` and it asks GitHub's public API once, from the visitor's browser; give it `stars` as well and it asks nobody, which is the way to go when you fetch the number at build time or on your server. If the request fails the count shows a dash and the link still works. With reduced motion the number is just set.",
    file: "src/ui/github_stars_button.rs",
    source: include_str!("../ui/github_stars_button.rs"),
    depends: &["button", "sliding-number"],
    extra_files: &[
        ("src/icons.rs", include_str!("../icons.rs")),
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", "cargo add wasm-bindgen-futures", crate::site::FULL_WEB],
    usage: r#"use crate::ui::github_stars_button::GithubStarsButton;

view! { <GithubStarsButton repo="leptos-rs/leptos" /> }"#,
    a11y: "It's a link, so it's announced as one and Enter follows it; it opens in a new tab. Its name is the label, the repository and the count, as in: Star leptos-rs/leptos on GitHub. 21.4k stars. The star icon is decoration. The count-up isn't announced step by step.",
    keys: &[("Enter", "Opens the repository in a new tab.")],
    demos: &[
        ("animated", "Animated star count", "Replay the count to see the digits roll, the star fill, and particles burst when it lands."),
        ("fixed", "A Count You Already Have", "Pass `stars` to skip the request: no network, no rate limit, and the number is there on the first paint. GitHub allows 60 unauthenticated requests an hour per visitor, so this is the safer choice on a busy page. `count_up` false sets it without the run-up."),
        ("labels", "Label and Size", "The children replace the default Star label, and `variant` and `size` are the Button's own."),
    ],
    demo_source: include_str!("github_stars_button.rs"),
    render,
    api: &[
        (
            "GithubStarsButton",
            &[
                ("repo", "String", "required", "The repository, as owner/name."),
                ("stars", "Option<u32>", "None", "A count you already have; skips the request."),
                ("count_up", "bool", "true", "Counts up from zero."),
                ("animated", "bool", "false", "Rolls the digits, fills the star, and adds a completion burst."),
                ("variant", "Variant", "Outline", "The Button's variant."),
                ("size", "Size", "Md", "The Button's size."),
                ("children", "Option<Children>", "\"Star\"", "The label before the count."),
            ],
        ),
        ("compact", &[("n", "u32", "required", "A count to shorten: 987, 1.2k, 21.4k, 3.1M.")]),
    ],
};

demos!(hero, animated, fixed, labels);

// <animated>
fn animated() -> impl IntoView {
    view! { <GithubStarsButton animated=true repo="leptos-rs/leptos" stars=4_672u32 /> }
}
// </animated>

// <hero>
fn hero() -> impl IntoView {
    // Asks api.github.com for the count when the page loads.
    view! { <GithubStarsButton repo="leptos-rs/leptos" /> }
}
// </hero>

// <fixed>
fn fixed() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            // Example numbers, not live counts.
            <GithubStarsButton repo="rust-lang/rust" stars=104_300u32 />
            <GithubStarsButton count_up=false repo="tailwindlabs/tailwindcss" stars=88_912u32 variant=Variant::Secondary />
        </div>
    }
}
// </fixed>

// <labels>
fn labels() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-4">
            <GithubStarsButton repo="leptos-rs/leptos" size=Size::Sm stars=19_200u32>"Star us"</GithubStarsButton>
            <GithubStarsButton repo="leptos-rs/leptos" size=Size::Lg stars=19_200u32 variant=Variant::Default>"Star on GitHub"</GithubStarsButton>
        </div>
    }
}
// </labels>
