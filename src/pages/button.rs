use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{
    Icon, ARCHIVE, ARROW_LEFT, ARROW_RIGHT, ARROW_UP, ARROW_UP_RIGHT, BRANCH, CALENDAR,
    CIRCLE_ARROW_UP, CLOCK, ELLIPSIS, FORK, LIST_FILTER, MAIL, PLUS, TAG, TRASH,
};
use crate::site::Doc;
use crate::ui::button::*;
use crate::ui::button_group::ButtonGroup;
use crate::ui::dropdown_menu::*;
use crate::ui::popover::Align;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "button",
    group: "Buttons",
    title: "Button",
    icon: crate::icons::NAV_BUTTON,
    summary: "A button for Leptos with six variants, square icon sizes, a loading state that keeps its width, and a link mode.",
    intro: "It renders a native `<button type=\"button\">`, so it never submits a form by accident and the browser supplies focus, keyboard presses and the button role for free. To join several into one bar, use a Button Group.",
    file: "src/ui/button.rs",
    source: include_str!("../ui/button.rs"),
    depends: &[],
    extra_files: &[],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::button::{Button, Size, Variant};

view! {
    <Button variant=Variant::Outline on:click=move |_| save()>
        "Save"
    </Button>
}

// Handlers and attributes written on <Button> land on the real element,
// so on:click and attr:aria-label work without extra props."#,
    a11y: "The label is the accessible name. A button with only an icon has no label, so give it one with `attr:aria-label`. While `loading` is on, the button is disabled and marked `aria-busy`. With `href` it is a real link. While disabled or loading, the link loses its destination and exposes aria-disabled.",
    keys: &[
        ("Enter", "Presses the focused button."),
        ("Space", "Presses the focused button on key release."),
    ],
    demos: &[
        ("animated", "Animated press", "Hold and release to feel the spring-like press. With reduced motion, the button stays in place."),
        ("size", "Size", "Five pairs from Extra Small to Extra Large. Each text button is the same height as its square icon counterpart."),
        ("primary", "Variant default", "The filled button, and what you get with no variant at all. Keep it for the one action the screen exists for, and step the buttons around it down to outline or ghost."),
        ("outline", "Outline", "A border at rest and a soft fill on hover. The natural Cancel next to a filled Save, and it still reads as pressable on a busy page."),
        ("secondary", "Secondary", "A quieter fill for an action that matters but is not the preferred one, such as Save draft beside Publish."),
        ("ghost", "Ghost", "Nothing but the label until the pointer arrives. Good for repeated, low-stakes actions in toolbars and rows. Avoid it for the only action on a screen."),
        ("destructive", "Destructive", "For delete, remove and revoke. Put it on the button that confirms the deletion, and keep the button that opens the dialog neutral."),
        ("link", "Link", "Looks like a text link but is still a button, so it runs an action instead of navigating. Use it for small actions such as Resend code."),
        ("icon", "Icon", "A square button holding only an icon. The icon is hidden from screen readers, so `attr:aria-label` gives the button its name."),
        ("with_icon", "With icon", "Use `ButtonLabel` to center the visible text beside an icon. Mark the icon `attr:data-icon=\"inline-start\"` or `\"inline-end\"` to adjust padding on its side."),
        ("rounded", "Rounded", "Get Started and an icon button, both with the `pill` prop, which rounds the ends fully. A capsule suits a landing page call to action or a floating round icon button."),
        ("spinner", "Spinner", "A disabled button with a `Spinner` beside its label. Use this when the words should stay readable while the work runs."),
        ("loading", "Loading", "Press it. The `loading` prop hides the label behind a centered spinner for two seconds, keeps the width fixed, disables the button and sets `aria-busy`."),
        ("grouped_buttons", "Button Group", "Group two actions that adjust the same setting."),
        ("split_actions", "Split actions", "Join a primary action and a menu trigger in a `ButtonGroup`. The menu has additional message actions and a label submenu."),
        ("as_link", "As link", "Pass `href` and the same styles render on a real `<a>`, so the press navigates and the browser treats it as a link."),
        ("rtl", "RTL", "Outline, destructive, arrow, icon, and loading buttons in Arabic or Hebrew. Logical padding and the arrow direction follow the reading direction."),
    ],
    demo_source: include_str!("button.rs"),
    render,
    api: &[(
        "Button",
        &[
            ("variant", "Variant", "Variant::Default", "`Default`, `Outline`, `Secondary`, `Ghost`, `Destructive` or `Link`."),
            ("size", "Size", "Size::Md", "`Xs`, `Sm`, `Md`, `Lg`, `Xl`, or the square `IconXs`, `IconSm`, `Icon`, `IconLg`, `IconXl`."),
            ("disabled", "MaybeProp<bool>", "false", "Blocks presses and dims the button. Takes a bool or a signal."),
            ("loading", "MaybeProp<bool>", "false", "Shows a spinner over the label, keeps the width, disables the button."),
            ("pill", "bool", "false", "Fully rounded ends."),
            ("press_motion", "bool", "false", "Adds a spring-like press and release when motion is allowed."),
            ("href", "Option<String>", "None", "Renders an `<a>` with the same styles instead of a `<button>`."),
            ("class", "String", "\"\"", "Extra classes, appended after the built-in ones."),
            ("children", "Children", "required", "The label, an icon, or both. Use `ButtonLabel` when the label sits beside an icon or spinner."),
        ],
    )],
};

