use crate::site::Doc;
use crate::ui::kbd::{Kbd, KbdGroup};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "kbd",
    group: "Typography",
    title: "Kbd",
    icon: crate::icons::NAV_KBD,
    summary: "Key caps for keyboard shortcuts: one key or a whole chord, on a button, in a tooltip or beside a search field.",
    intro: "Kbd draws a key as a small cap, the way a shortcut is printed in a menu or on a help page: ⌘ K beside a search field, a return key on a dialog's confirm button. It only shows the key. Listening for the shortcut is your code's job, and the cap takes no clicks or focus. To list many shortcuts with what each does, use a Keyboard Table.",
    file: "src/ui/kbd.rs",
    source: include_str!("../ui/kbd.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::kbd::{Kbd, KbdGroup};

// Kbd is one key. KbdGroup keeps the keys of a chord on one line, with
// anything you put between them, such as a plus sign.
view! {
    <p>
        "Press " <Kbd>"/"</Kbd> " to search, or "
        <KbdGroup><Kbd>"Ctrl"</Kbd><span>"+"</span><Kbd>"K"</Kbd></KbdGroup>
        " for commands."
    </p>
}"#,
    a11y: "Kbd and KbdGroup render a kbd element, the HTML for keyboard input, which has no role, so a screen reader reads the keys as part of the text around them. A cap ignores the pointer and takes no focus. KbdGroup sets dir=\"ltr\", so a chord keeps the order it's pressed in on a right-to-left page. A cap can't tell anyone that a control has a shortcut: put aria-keyshortcuts on the button or menu item the keys trigger, and aria-hidden on the caps when they only repeat it, as the Button and Dropdown menu demos do.",
    keys: &[],
    demos: &[
        ("group", "Group", "A line of help text with Ctrl + B and Ctrl + K as two caps in one KbdGroup, so they stay together inside the sentence. Each cap holds a whole chord, plus sign included. Use a group for shortcuts in running text, and put a word between chords that are alternatives."),
        ("button", "Button", "An outline Accept button with a return-key cap after its label, marked data-icon=\"inline-end\" so the button trims its end padding as it does for a trailing icon. The cap is aria-hidden and the button reports Enter in aria-keyshortcuts, so it's named Accept."),
        ("tooltip", "Tooltip", "Save and Print are plain buttons, and their shortcuts live in the tooltips: S after Save Changes, and Ctrl and P as a KbdGroup after Print Document. Inside a tooltip the cap turns translucent on its color. Move the key into a tooltip when the button's label should stay short."),
        ("dropdown_menu", "Dropdown menu", "An Edit menu with Undo, Redo, Copy and Paste, each with its chord in a KbdGroup pushed to the inline end with ms-auto. Each item reports its keys in aria-keyshortcuts and hides the caps, so it's named by its word alone."),
        ("input_group", "Input group", "A search field with a magnifying glass at the start and ⌘ and K as two caps in an InputGroupAddon at the inline end. Use that slot when the shortcut focuses the field or opens a command palette, and keep the placeholder for what to type."),
        ("rtl", "RTL", "Read the shortcut description in Arabic or Hebrew. The grouped keycaps keep the order in which the keys are pressed."),
    ],
    demo_source: include_str!("kbd.rs"),
    render,
    api: &[
        ("Kbd", &[("class", "String", "\"\"", "Extra classes."), ("children", "Children", "—", "The key: a character, a word or an icon.")]),
        ("KbdGroup", &[("class", "String", "\"\"", "Extra classes."), ("children", "Children", "—", "The keys, and anything between them.")]),
    ],
};

demos!(hero, group, button, tooltip, dropdown_menu, input_group, rtl);

/// ⌘ ⇧ ⌥ ⌃, then Ctrl + B.
fn modifiers() -> impl IntoView {
    view! {
        <KbdGroup>
            <Kbd>"⌘"</Kbd>
            <Kbd>"⇧"</Kbd>
            <Kbd>"⌥"</Kbd>
            <Kbd>"⌃"</Kbd>
        </KbdGroup>
        <KbdGroup>
            <Kbd>"Ctrl"</Kbd>
            <span>"+"</span>
            <Kbd>"B"</Kbd>
        </KbdGroup>
    }
}

// <hero>
fn hero() -> impl IntoView {
    view! { <div class="flex flex-col items-center gap-4">{modifiers()}</div> }
}
// </hero>

