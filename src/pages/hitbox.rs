use crate::site::Doc;
use crate::ui::button::{Button, Size};
use crate::ui::field::{Field, FieldLabel, FieldOrientation};
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hitbox",
    group: "Utilities",
    title: "Hitbox",
    icon: crate::icons::NAV_HITBOX,
    summary: "Grow a control's click and tap area past its edges, on any side or axis, without moving the layout, around small icons and tight rows.",
    intro: "Hitbox is a set of Tailwind utilities that grow a control's click and tap area past its edges with an invisible ::before, so a small icon button or a tight row is easier to hit and nothing around it moves. hitbox-6 adds 1.5rem on every side, hitbox-x-* and hitbox-y-* one axis, hitbox-t-*, -r-, -b- and -l-* one side, and any length works in brackets. Add hitbox-debug while you tune it to see the area.",
    file: "src/ui/hitbox.css",
    source: include_str!("../ui/hitbox.css"),
    depends: &[],
    extra_files: &[],
    crates: &[],
    usage: r#"// Import src/ui/hitbox.css from your Tailwind entry, then:
view! {
    <Button class="hitbox-6" size=Size::Sm>"Small target"</Button>
}"#,
    a11y: "The area is a pseudo-element, so it adds nothing a screen reader or the keyboard meets: focus and the focus ring stay on the control itself. Keep neighbouring areas from overlapping, or a tap meant for one control lands on the next.",
    keys: &[],
    demos: &[
        ("axes", "Axes", "hitbox-x-4 grows the area left and right only, and hitbox-y-4 up and down only, for controls in a row or a column."),
        ("basic", "Basic", "A small button with hitbox-6, so a tap up to 1.5rem outside it still presses it. Turn on Show hitbox to see the area."),
        ("custom", "Custom", "Any length in brackets: hitbox-[21px] on every side, and hitbox-r-[21px] on the right only."),
        ("debug", "Debug", "hitbox-debug outlines the area and tints it, here on from the start. Remove it before shipping."),
        ("sidebar", "Sidebar", "Nav links 0.5rem apart with hitbox-y-1, so the gaps between them still land on a link instead of on nothing."),
        ("sides", "Sides", "hitbox-l-4, -t-4, -b-4 and -r-4 grow one side each, for a control at the edge of its container."),
    ],
    demo_source: include_str!("hitbox.rs"),
    render,
    api: &[(
        "Hitbox",
        &[
            ("hitbox", "class", "—", "The area itself, with no growth: set --hitbox-t/-r/-b/-l yourself."),
            ("hitbox-*", "class", "—", "Every side, in spacing steps (hitbox-6) or a length (hitbox-[21px])."),
            ("hitbox-x-* / hitbox-y-*", "class", "—", "Left and right, or top and bottom."),
            ("hitbox-t-* / -r-* / -b-* / -l-*", "class", "—", "One side."),
            ("hitbox-debug", "class", "—", "Outlines and tints the area."),
        ],
    )],
};

demos!(hero, axes, basic, custom, debug, sidebar, sides);

/// The stage with a Show hitbox switch in its corner. While it's on, the
/// stage carries data-hitbox-debug, which turns on hitbox-debug inside.
fn stage(id: &'static str, on: bool, body: impl FnOnce() -> AnyView) -> impl IntoView {
    let show = RwSignal::new(on);
    view! {
        <div class="relative flex size-full items-center justify-center" data-hitbox-debug=move || show.get().then_some("")>
            <div class="absolute right-2 top-2">
                <Field orientation=FieldOrientation::Horizontal>
                    <Switch checked=show id=id on_checked_change=move |v| show.set(v) />
                    <FieldLabel html_for=id>"Show hitbox"</FieldLabel>
                </Field>
            </div>
            {body()}
        </div>
    }
}

/// A small button with `area` as its hitbox.
fn target(area: &'static str, label: &'static str) -> impl IntoView {
    view! {
        <Button class=format!("{area} in-data-hitbox-debug:hitbox-debug") size=Size::Sm>
            {label}
        </Button>
    }
}

// <hero>
fn hero() -> impl IntoView {
    stage("hitbox-default-switch", true, || {
        view! {
            <Button class="group/hitbox hitbox-6 w-28 in-data-hitbox-debug:hitbox-debug" size=Size::Lg>
                <span class="font-mono group-hover/hitbox:hidden">"hit-area-6"</span>
                <span class="group-active:hidden not-group-hover/hitbox:hidden">"Hovered"</span>
                <span class="not-group-active/hitbox:hidden">"Pressed"</span>
            </Button>
        }
        .into_any()
    })
}
// </hero>

// <axes>
fn axes() -> impl IntoView {
    stage("hitbox-axes-switch", false, || {
        view! { <div class="flex flex-wrap gap-8">{target("hitbox-x-4", "Left and right")}{target("hitbox-y-4", "Top and bottom")}</div> }.into_any()
    })
}
// </axes>

// <basic>
fn basic() -> impl IntoView {
    stage("hitbox-basic-switch", false, || view! { <Button class="hitbox-6 in-data-hitbox-debug:hitbox-debug" size=Size::Sm>"Small target"</Button> }.into_any())
}
// </basic>

// <custom>
fn custom() -> impl IntoView {
    stage("hitbox-custom-switch", false, || {
        view! { <div class="flex flex-wrap gap-8">{target("hitbox-[21px]", "Custom")}{target("hitbox-r-[21px]", "Left only, custom")}</div> }.into_any()
    })
}
// </custom>

// <debug>
fn debug() -> impl IntoView {
    stage("hitbox-debug-switch", true, || view! { <Button class="hitbox-6 in-data-hitbox-debug:hitbox-debug" size=Size::Sm>"Show hit area"</Button> }.into_any())
}
// </debug>

// <sidebar>
fn sidebar() -> impl IntoView {
    stage("hitbox-sidebar-switch", false, || {
        let link = |label: &'static str| {
            view! {
                <a
                    class="hitbox-y-1 block rounded-[8px] px-4 py-2 text-sm hover:bg-muted in-data-hitbox-debug:hitbox-debug"
                    href="#"
                >
                    {label}
                </a>
            }
        };
        view! { <nav class="flex w-48 flex-col gap-2 rounded-[10px] border p-1">{link("Dashboard")}{link("Projects")}{link("Settings")}</nav> }.into_any()
    })
}
// </sidebar>

// <sides>
fn sides() -> impl IntoView {
    stage("hitbox-sides-switch", false, || {
        view! {
            <div class="flex flex-wrap gap-4">
                {target("hitbox-l-4", "Left")}
                {target("hitbox-t-4", "Top")}
                {target("hitbox-b-4", "Bottom")}
                {target("hitbox-r-4", "Right")}
            </div>
        }
        .into_any()
    })
}
// </sides>
