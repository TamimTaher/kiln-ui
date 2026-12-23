use crate::site::Doc;
use crate::ui::client_only::ClientOnly;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "client-only",
    group: "Utilities",
    title: "Client Only",
    icon: crate::icons::NAV_CLIENT_ONLY,
    summary: "Render part of the page only once it mounts in the browser, with a fallback on the server, for code that needs window or other browser-only APIs.",
    intro: "Client Only renders its children only after it mounts in the browser, and a fallback before that. Wrap the part of a server-rendered page that reads window, local storage or the user's clock, so the server and the first browser render agree and the browser-only part fills in after.",
    file: "src/ui/client_only.rs",
    source: include_str!("../ui/client_only.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::client_only::ClientOnly;

view! {
    <ClientOnly>
        <div class="rounded-[14px] border bg-muted px-4 py-3 text-sm text-foreground">
            "This content is only rendered on the client side."
        </div>
    </ClientOnly>
}"#,
    a11y: "",
    keys: &[],
    demos: &[("fallback", "Fallback", "A dashed Loading… box stands in until the component mounts, then the current time replaces it. Give the fallback the same size as what replaces it, so nothing below it jumps.")],
    demo_source: include_str!("client_only.rs"),
    render,
    api: &[(
        "ClientOnly",
        &[
            ("children", "ChildrenFn", "—", "What renders once mounted, built only then."),
            ("fallback", "ViewFn", "nothing", "What renders until it mounts."),
        ],
    )],
};

demos!(hero, fallback);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ClientOnly>
            <div class="rounded-[14px] border bg-muted px-4 py-3 text-sm text-foreground">"This content is only rendered on the client side."</div>
        </ClientOnly>
    }
}
// </hero>

// <fallback>
fn fallback() -> impl IntoView {
    view! {
        <ClientOnly fallback=|| view! { <div class="rounded-[14px] border border-dashed bg-muted/50 px-4 py-3 text-sm text-muted-foreground">"Loading…"</div> }>
            <CurrentTime />
        </ClientOnly>
    }
}

#[component]
fn CurrentTime() -> impl IntoView {
    let now = web_sys::js_sys::Date::new_0().to_locale_time_string("en-US");
    view! { <div class="rounded-[14px] border bg-muted px-4 py-3 text-sm text-foreground">"Current time: " {String::from(now)}</div> }
}
// </fallback>
