use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::hint::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "hint",
    group: "Feedback",
    title: "Hint",
    icon: crate::icons::NAV_HINT,
    summary: "A one-line note that shows beside a control on hover or keyboard focus, positioned in place with no portal and no delay.",
    intro: "A hint is a one-line note with an arrow that appears beside a control on hover or focus. It is positioned with CSS inside its own wrapper, with no portal or delay, for a toolbar or form with space around it. Inside a parent that hides its overflow, such as a scrolling table, use a Tooltip, which renders in the top layer. Content people click belongs in a Popover.",
    file: "src/ui/hint.rs",
    source: include_str!("../ui/hint.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::button::Variant;
use crate::ui::hint::*;

view! {
    <Hint>
        <HintTrigger variant=Variant::Outline>"Hover"</HintTrigger>
        <HintContent>"This is a hint"</HintContent>
    </Hint>
}"#,
    a11y: "HintTrigger renders a button and points `aria-describedby` at HintContent, which has `role=\"tooltip\"`. The note is the control's description, not its name, so an icon button still needs an `aria-label`. Focus opens the hint and blur closes it. Escape closes it without moving focus or the pointer, and the pointer can cross from the trigger onto the note and back without closing it. The content is only in the DOM while it shows.",
    keys: &[
        ("Tab", "Moves focus to the trigger, which opens the hint, or on from it, which closes the hint."),
        ("Shift+Tab", "Moves focus back to the trigger, which opens the hint, or away from it, which closes the hint."),
        ("Esc", "Closes an open hint, whether focus or the pointer opened it. Focus stays where it is."),
    ],
    demos: &[
        ("controlled", "Controlled", "A secondary button with a hint, and below it an outline button that shows or hides that hint by flipping the same open signal. Hover and focus still work, because they write to that signal too. Control the hint when something besides the pointer should show it, such as a failed check on a field or a step in an onboarding tour."),
        ("positions", "Positions", "Four buttons, each with `placement` set to a different side: left, top, bottom and right. Top is the default. Nothing flips the note when it runs out of room, so pick the side that has space, such as bottom for a button at the top of a panel, or right for the first button in a row."),
        ("long_note", "Long note", "An Archive project button whose note runs to two sentences, about what archiving does and where to undo it. HintContent gets `w-60` and `min-w-0`, so the note wraps at 240 pixels instead of running on in one line. Use it when a control needs a sentence about its consequences, and move anything people click into a Popover."),
    ],
    demo_source: include_str!("hint.rs"),
    render,
    api: &[
        (
            "Hint",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Shows the note, when you keep the state."),
                ("placement", "HintPlacement", "Top", "`Top`, `Bottom`, `Left` or `Right`."),
                ("gutter", "String", "\"10px\"", "The space between the trigger and the note."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("HintTrigger", &[("variant", "Variant", "Default", "The button's look."), ("size", "Size", "Md", "The button's size."), ("class", "String", "\"\"", "Extra classes.")]),
        ("HintContent", &[("class", "String", "\"\"", "Extra classes, such as a width for a long note.")]),
    ],
};

demos!(hero, controlled, positions, long_note);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Hint>
            <HintTrigger variant=Variant::Outline>"Hover"</HintTrigger>
            <HintContent>"This is a hint"</HintContent>
        </Hint>
    }
}
// </hero>

// <controlled>
fn controlled() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <div class="flex w-full max-w-md flex-col items-center gap-6">
            <Hint open=open>
                <HintTrigger variant=Variant::Secondary>"Hover or focus to show the hint"</HintTrigger>
                <HintContent>"Controlled by the button below."</HintContent>
            </Hint>
            <Button variant=Variant::Outline on:click=move |_| open.update(|open| *open = !*open)>
                {move || if open.get() { "Hide hint" } else { "Show hint" }}
            </Button>
        </div>
    }
}
// </controlled>

// <positions>
fn positions() -> impl IntoView {
    view! {
        <div class="flex flex-wrap justify-center gap-2">
            <Hint placement=HintPlacement::Left>
                <HintTrigger variant=Variant::Outline>"Left"</HintTrigger>
                <HintContent>"Hint on the left"</HintContent>
            </Hint>
            <Hint placement=HintPlacement::Top>
                <HintTrigger variant=Variant::Outline>"Top"</HintTrigger>
                <HintContent>"Hint above"</HintContent>
            </Hint>
            <Hint placement=HintPlacement::Bottom>
                <HintTrigger variant=Variant::Outline>"Bottom"</HintTrigger>
                <HintContent>"Hint below"</HintContent>
            </Hint>
            <Hint placement=HintPlacement::Right>
                <HintTrigger variant=Variant::Outline>"Right"</HintTrigger>
                <HintContent>"Hint on the right"</HintContent>
            </Hint>
        </div>
    }
}
// </positions>

// <long_note>
fn long_note() -> impl IntoView {
    view! {
        <Hint class="w-fit">
            <HintTrigger variant=Variant::Outline>"Archive project"</HintTrigger>
            <HintContent class="w-60 min-w-0">
                "Archived projects leave your list and stop syncing. You can restore one from Settings at any time."
            </HintContent>
        </Hint>
    }
}
// </long_note>
