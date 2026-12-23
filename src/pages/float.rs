use crate::icons::*;
use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::float::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "float",
    group: "Layout",
    title: "Float",
    icon: crate::icons::NAV_FLOAT,
    summary: "Pin a count, a status dot or a remove button to a corner or edge of another element, at one of nine placements.",
    intro: "Float pins a small element to a corner or edge of its parent, centered on that spot so half of it hangs outside: the unread count on a bell button, a status dot on an avatar, a remove button on a photo. It is a positioned div and nothing more, with no state and nothing to open. For the count itself, put a Badge inside the Float. For a hint that appears on hover, use a Tooltip.",
    file: "src/ui/float.rs",
    source: include_str!("../ui/float.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::badge::*;
use crate::ui::float::*;

view! {
    <div class="relative inline-flex">
        <Button attr:aria-label="Notifications, 9+ unread">/* bell */</Button>
        <Float attr:aria-hidden="true"><Badge pill=true size=BadgeSize::Sm>"9+"</Badge></Float>
    </div>
}"#,
    a11y: "Float is a plain div with no role, so a screen reader reads its content where it sits in the page, after the control it decorates and with nothing tying the two together. Put what the marker says into the control's own name, such as an `aria-label` of Notifications, 9+ unread on the bell button, and set `aria-hidden=\"true\"` on the Float so the count isn't read twice. A Float that holds a control, such as a remove button on a photo, is the exception: that button needs a label of its own and stays in the tab order.",
    keys: &[],
    demos: &[
        ("placement", "Placement", "Nine boxes, each labeled with the placement it shows, from top-start to bottom-end, with a badge reading 3 on that spot. Every placement centers the marker on its corner or edge, so half of it hangs outside the box. Pick `TopEnd`, the default, for a count, and `BottomEnd` for a status dot on an avatar."),
        ("remove", "Remove button", "Three assignees' avatars, each with a small round button on its top-end corner that takes that person off the list. Here the Float holds a real control, so it keeps no `aria-hidden` and each button has its own `aria-label`, such as Remove @shadcn. Use it for selected people, upload previews or attached files."),
    ],
    demo_source: include_str!("float.rs"),
    render,
    api: &[(
        "Float",
        &[
            ("placement", "FloatPlacement", "TopEnd", "The corner or edge, from `TopStart` to `BottomEnd`."),
            ("class", "String", "\"\"", "Extra classes."),
        ],
    )],
};

demos!(hero, placement, remove);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="relative inline-flex">
            <Button attr:aria-label="Notifications, 9+ unread" size=Size::IconLg variant=Variant::Outline>
                <Icon d=BELL />
            </Button>
            <Float attr:aria-hidden="true">
                <Badge pill=true size=BadgeSize::Sm>"9+"</Badge>
            </Float>
        </div>
    }
}
// </hero>

// <placement>
fn placement() -> impl IntoView {
    use FloatPlacement::*;
    let placements = [TopStart, TopCenter, TopEnd, MiddleStart, MiddleCenter, MiddleEnd, BottomStart, BottomCenter, BottomEnd];
    view! {
        <div class="grid grid-cols-3 gap-4">
            {placements
                .map(|placement| {
                    view! {
                        <div class="flex flex-col items-center justify-center gap-2">
                            <span class="text-xs text-muted-foreground">{placement.name()}</span>
                            <div class="relative size-16 rounded-[10px] border bg-muted/30">
                                <Float placement=placement><Badge>"3"</Badge></Float>
                            </div>
                        </div>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </placement>

// <remove>
fn remove() -> impl IntoView {
    let people = || vec!["shadcn", "evilrabbit", "leerob"];
    let assignees = RwSignal::new(people());
    let group = NodeRef::<leptos::html::Div>::new();
    view! {
        <div node_ref=group aria-label="Assignees" class="flex items-center gap-4 outline-none" role="group" tabindex="-1">
            <For each=move || assignees.get() key=|handle| *handle let:handle>
                <div class="relative inline-flex">
                    <span data-slot="avatar" class="relative flex size-10 shrink-0 overflow-hidden rounded-full">
                        <img alt=format!("@{handle}") class="aspect-square size-full" src=format!("https://github.com/{handle}.png") />
                    </span>
                    <Float>
                        <Button
                            attr:aria-label=format!("Remove @{handle}")
                            pill=true
                            size=Size::IconXs
                            variant=Variant::Secondary
                            on:click=move |_| {
                                assignees.update(|list| list.retain(|p| *p != handle));
                                // The pressed button goes away with its avatar, so keep focus nearby.
                                if let Some(group) = group.get() {
                                    let _ = group.focus();
                                }
                            }
                        >
                            <Icon d=X />
                        </Button>
                    </Float>
                </div>
            </For>
            <Show when=move || assignees.with(Vec::is_empty)>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| assignees.set(people())>"Reset"</Button>
            </Show>
        </div>
    }
}
// </remove>
