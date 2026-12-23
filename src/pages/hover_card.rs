use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::Variant;
use crate::ui::hover_card::*;
use crate::ui::icon::Icon;
use crate::ui::select::Select;
use leptos::prelude::*;

const EXTERNAL_LINK: &str = "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6";

pub const DOC: Doc = Doc {
    slug: "hover-card",
    group: "Overlays",
    title: "Hover Card",
    icon: crate::icons::NAV_HOVER_CARD,
    summary: "A card that opens while the pointer rests on a link, such as the profile behind a username, with open and close delays.",
    intro: "A hover card is a small preview that opens while the pointer rests on a link, such as the handle, bio and join date behind a username. It opens after a short delay you can tune and stays up while the pointer moves into it, so people can read the card and select its text. For a few words on an icon button, use a Tooltip. When the panel has to open from a click or a tap, or holds controls people must reach, use a Popover.",
    file: "src/ui/hover_card.rs",
    source: include_str!("../ui/hover_card.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::hover_card::*;

view! {
    <HoverCard>
        <HoverCardTrigger variant=Variant::Link delay=10 close_delay=100>"Hover Here"</HoverCardTrigger>
        <HoverCardContent class="flex flex-col gap-0.5">
            <div class="font-semibold">"@nextjs"</div>
            <div>"The React Framework – created and maintained by @vercel."</div>
        </HoverCardContent>
    </HoverCard>
}"#,
    a11y: "The card has no role and the trigger no ARIA that points to it, so a screen reader doesn't announce the card. Keyboard focus on the trigger opens it after the delay, and moving focus on closes it before Tab can reach the links inside. Treat the card as a preview for pointer users, and keep anything people need, such as the profile link, on the page itself.",
    keys: &[
        ("Tab", "Opens the hover card once keyboard focus reaches the trigger, after the delay. Closes it when focus moves on."),
        ("Esc", "If open, closes the hover card."),
    ],
    demos: &[
        ("animated", "Animated", "Choose which axes follow the pointer, then hover or focus the direction guide."),
        ("link_preview", "Link preview", "A link inside a sentence, this article, opens a card with the post's title, a one-line summary and its site. That is the hover card's main job: a preview for people with a pointer, while the link still goes where it says. The trigger is the link itself, an `<a>` with an `href`."),
        ("sides", "Sides", "Four outline buttons, left, top, bottom and right, each open a card that says which side it took. `side` on HoverCardContent picks it. Both delays are 100 milliseconds so you can sweep along the row. Pin a side when the card would otherwise cover the text someone is reading."),
        ("rtl", "RTL", "A product preview in Arabic or Hebrew. Compare the physical sides with InlineStart and InlineEnd, which follow the reading direction."),
    ],
    demo_source: include_str!("hover_card.rs"),
    render,
    api: &[
        ("HoverCard", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."), ("animated", "bool", "false", "Plays the anchored scale and fade."), ("cursor_follow", "MaybeProp<CursorFollow>", "Off", "Which axes follow the pointer: `Off`, `Both`, `X` or `Y`.")]),
        (
            "HoverCardTrigger",
            &[
                ("href", "Option<String>", "None", "Where the link goes."),
                ("variant", "Option<Variant>", "None", "Draws it as a Button with this look instead of a link."),
                ("delay", "u64", "600", "Milliseconds before it opens."),
                ("close_delay", "u64", "300", "Milliseconds before it closes once the pointer leaves."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        (
            "HoverCardContent",
            &[
                ("side", "Side", "Bottom", "`Top`, `Bottom`, `Left`, `Right`, `InlineStart` or `InlineEnd`."),
                ("class", "String", "\"\"", "Extra classes; a width such as `w-80` replaces `w-64`."),
            ],
        ),
    ],
};

demos!(hero, animated, link_preview, sides, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <HoverCard>
            <HoverCardTrigger variant=Variant::Link delay=10 close_delay=100>"Hover Here"</HoverCardTrigger>
            <HoverCardContent class="flex w-64 max-w-full flex-col gap-0.5">
                <div class="font-semibold">"@nextjs"</div>
                <div>"The React Framework – created and maintained by @vercel."</div>
                <div class="mt-1 text-xs text-muted-foreground">"Joined December 2021"</div>
            </HoverCardContent>
        </HoverCard>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let cursor_follow = RwSignal::new(CursorFollow::Both);
    view! {
        <div class="grid max-w-full justify-items-center gap-3">
            <div class="flex flex-wrap items-center justify-center gap-2">
                <label for="hover-card-cursor-follow" class="text-sm font-medium">"Follow pointer"</label>
                <Select id="hover-card-cursor-follow" label="Follow pointer" class="min-w-24"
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
            <p class="text-sm text-muted-foreground">
                "Read "
                <HoverCard animated=true cursor_follow=cursor_follow>
                    <HoverCardTrigger href="/direction" class="font-medium text-foreground underline underline-offset-4" delay=220>
                        "the direction guide"
                    </HoverCardTrigger>
                    <HoverCardContent class="space-y-2">
                        <div aria-hidden="true" class="grid grid-cols-2 gap-3 rounded-md bg-muted p-3">
                            <div class="flex h-12 flex-col gap-1.5 rounded-sm bg-background p-2 ring-1 ring-border">
                                <span class="h-1 w-2/3 rounded-full bg-foreground/60"></span>
                                <span class="h-1 w-full rounded-full bg-muted-foreground/25"></span>
                                <span class="h-1 w-5/6 rounded-full bg-muted-foreground/25"></span>
                            </div>
                            <div class="flex h-12 flex-col items-end gap-1.5 rounded-sm bg-background p-2 ring-1 ring-border">
                                <span class="h-1 w-2/3 rounded-full bg-foreground/60"></span>
                                <span class="h-1 w-full rounded-full bg-muted-foreground/25"></span>
                                <span class="h-1 w-5/6 rounded-full bg-muted-foreground/25"></span>
                            </div>
                        </div>
                        <div>
                            <strong class="text-foreground">"Direction"</strong>
                            <p class="text-muted-foreground">"Use the same layouts in languages written right to left."</p>
                        </div>
                    </HoverCardContent>
                </HoverCard>
                " to mirror a layout."
            </p>
        </div>
    }
}
// </animated>

// <link_preview>
fn link_preview() -> impl IntoView {
    view! {
        <p class="text-sm text-muted-foreground">
            "Check out "
            <HoverCard>
                <HoverCardTrigger href="#" delay=10 close_delay=100 class="font-medium text-foreground underline underline-offset-4">
                    "this article"
                </HoverCardTrigger>
                <HoverCardContent class="w-80 max-w-full">
                    <div class="flex flex-col gap-2">
                        <h4 class="text-sm font-semibold text-foreground">"Getting Started with React Server Components"</h4>
                        <p class="text-sm text-muted-foreground">
                            "Learn how to build modern React applications with server components, streaming, and Suspense."
                        </p>
                        <div class="flex items-center gap-2 text-xs text-muted-foreground [&_svg]:size-3">
                            <Icon d=EXTERNAL_LINK />
                            "example.com"
                        </div>
                    </div>
                </HoverCardContent>
            </HoverCard>
            " for more information."
        </p>
    }
}
// </link_preview>

// <sides>
fn sides() -> impl IntoView {
    let sides = [(Side::Left, "left"), (Side::Top, "top"), (Side::Bottom, "bottom"), (Side::Right, "right")];
    view! {
        <div class="flex max-w-full flex-wrap justify-center gap-2">
            {sides
                .map(|(side, name)| {
                    view! {
                        <HoverCard>
                            <HoverCardTrigger variant=Variant::Outline delay=100 close_delay=100 class="capitalize">
                                {name}
                            </HoverCardTrigger>
                            <HoverCardContent side=side class="max-w-full">
                                <div class="flex flex-col gap-1">
                                    <h4 class="font-medium">"Hover Card"</h4>
                                    <p>{format!("This hover card appears on the {name} side of the trigger.")}</p>
                                </div>
                            </HoverCardContent>
                        </HoverCard>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </sides>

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
    let row = |sides: &[(Side, &'static str)]| {
        sides
            .iter()
            .map(|&(side, label)| {
                view! {
                    <HoverCard>
                        <HoverCardTrigger variant=Variant::Outline delay=10 close_delay=100>{label}</HoverCardTrigger>
                        <HoverCardContent side=side class="flex w-64 max-w-full flex-col gap-1">
                            <div class="font-semibold">{lang.text("سماعات لاسلكية", "אוזניות אלחוטיות")}</div>
                            <div class="text-sm text-muted-foreground"><bdi>{lang.text("٩٩٫٩٩ دولارًا", "99.99 דולר")}</bdi></div>
                        </HoverCardContent>
                    </HoverCard>
                }
            })
            .collect_view()
    };
    view! {
        <div class="grid gap-4" dir="rtl" lang=lang.code()>
            <div class="flex max-w-full flex-wrap justify-center gap-2">{row(&physical)}</div>
            <div class="flex max-w-full flex-wrap justify-center gap-2">{row(&logical)}</div>
        </div>
    }
}
// </rtl>
