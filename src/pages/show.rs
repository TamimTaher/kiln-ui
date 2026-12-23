use crate::site::Doc;
use crate::ui::number_input::NumberInput;
use crate::ui::show::Show;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "show",
    group: "Utilities",
    title: "Show",
    icon: crate::icons::NAV_SHOW,
    summary: "Render children when a condition holds and a fallback when it doesn't, with no conditional in the markup, when a branch reads better as a tag.",
    intro: "Show renders its children while `when` is true and its fallback while it's false, so a branch reads as a tag rather than an if in the middle of the markup. Each side is built only while it shows.",
    file: "src/ui/show.rs",
    source: include_str!("../ui/show.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::show::Show;

view! {
    <Show when=Signal::derive(move || count.get() > 2) fallback=|| "Not there yet.">
        <p>"You got it!"</p>
    </Show>
}"#,
    a11y: "Show adds no element and no keys; what it renders is read as it is. When the swap carries news, such as a goal reached, put the changing line in a polite live region so it's announced.",
    keys: &[],
    demos: &[],
    demo_source: include_str!("show.rs"),
    render,
    api: &[(
        "Show",
        &[
            ("when", "Signal<bool>", "—", "Shows the children while true."),
            ("fallback", "ViewFn", "nothing", "What shows while false."),
            ("children", "ChildrenFn", "—", "What shows while true."),
        ],
    )],
};

demos!(hero);

// <hero>
fn hero() -> impl IntoView {
    let value = RwSignal::new(0.0);
    view! {
        <div class="flex max-w-48 flex-col gap-4 text-center text-sm">
            <NumberInput label="Count" min=0.0 on_change=move |n: f64| value.set(n) />
            <Show fallback=|| view! { <p class="text-muted-foreground">"Not there yet. Keep clicking..."</p> } when=Signal::derive(move || value.get() > 2.0)>
                <p class="text-success">"Your got it!"</p>
            </Show>
        </div>
    }
}
// </hero>
