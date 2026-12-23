use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::icon::Icon;
use crate::ui::select::Select;
use crate::ui::switch::Switch;
use crate::ui::tooltip::*;
use leptos::prelude::*;

const SAVE: &str = "M15.2 3a2 2 0 0 1 1.4.6l3.8 3.8a2 2 0 0 1 .6 1.4V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM17 21v-7a1 1 0 0 0-1-1H8a1 1 0 0 0-1 1v7M7 3v4a1 1 0 0 0 1 1h7";

pub const DOC: Doc = Doc {
    slug: "tooltip",
    group: "Overlays",
    title: "Tooltip",
    icon: crate::icons::NAV_TOOLTIP_BUBBLE,
    summary: "A short label that shows on hover and keyboard focus, for an icon button whose action isn't written on screen.",
    intro: "A tooltip is a short label that appears beside a control on hover or keyboard focus and goes away when the pointer or focus moves on. Reach for it when a control doesn't say what it does, such as an icon-only button in a toolbar, or to show the keyboard shortcut behind it. When people need to move into the content or read more than a line, use a Hover Card. Anything they have to click belongs in a Popover.",
    file: "src/ui/tooltip.rs",
    source: include_str!("../ui/tooltip.rs"),
    depends: &["button", "hover-card"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::tooltip::*;

view! {
    <Tooltip>
        <TooltipTrigger variant=Variant::Outline>"Hover"</TooltipTrigger>
        <TooltipContent>"Add to library"</TooltipContent>
    </Tooltip>
}"#,
    a11y: "The tooltip has `role=\"tooltip\"`, and while it's open the trigger's `aria-describedby` points at it, so a screen reader reads its text after the trigger's own name. Keyboard focus opens it at once and Escape closes it. The tooltip only describes the trigger, so an icon-only button still needs a name of its own, such as an `aria-label`.",
    keys: &[
        ("Tab", "Opens or closes the tooltip without delay."),
        ("Esc", "If open, closes the tooltip without delay."),
        ("Enter / Space", "When focus is on the trigger, activates it and closes the tooltip."),
    ],
    demos: &[
        ("animated", "Animated", "Let the first tooltip open, then move to Rotate. Choose which axes the Rotate tooltip follows."),
        ("shared_motion", "Shared motion", "Move between the toolbar buttons to see the tooltip resize and glide. Change its hover delays or turn off the arrow's glide."),
        ("sides", "Sides", "Four buttons, left, top, bottom and right, each show Add to library on that side. `side` on TooltipContent picks it, `Top` by default. Pin a side when the default would cover what someone is working on, such as the first row of a table under a toolbar. When there isn't room, the tooltip flips to the opposite side."),
        ("keyboard", "Keyboard", "An icon-only save button whose `aria-label` is Save Changes, with a tooltip that repeats the name beside an S in a key cap. Use this to advertise a shortcut on a toolbar button. The key cap is only text, so register the key handler yourself."),
        ("disabled", "Disabled", "A disabled button takes no pointer or focus events, so it sits inside a span that acts as the trigger: TooltipTrigger without a `variant`. The span has `role=\"button\"`, `aria-disabled` and a place in the tab order, so hovering it or tabbing to it shows This feature is currently unavailable, and a screen reader announces that reason as its description."),
        ("rtl", "RTL", "Add to library in Arabic, inside a wrapper with `dir` set to `rtl`. The first row picks physical sides, which stay put whatever the language. The second uses `InlineStart` and `InlineEnd`, which follow the reading direction, so the start of the line opens on the right."),
    ],
    demo_source: include_str!("tooltip.rs"),
    render,
    api: &[
        (
            "TooltipGroup",
            &[
                ("open_delay", "Signal<u64>", "0", "Milliseconds before the first hovered tooltip opens."),
                ("close_delay", "Signal<u64>", "300", "Milliseconds the group waits for a neighboring tooltip."),
                ("animate_arrow", "Signal<bool>", "true", "Lets the arrow glide with the surface."),
            ],
        ),
        (
            "Tooltip",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("delay", "u64", "0", "Milliseconds the pointer rests before it opens. Focus opens it at once."),
                ("close_delay", "u64", "0", "Milliseconds before it closes once the pointer leaves."),
                ("cursor_follow", "MaybeProp<CursorFollow>", "Off", "Which axes follow the pointer: `Off`, `Both`, `X` or `Y`."),
            ],
        ),
        (
            "TooltipTrigger",
            &[
                ("variant", "Option<Variant>", "None", "Draws it as a Button with this look; without one it is a focusable span."),
                ("size", "Size", "Md", "The button's size."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "TooltipContent",
            &[
                ("side", "Side", "Top", "`Top`, `Bottom`, `Left`, `Right`, `InlineStart` or `InlineEnd`."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
    ],
};

demos!(hero, animated, shared_motion, sides, keyboard, disabled, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline>"Hover"</TooltipTrigger>
            <TooltipContent>
                <p>"Add to library"</p>
            </TooltipContent>
        </Tooltip>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let cursor_follow = RwSignal::new(CursorFollow::Both);
    view! {
        <div class="grid max-w-full justify-items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <label for="tooltip-cursor-follow" class="text-sm font-medium">"Follow pointer"</label>
                <Select id="tooltip-cursor-follow" label="Follow pointer" class="min-w-24"
                    on_change=move |value: String| cursor_follow.set(match value.as_str() {
                        "x" => CursorFollow::X,
                        "y" => CursorFollow::Y,
                        "off" => CursorFollow::Off,
                        _ => CursorFollow::Both,
                    })>
                    <option value="both">"Both axes"</option>
                    <option value="x">"Horizontal"</option>
                    <option value="y">"Vertical"</option>
                    <option value="off">"Off"</option>
                </Select>
            </div>
            <div class="flex flex-wrap gap-2">
                <Tooltip animated=true delay=350>
                    <TooltipTrigger variant=Variant::Outline>"Crop"</TooltipTrigger>
                    <TooltipContent>"Change the framing"</TooltipContent>
                </Tooltip>
                <Tooltip animated=true delay=350 cursor_follow=cursor_follow>
                    <TooltipTrigger variant=Variant::Outline>"Rotate"</TooltipTrigger>
                    <TooltipContent>"Turn the image clockwise"</TooltipContent>
                </Tooltip>
            </div>
        </div>
    }
}
// </animated>

// <shared_motion>
fn shared_motion() -> impl IntoView {
    let open_delay = RwSignal::new(0_u64);
    let close_delay = RwSignal::new(300_u64);
    let animate_arrow = RwSignal::new(true);
    view! {
        <div class="grid max-w-full justify-items-center gap-4">
            <div class="flex flex-wrap justify-center gap-3">
                <label class="grid gap-1.5 text-xs font-medium">
                    "Open delay (ms)"
                    <input type="number" min="0" max="2000" step="50" value="0" class="w-24 rounded-control border border-input bg-input/30 px-2 py-1 text-sm"
                        on:input=move |event| { if let Ok(ms) = event_target_value(&event).parse::<u64>() { open_delay.set(ms.min(2000)); } } />
                </label>
                <label class="grid gap-1.5 text-xs font-medium">
                    "Close delay (ms)"
                    <input type="number" min="0" max="2000" step="50" value="300" class="w-24 rounded-control border border-input bg-input/30 px-2 py-1 text-sm"
                        on:input=move |event| { if let Ok(ms) = event_target_value(&event).parse::<u64>() { close_delay.set(ms.min(2000)); } } />
                </label>
                <label class="grid justify-items-start gap-1.5 text-xs font-medium">
                    "Glide arrow"
                    <Switch checked=animate_arrow on_checked_change=move |checked| animate_arrow.set(checked) />
                </label>
            </div>
            <TooltipGroup open_delay=open_delay close_delay=close_delay animate_arrow=animate_arrow>
                <div class="flex flex-wrap justify-center gap-1" role="group" aria-label="Messaging tools">
                    <Tooltip animated=true>
                        <TooltipTrigger variant=Variant::Outline>"Copy link"</TooltipTrigger>
                        <TooltipContent>"Copy a link to this message"</TooltipContent>
                    </Tooltip>
                    <Tooltip animated=true>
                        <TooltipTrigger variant=Variant::Outline>"Pin"</TooltipTrigger>
                        <TooltipContent>"Pin message"</TooltipContent>
                    </Tooltip>
                    <Tooltip animated=true>
                        <TooltipTrigger variant=Variant::Outline>"Schedule"</TooltipTrigger>
                        <TooltipContent>"Schedule this message for later"</TooltipContent>
                    </Tooltip>
                </div>
            </TooltipGroup>
        </div>
    }
}
// </shared_motion>

// <sides>
fn sides() -> impl IntoView {
    let sides = [(Side::Left, "left"), (Side::Top, "top"), (Side::Bottom, "bottom"), (Side::Right, "right")];
    view! {
        <div class="flex flex-wrap justify-center gap-2">
            {sides
                .map(|(side, name)| {
                    view! {
                        <Tooltip>
                            <TooltipTrigger variant=Variant::Outline class="capitalize">{name}</TooltipTrigger>
                            <TooltipContent side=side>
                                <p>"Add to library"</p>
                            </TooltipContent>
                        </Tooltip>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sides>

// <keyboard>
fn keyboard() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger variant=Variant::Outline size=Size::Icon attr:aria-label="Save Changes">
                <Icon d=SAVE />
            </TooltipTrigger>
            <TooltipContent>
                "Save Changes"
                <kbd
                    data-slot="kbd"
                    class="inline-flex h-5 min-w-5 items-center justify-center rounded-sm bg-background/20 px-1 font-sans text-xs font-medium text-background"
                >
                    "S"
                </kbd>
            </TooltipContent>
        </Tooltip>
    }
}
// </keyboard>

// <disabled>
fn disabled() -> impl IntoView {
    view! {
        <Tooltip>
            <TooltipTrigger attr:role="button" attr:aria-disabled="true">
                <Button variant=Variant::Outline disabled=true>"Disabled"</Button>
            </TooltipTrigger>
            <TooltipContent>
                <p>"This feature is currently unavailable"</p>
            </TooltipContent>
        </Tooltip>
    }
}
// </disabled>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let physical = [
        (Side::Left, lang.text("يسار", "שמאל")),
        (Side::Top, lang.text("أعلى", "למעלה")),
        (Side::Bottom, lang.text("أسفل", "למטה")),
        (Side::Right, lang.text("يمين", "ימין")),
    ];
    let logical = [
        (Side::InlineStart, lang.text("بداية السطر", "תחילת השורה")),
        (Side::InlineEnd, lang.text("نهاية السطر", "סוף השורה")),
    ];
    let row = move |sides: &[(Side, &'static str)]| {
        sides
            .iter()
            .map(|&(side, label)| {
                view! {
                    <Tooltip>
                        <TooltipTrigger variant=Variant::Outline>{label}</TooltipTrigger>
                        <TooltipContent side=side>
                            <p>{lang.text("أضف إلى المكتبة", "הוספה לספרייה")}</p>
                        </TooltipContent>
                    </Tooltip>
                }
            })
            .collect_view()
    };
    view! {
        <div class="grid gap-4" dir="rtl" lang=lang.code()>
            <div class="flex flex-wrap justify-center gap-2">{row(&physical)}</div>
            <div class="flex flex-wrap justify-center gap-2">{row(&logical)}</div>
        </div>
    }
}
// </rtl>
