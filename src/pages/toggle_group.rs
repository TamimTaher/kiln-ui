use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, BOLD, ITALIC, UNDERLINE};
use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupItem};
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "toggle-group",
    group: "Selection",
    title: "Toggle Group",
    icon: crate::icons::NAV_TOGGLE_GROUP,
    summary: "Toggle buttons grouped into one toolbar control, with one pressed at a time or several, and arrow keys between them.",
    intro: "A toggle group is a row of toggle buttons that act as one control: text alignment, where one is pressed at a time, or bold, italic and underline, where several can be. It belongs in a toolbar or above a list, where a form control would look out of place. For a required choice in a form, with a visible label on every option, use a Radio Group. For one button on its own that stays pressed, use a Toggle.",
    file: "src/ui/toggle_group.rs",
    source: include_str!("../ui/toggle_group.rs"),
    depends: &["toggle"],
    extra_files: &[
        ("src/ui/toggle_group_motion.css", include_str!("../ui/toggle_group_motion.css")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
        ("src/ui/motion_highlight.rs", include_str!("../ui/motion_highlight.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::icons::{Icon, BOLD, ITALIC, UNDERLINE};
use crate::ui::toggle::ToggleVariant;
use crate::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

view! {
    <ToggleGroup label="Text formatting" multiple=true variant=ToggleVariant::Outline>
        <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
        <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
        <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
    </ToggleGroup>
}"#,
    a11y: "The group has the group role, and every item is a button with `aria-pressed`, whether one or several can be pressed. The group is one stop in the tab order, and the arrow keys follow its orientation: Left and Right in a horizontal group (flipped in right-to-left text), Up and Down in a vertical one, wrapping at the ends. Give an icon-only item a `label`, and give the group one too.",
    keys: &[
        ("Tab", "Moves focus into the group, to the item that last had focus or else the first one, and the next Tab leaves the group."),
        ("Space", "Presses or releases the focused item."),
        ("Enter", "Presses or releases the focused item."),
        ("Arrow Right", "In a horizontal group, moves focus to the next item, and from the last one back to the first."),
        ("Arrow Left", "In a horizontal group, moves focus to the previous item, and from the first one to the last."),
        ("Arrow Down", "In a vertical group, moves focus to the next item, and from the last one back to the first."),
        ("Arrow Up", "In a vertical group, moves focus to the previous item, and from the first one to the last."),
        ("Home", "Moves focus to the first item."),
        ("End", "Moves focus to the last item."),
    ],
    demos: &[
        ("animated", "Animated", "Single selection moves one surface between options. Multiple selection grows a surface behind each pressed item."),
        ("animated_vertical", "Animated spacing and orientation", "Adjacent pressed items share a fill across a small gap. The outlined group moves a single surface between positions."),
        ("outline", "Outline", "A two-button filter, All and Missed, like the one above a call log, with `variant` set to `Outline` and All pressed to start. Only one can be pressed at a time, and pressing it again releases it, leaving neither. Use the outline when the group sits on a plain surface and needs an edge to read as one control."),
        ("sizes", "Sizes", "Two rows of the same four positions, Top, Bottom, Left and Right, with Top pressed in each. The first row sets `size` to `Sm` on the group and the second leaves it at the default `Md`, and every item follows its group."),
        ("spacing", "Spacing", "Compare two outlined groups. With `spacing` set to 2, each button has its own border. With `spacing` set to 0, the buttons share their borders and only the ends have rounded corners."),
        ("vertical", "Vertical", "Bold, italic and underline stacked in a column, with `vertical` set, a spacing of 1, and bold and italic pressed to start. Several can be on at once, the way text styles combine. Use a column for a narrow tool palette beside a canvas, where Up and Down move between the items."),
        ("disabled", "Disabled", "The same three formatting buttons with `disabled` on the group, so every item fades and ignores clicks. Use it while formatting can't apply, such as in a read-only document, so the toolbar keeps its layout. To retire one action only, disable that item and leave the rest working."),
        ("font_weight_selector", "Font weight selector", "Four tiles, Light, Normal, Medium and Bold, each showing Aa in its weight, with a line under them naming the Tailwind class for the pressed one. The group is controlled, with `size` set to `Lg`, and its change handler falls back to Normal when the pressed tile is clicked again, so a weight is always chosen."),
        ("rtl", "RTL", "Switch between list, grid, and cards in Arabic or Hebrew. List starts pressed at the right end of the row, and arrow keys follow the reading direction."),
    ],
    demo_source: include_str!("toggle_group.rs"),
    render,
    api: &[
        (
            "ToggleGroup",
            &[
                ("default_value", "&'static [&'static str]", "&[]", "The values pressed at the start."),
                ("value", "Option<Signal<Vec<String>>>", "None", "The pressed values, when you keep them."),
                ("on_value_change", "Option<Callback<Vec<String>>>", "None", "Runs with the pressed values after each press."),
                ("animated", "bool", "false", "Moves a single selection surface or grows each pressed item."),
                ("multiple", "bool", "false", "Several items can be pressed at once."),
                ("variant", "ToggleVariant", "Default", "Applies to every item."),
                ("size", "ToggleSize", "Md", "Applies to every item."),
                ("spacing", "u8", "2", "The gap in spacing steps. At 0 the items join into one bar."),
                ("vertical", "bool", "false", "Stacks the items."),
                ("disabled", "MaybeProp<bool>", "false", "Disables every item."),
                ("label", "Option<String>", "None", "Names the group."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "ToggleGroupItem",
            &[
                ("value", "String", "", "What the group reports while it is pressed."),
                ("disabled", "MaybeProp<bool>", "false", "Disables this item only."),
                ("label", "Option<String>", "None", "Its accessible name, for an icon-only item."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
    ],
};

demos!(hero, animated, animated_vertical, outline, sizes, spacing, vertical, disabled, font_weight_selector, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" multiple=true variant=ToggleVariant::Outline>
            <ToggleGroupItem value="bold" label="Bold">
                <Icon d=BOLD />
            </ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic">
                <Icon d=ITALIC />
            </ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline">
                <Icon d=UNDERLINE />
            </ToggleGroupItem>
        </ToggleGroup>
    }
}
// </hero>

// <outline>
fn outline() -> impl IntoView {
    view! {
        <ToggleGroup default_value=&["all"] variant=ToggleVariant::Outline>
            <ToggleGroupItem value="all">"All"</ToggleGroupItem>
            <ToggleGroupItem value="missed">"Missed"</ToggleGroupItem>
        </ToggleGroup>
    }
}
// </outline>

// <sizes>
fn sizes() -> impl IntoView {
    view! {
        <div class="flex w-fit flex-col items-center gap-4">
            <ToggleGroup default_value=&["top"] size=ToggleSize::Sm variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
                <ToggleGroupItem value="left">"Left"</ToggleGroupItem>
                <ToggleGroupItem value="right">"Right"</ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup default_value=&["top"] variant=ToggleVariant::Outline>
                <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
                <ToggleGroupItem value="left">"Left"</ToggleGroupItem>
                <ToggleGroupItem value="right">"Right"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
// </sizes>

// <spacing>
fn spacing() -> impl IntoView {
    view! {
        <div class="grid gap-3">
            {[(2, "Spaced positions"), (0, "Joined positions")].map(|(spacing, label)| view! {
                <ToggleGroup label=label default_value=&["top"] size=ToggleSize::Sm spacing=spacing variant=ToggleVariant::Outline>
                    <ToggleGroupItem value="top">"Top"</ToggleGroupItem>
                    <ToggleGroupItem value="bottom">"Bottom"</ToggleGroupItem>
                    <ToggleGroupItem value="left">"Left"</ToggleGroupItem>
                    <ToggleGroupItem value="right">"Right"</ToggleGroupItem>
                </ToggleGroup>
            }).collect_view()}
        </div>
    }
}
// </spacing>

// <vertical>
fn vertical() -> impl IntoView {
    view! {
        <ToggleGroup
            label="Text formatting"
            default_value=&["bold", "italic"]
            multiple=true
            vertical=true
            spacing=1
        >
            <ToggleGroupItem value="bold" label="Bold">
                <Icon d=BOLD />
            </ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic">
                <Icon d=ITALIC />
            </ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline">
                <Icon d=UNDERLINE />
            </ToggleGroupItem>
        </ToggleGroup>
    }
}
// </vertical>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <ToggleGroup label="Text formatting" disabled=true>
            <ToggleGroupItem value="bold" label="Bold">
                <Icon d=BOLD />
            </ToggleGroupItem>
            <ToggleGroupItem value="italic" label="Italic">
                <Icon d=ITALIC />
            </ToggleGroupItem>
            <ToggleGroupItem value="underline" label="Underline">
                <Icon d=UNDERLINE />
            </ToggleGroupItem>
        </ToggleGroup>
    }
}
// </disabled>

// <font_weight_selector>
fn font_weight_selector() -> impl IntoView {
    let (weight, set_weight) = signal("normal".to_string());
    // Clicking the pressed tile again releases it; fall back to Normal.
    let choose = move |pressed: Vec<String>| {
        set_weight.set(pressed.into_iter().next().unwrap_or_else(|| "normal".to_string()))
    };
    let weights = [("light", "Light", "font-light"), ("normal", "Normal", "font-normal"), ("medium", "Medium", "font-medium"), ("bold", "Bold", "font-bold")];
    view! {
        <Field class="w-full max-w-[280px]">
            <FieldLabel>"Font Weight"</FieldLabel>
            <ToggleGroup
                label="Font weight"
                size=ToggleSize::Lg
                variant=ToggleVariant::Outline
                value=Signal::derive(move || vec![weight.get()])
                on_value_change=choose
                class="max-w-full"
            >
                {weights
                    .into_iter()
                    .map(|(value, name, class)| {
                        view! {
                            <ToggleGroupItem value=value label=name class="h-16! w-16 min-w-0! shrink! flex-col rounded-[14px]! px-1!">
                                <span class=format!("text-2xl leading-none {class}")>"Aa"</span>
                                <span class="text-xs text-muted-foreground">{name}</span>
                            </ToggleGroupItem>
                        }
                    })
                    .collect_view()}
            </ToggleGroup>
            <FieldDescription>
                "Use " <code class="rounded-md bg-muted px-1 py-0.5 font-mono">"font-" {weight}</code>
                " to set the font weight."
            </FieldDescription>
        </Field>
    }
}
// </font_weight_selector>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <ToggleGroup default_value=&["list"] variant=ToggleVariant::Outline attr:dir="rtl" attr:lang=lang.code()
            label=lang.text("طريقة العرض", "תצוגה")>
            <ToggleGroupItem value="list">{lang.text("قائمة", "רשימה")}</ToggleGroupItem>
            <ToggleGroupItem value="grid">{lang.text("شبكة", "רשת")}</ToggleGroupItem>
            <ToggleGroupItem value="cards">{lang.text("بطاقات", "כרטיסים")}</ToggleGroupItem>
        </ToggleGroup>
    }
}
// </rtl>

// <animated>
fn animated() -> impl IntoView {
    view! {
        <div class="grid gap-4">
            <ToggleGroup animated=true label="Text alignment" spacing=0 default_value=&["left"]>
                <ToggleGroupItem value="left">"Left"</ToggleGroupItem><ToggleGroupItem value="center">"Center"</ToggleGroupItem><ToggleGroupItem value="right">"Right"</ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup animated=true multiple=true label="Text formatting" spacing=0>
                <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem><ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem><ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
// </animated>

// <animated_vertical>
fn animated_vertical() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-start justify-center gap-6">
            <ToggleGroup animated=true multiple=true vertical=true size=ToggleSize::Sm spacing=2 label="Stacked text formatting" default_value=&["bold", "italic"]>
                <ToggleGroupItem value="bold" label="Bold"><Icon d=BOLD /></ToggleGroupItem>
                <ToggleGroupItem value="italic" label="Italic"><Icon d=ITALIC /></ToggleGroupItem>
                <ToggleGroupItem value="underline" label="Underline"><Icon d=UNDERLINE /></ToggleGroupItem>
            </ToggleGroup>
            <ToggleGroup animated=true variant=ToggleVariant::Outline size=ToggleSize::Lg spacing=3 label="Grouped alignment" default_value=&["center"]>
                <ToggleGroupItem value="left">"Left"</ToggleGroupItem>
                <ToggleGroupItem value="center">"Center"</ToggleGroupItem>
                <ToggleGroupItem value="right">"Right"</ToggleGroupItem>
            </ToggleGroup>
        </div>
    }
}
// </animated_vertical>