demos!(
    hero,
    animated,
    size,
    primary,
    outline,
    secondary,
    ghost,
    destructive,
    link,
    icon,
    with_icon,
    rounded,
    spinner,
    loading,
    grouped_buttons,
    split_actions,
    as_link,
    rtl,
);

// <animated>
fn animated() -> impl IntoView {
    let clicks = RwSignal::new(0_u32);
    view! {
        <div class="grid justify-items-center gap-2">
            <Button press_motion=true on:click=move |_| clicks.update(|count| *count += 1)>"Try the press"</Button>
            <span role="status" class="text-sm text-muted-foreground">{move || format!("Presses: {}", clicks.get())}</span>
        </div>
    }
}
// </animated>

// <grouped_buttons>
fn grouped_buttons() -> impl IntoView {
    let count = RwSignal::new(2u8);
    view! {
        <div class="flex flex-wrap items-center gap-3">
            <ButtonGroup attr:aria-label="Adjust the number of copies">
                <Button variant=Variant::Outline disabled=Signal::derive(move || count.get() == 1)
                    on:click=move |_| count.update(|count| *count -= 1)>"Remove copy"</Button>
                <Button variant=Variant::Outline disabled=Signal::derive(move || count.get() == 6)
                    on:click=move |_| count.update(|count| *count += 1)>"Add copy"</Button>
            </ButtonGroup>
            <output class="tabular-nums text-sm">{move || format!("{} copies", count.get())}</output>
        </div>
    }
}
// </grouped_buttons>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>"Button"</Button>
        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Submit">
            <Icon d=ARROW_UP />
        </Button>
    }
}
// </hero>

// <size>
fn size() -> impl IntoView {
    view! {
        <div class="flex flex-wrap items-center justify-center gap-x-6 gap-y-3">
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline size=Size::Xs>"Extra Small"</Button>
                <Button variant=Variant::Outline size=Size::IconXs attr:aria-label="Extra Small icon">
                    <Icon d=ARROW_UP_RIGHT />
                </Button>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline size=Size::Sm>"Small"</Button>
                <Button variant=Variant::Outline size=Size::IconSm attr:aria-label="Small icon">
                    <Icon d=ARROW_UP_RIGHT />
                </Button>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline>"Default"</Button>
                <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Default icon">
                    <Icon d=ARROW_UP_RIGHT />
                </Button>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline size=Size::Lg>"Large"</Button>
                <Button variant=Variant::Outline size=Size::IconLg attr:aria-label="Large icon">
                    <Icon d=ARROW_UP_RIGHT />
                </Button>
            </div>
            <div class="flex items-center gap-2">
                <Button variant=Variant::Outline size=Size::Xl>"Extra Large"</Button>
                <Button variant=Variant::Outline size=Size::IconXl attr:aria-label="Extra Large icon">
                    <Icon d=ARROW_UP_RIGHT />
                </Button>
            </div>
        </div>
    }
}
// </size>

// <primary>
fn primary() -> impl IntoView {
    view! { <Button>"Button"</Button> }
}
// </primary>

// <outline>
fn outline() -> impl IntoView {
    view! { <Button variant=Variant::Outline>"Outline"</Button> }
}
// </outline>

// <secondary>
fn secondary() -> impl IntoView {
    view! { <Button variant=Variant::Secondary>"Secondary"</Button> }
}
// </secondary>

// <ghost>
fn ghost() -> impl IntoView {
    view! { <Button variant=Variant::Ghost>"Ghost"</Button> }
}
// </ghost>

// <destructive>
fn destructive() -> impl IntoView {
    view! { <Button variant=Variant::Destructive>"Destructive"</Button> }
}
// </destructive>

// <link>
fn link() -> impl IntoView {
    view! { <Button variant=Variant::Link>"Link"</Button> }
}
// </link>

// <icon>
fn icon() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Submit">
            <Icon d=CIRCLE_ARROW_UP />
        </Button>
    }
}
// </icon>

// <with_icon>
fn with_icon() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline>
            <Icon d=BRANCH attr:data-icon="inline-start" />
            <ButtonLabel>"New Branch"</ButtonLabel>
        </Button>
        <Button variant=Variant::Outline>
            <ButtonLabel>"Fork"</ButtonLabel>
            <Icon d=FORK attr:data-icon="inline-end" />
        </Button>
    }
}
// </with_icon>

// <rounded>
fn rounded() -> impl IntoView {
    view! {
        <Button pill=true>"Get Started"</Button>
        <Button pill=true variant=Variant::Outline size=Size::Icon attr:aria-label="Submit">
            <Icon d=ARROW_UP />
        </Button>
    }
}
// </rounded>