// <group>
fn group() -> impl IntoView {
    view! {
        <div class="flex flex-col items-center gap-4">
            <p class="text-sm text-muted-foreground">
                "Use "
                <KbdGroup>
                    <Kbd>"Ctrl + B"</Kbd>
                    <Kbd>"Ctrl + K"</Kbd>
                </KbdGroup>
                " to open the command palette"
            </p>
        </div>
    }
}
// </group>

// <button>
fn button() -> impl IntoView {
    use crate::ui::button::{Button, Variant};
    // The cap repeats the shortcut the button reports, so it's hidden from
    // assistive tech and the button is named Accept.
    view! {
        <Button attr:aria-keyshortcuts="Enter" variant=Variant::Outline>
            "Accept "
            <span aria-hidden="true" class="flex translate-x-0.5" data-icon="inline-end">
                <Kbd>"⏎"</Kbd>
            </span>
        </Button>
    }
}
// </button>

// <tooltip>
fn tooltip() -> impl IntoView {
    use crate::ui::button::Variant;
    use crate::ui::button_group::ButtonGroup;
    use crate::ui::tooltip::{Tooltip, TooltipContent, TooltipTrigger};
    view! {
        <div class="flex flex-wrap gap-4">
            <ButtonGroup>
                <Tooltip>
                    <TooltipTrigger variant=Variant::Outline>"Save"</TooltipTrigger>
                    <TooltipContent>"Save Changes " <Kbd>"S"</Kbd></TooltipContent>
                </Tooltip>
                <Tooltip>
                    <TooltipTrigger variant=Variant::Outline>"Print"</TooltipTrigger>
                    <TooltipContent>
                        "Print Document "
                        <KbdGroup>
                            <Kbd>"Ctrl"</Kbd>
                            <Kbd>"P"</Kbd>
                        </KbdGroup>
                    </TooltipContent>
                </Tooltip>
            </ButtonGroup>
        </div>
    }
}
// </tooltip>

// <dropdown_menu>
fn dropdown_menu() -> impl IntoView {
    use crate::ui::dropdown_menu::{DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuSeparator, DropdownMenuTrigger};
    // The caps repeat what aria-keyshortcuts reports, so they're hidden from
    // assistive tech and each item is named by its word alone.
    let item = |label: &'static str, shortcut: &'static str, keys: &'static [&'static str]| {
        view! {
            <DropdownMenuItem attr:aria-keyshortcuts=shortcut>
                {label}
                <KbdGroup attr:aria-hidden="true" class="ms-auto">
                    {keys.iter().map(|k| view! { <Kbd>{*k}</Kbd> }).collect_view()}
                </KbdGroup>
            </DropdownMenuItem>
        }
    };
    view! {
        <DropdownMenu>
            <DropdownMenuTrigger>"Edit"</DropdownMenuTrigger>
            <DropdownMenuContent class="w-48">
                {item("Undo", "Control+Z", &["Ctrl", "Z"])}
                {item("Redo", "Control+Shift+Z", &["Ctrl", "Shift", "Z"])}
                <DropdownMenuSeparator />
                {item("Copy", "Control+C", &["Ctrl", "C"])}
                {item("Paste", "Control+V", &["Ctrl", "V"])}
            </DropdownMenuContent>
        </DropdownMenu>
    }
}
// </dropdown_menu>

// <input_group>
fn input_group() -> impl IntoView {
    use crate::ui::icon::Icon;
    use crate::ui::input_group::{AddonAlign, InputGroup, InputGroupAddon, InputGroupInput};
    view! {
        <div class="flex w-full min-w-0 max-w-xs flex-col gap-6">
            <InputGroup>
                <InputGroupInput attr:placeholder="Search..." attr:r#type="search" />
                <InputGroupAddon>
                    <Icon d=crate::icons::SEARCH />
                </InputGroupAddon>
                <InputGroupAddon align=AddonAlign::InlineEnd>
                    <Kbd>"⌘"</Kbd>
                    <Kbd>"K"</Kbd>
                </InputGroupAddon>
            </InputGroup>
        </div>
    }
}
// </input_group>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <div class="flex flex-col items-center gap-4" dir="rtl">
            <KbdGroup>
                <Kbd>"⌘"</Kbd><Kbd>"⇧"</Kbd><Kbd>"⌥"</Kbd><Kbd>"⌃"</Kbd>
            </KbdGroup>
            <p class="flex flex-wrap items-center justify-center gap-2 text-sm">
                {lang.text("اختصار الخط العريض", "קיצור להדגשת טקסט")}
                <KbdGroup><Kbd>"Ctrl"</Kbd><span>"+"</span><Kbd>"B"</Kbd></KbdGroup>
            </p>
        </div>
    }
}
// </rtl>