// <spinner>
fn spinner() -> impl IntoView {
    view! {
        <Button variant=Variant::Outline disabled=true>
            <Spinner attr:data-icon="inline-start" />
            <ButtonLabel>"Generating"</ButtonLabel>
        </Button>
        <Button variant=Variant::Secondary disabled=true>
            <ButtonLabel>"Downloading"</ButtonLabel>
            <Spinner attr:data-icon="inline-end" />
        </Button>
    }
}
// </spinner>

// <loading>
fn loading() -> impl IntoView {
    let (busy, set_busy) = signal(false);
    let save = move |_| {
        set_busy.set(true);
        set_timeout(move || set_busy.set(false), Duration::from_secs(2));
    };
    view! { <Button loading=busy on:click=save>"Save changes"</Button> }
}
// </loading>

// <split_actions>
fn split_actions() -> impl IntoView {
    let status = RwSignal::new("Message ready.");
    let label = RwSignal::new(String::from("personal"));
    view! {
        <div class="grid justify-items-center gap-3">
            <ButtonGroup class="flex-wrap justify-center" attr:aria-label="Message actions">
                <ButtonGroup class="max-sm:hidden">
                    <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Go back"
                        on:click=move |_| status.set("Back to inbox.")>
                        <Icon d=ARROW_LEFT />
                    </Button>
                </ButtonGroup>
                <ButtonGroup attr:aria-label="Triage message">
                    <Button variant=Variant::Outline on:click=move |_| status.set("Message archived.")>"Archive"</Button>
                    <Button variant=Variant::Outline on:click=move |_| status.set("Message reported.")>"Report"</Button>
                </ButtonGroup>
                <ButtonGroup attr:aria-label="Snooze and more">
                    <Button variant=Variant::Outline on:click=move |_| status.set("Message snoozed.")>"Snooze"</Button>
                    <DropdownMenu>
                        <DropdownMenuTrigger size=Size::Icon attr:aria-label="More message actions">
                            <Icon d=ELLIPSIS />
                        </DropdownMenuTrigger>
                        <DropdownMenuContent align=Align::End class="min-w-40">
                            <DropdownMenuItem on:click=move |_| status.set("Message marked as read.")>
                                <Icon d=MAIL />"Mark as read"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| status.set("Message archived.")>
                                <Icon d=ARCHIVE />"Archive"
                            </DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem on:click=move |_| status.set("Message snoozed.")>
                                <Icon d=CLOCK />"Snooze"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| status.set("Message added to the calendar.")>
                                <Icon d=CALENDAR />"Add to calendar"
                            </DropdownMenuItem>
                            <DropdownMenuItem on:click=move |_| status.set("Message added to the list.")>
                                <Icon d=LIST_FILTER />"Add to list"
                            </DropdownMenuItem>
                            <DropdownMenuSub>
                                <DropdownMenuSubTrigger><Icon d=TAG />"Label as"</DropdownMenuSubTrigger>
                                <DropdownMenuSubContent>
                                    <DropdownMenuRadioGroup value=label>
                                        <DropdownMenuRadioItem value="personal">"Personal"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="work">"Work"</DropdownMenuRadioItem>
                                        <DropdownMenuRadioItem value="other">"Other"</DropdownMenuRadioItem>
                                    </DropdownMenuRadioGroup>
                                </DropdownMenuSubContent>
                            </DropdownMenuSub>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem variant=ItemVariant::Destructive on:click=move |_| status.set("Message moved to trash.")>
                                <Icon d=TRASH />"Move to trash"
                            </DropdownMenuItem>
                        </DropdownMenuContent>
                    </DropdownMenu>
                </ButtonGroup>
            </ButtonGroup>
            <p role="status" class="text-sm text-muted-foreground">{status}</p>
        </div>
    }
}
// </split_actions>

// <as_link>
fn as_link() -> impl IntoView {
    view! {
        <Button href="/button-group" variant=Variant::Secondary size=Size::Sm>
            "Button Group docs"
        </Button>
    }
}
// </as_link>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="flex flex-wrap items-center gap-2">
            <Button variant=Variant::Outline>{lang.text("زر", "כפתור")}</Button>
            <Button variant=Variant::Destructive>{lang.text("حذف", "מחיקה")}</Button>
            <Button variant=Variant::Outline>
                <ButtonLabel>{lang.text("إرسال", "שליחה")}</ButtonLabel>
                <Icon d=ARROW_RIGHT attr:data-icon="inline-end" attr:class="rtl:rotate-180" />
            </Button>
            <Button variant=Variant::Outline size=Size::Icon attr:aria-label=lang.text("إضافة", "הוספה")>
                <Icon d=PLUS />
            </Button>
            <Button variant=Variant::Secondary disabled=true>
                <Spinner attr:data-icon="inline-start" />
                <ButtonLabel>{lang.text("جارٍ التحميل", "בטעינה")}</ButtonLabel>
            </Button>
        </div>
    }
}
// </rtl>
