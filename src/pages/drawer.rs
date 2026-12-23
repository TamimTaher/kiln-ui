use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, MINUS, PLUS};
use crate::site::Doc;
use crate::ui::bar_chart::{Bar, BarChart, BarXAxis};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::{Grid, Row};
use crate::ui::dialog::*;
use crate::ui::drawer::*;
use crate::ui::field::*;
use crate::ui::input::Input;
use crate::ui::radio_group::*;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "drawer",
    group: "Overlays",
    title: "Drawer",
    icon: crate::icons::NAV_DRAWER,
    summary: "A panel that slides in from any edge and follows a drag to close, with snap points for a sheet that peeks before it expands.",
    intro: "A drawer slides a panel in from the edge of the screen and follows the pointer, so dragging it back closes it. It suits phones, where a bottom drawer sits under the thumb: a filter list, a delivery slot picker, a short form. On a wide screen with nothing to drag, a Sheet does the same job from the side, and a Dialog fits a short task in the middle.",
    file: "src/ui/drawer.rs",
    source: include_str!("../ui/drawer.rs"),
    depends: &["dialog"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::drawer::*;

view! {
    <Drawer>
        <DrawerTrigger>"Open"</DrawerTrigger>
        <DrawerContent>
            <DrawerHeader>
                <DrawerTitle>"Move goal"</DrawerTitle>
                <DrawerDescription>"Set your daily activity goal."</DrawerDescription>
            </DrawerHeader>
            <DrawerFooter>
                <DrawerClose>"Close"</DrawerClose>
            </DrawerFooter>
        </DrawerContent>
    </Drawer>
}"#,
    a11y: "The panel is the browser's own `<dialog>`, named by DrawerTitle and described by DrawerDescription. While it is modal, focus stays inside it and the page behind is hidden from screen readers, and Escape closes it and returns focus to the trigger. Focus starts on the panel itself rather than on its first field. A drag has no keyboard equivalent, so give every drawer a visible Close or Cancel button.",
    keys: &[
        ("Enter / Space", "When focus is on the trigger, opens the drawer."),
        ("Tab", "Moves focus to the next focusable element. While the drawer is modal, focus stays inside it."),
        ("Shift + Tab", "Moves focus to the previous focusable element. While the drawer is modal, focus stays inside it."),
        ("Esc", "Closes the drawer and moves focus back to the trigger."),
    ],
    demos: &[
        ("animated", "Animated", "Choose the edge the drawer slides from. Drag its handle back toward that edge to dismiss it."),
        ("sides", "Position", "Open a drawer from each of the four edges. The panel closes when swiped back toward that edge."),
        ("swipe_handle", "Swipe handle", "Set `show_swipe_handle` to place a grip at the inner edge. Touch users can drag the grip or the header while scrolling the body independently."),
        ("sizing", "Custom size", "Set a bottom drawer's height on DrawerContent. The inset leaves space around the panel, and DrawerBody scrolls between the header and footer."),
        ("nested", "Nested", "Four drawers deep: each footer has a button that opens the next drawer from the same edge, the right on a wide screen and the bottom on a phone. The drawers behind stay mounted, step back and come forward again as the front one closes. Use it for a short drill-in, such as a category and then an item."),
        ("non_modal", "Non-modal", "A drawer on the right with `modal` set to false, so the page behind stays usable, and `disable_pointer_dismissal` added, so a click on the page doesn't close it. Use it for a reference or help panel beside a form people are filling in. Keep a drawer modal when people have to finish the choice inside it."),
        ("trap_focus", "Non-modal with focus trap", "Tab cycles between the drawer's controls while it has focus. The page stays scrollable and its controls can still be clicked."),
        ("snap_points", "Snap points", "Swipe between two heights or use Expand and Collapse. The `snap_point` signal keeps the controls in sync with the drawer."),
        ("dialog", "Responsive", "The same profile form opens in a centered Dialog at 768px and wider, and in a bottom drawer on smaller screens."),
        ("rtl", "RTL", "Set a daily activity goal in a bottom drawer. The controls and chart read from right to left."),
    ],
    demo_source: include_str!("drawer.rs"),
    render,
    api: &[
        (
            "Drawer",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("swipe_direction", "MaybeProp<SwipeDirection>", "Down", "The edge it closes toward and sits on: `Up`, `Down`, `Left` or `Right`."),
                ("show_swipe_handle", "MaybeProp<bool>", "false", "The bar along the inner edge."),
                ("modal", "bool", "true", "Off, the page behind stays usable and isn't dimmed."),
                ("trap_focus", "bool", "false", "Cycle Tab within a focused non-modal drawer."),
                ("disable_pointer_dismissal", "bool", "false", "Keep the drawer open on outside presses."),
                ("snap_points", "Vec<SnapPoint>", "[]", "Heights a vertical drawer can rest at. Defaults to the first point on open."),
                ("snap_point", "Option<RwSignal<SnapPoint>>", "None", "Share the active snap point with the caller."),
                ("on_snap_point_change", "Option<Callback<SnapPoint>>", "None", "Runs when a swipe changes the active point."),
            ],
        ),
        ("DrawerContent", &[("class", "String", "\"\"", "Override size or set `--drawer-inset` to float the panel.")]),
        ("DrawerTrigger / DrawerClose", &[("variant", "Variant", "Outline", "The button's look."), ("class", "String", "\"\"", "Extra classes.")]),
        ("DrawerHeader / DrawerTitle / DrawerDescription / DrawerBody / DrawerFooter", &[("class", "String", "\"\"", "Extra classes. DrawerBody scrolls between the header and footer.")]),
        ("use_is_mobile", &[("returns", "Signal<bool>", "", "Whether the window is narrower than 768 pixels, kept current as it resizes.")]),
    ],
};

demos!(hero, animated, sides, swipe_handle, sizing, nested, non_modal, trap_focus, snap_points, dialog, rtl);

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let goal = RwSignal::new(350_u32);
    let saved = RwSignal::new(350_u32);
    let changed = RwSignal::new(false);
    let open = RwSignal::new(false);
    let series = [
        (lang.text("السبت", "שבת"), 260.0),
        (lang.text("الأحد", "ראשון"), 330.0),
        (lang.text("الاثنين", "שני"), 285.0),
        (lang.text("الثلاثاء", "שלישי"), 350.0),
        (lang.text("الأربعاء", "רביעי"), 320.0),
    ].into_iter().rev().map(|(day, value)| Row::named(day, &[("activity", value)])).collect::<Vec<_>>();
    let number = move |value: u32| {
        let ascii = value.to_string();
        if lang == RtlLanguage::Arabic {
            const DIGITS: [char; 10] = ['٠', '١', '٢', '٣', '٤', '٥', '٦', '٧', '٨', '٩'];
            ascii.bytes().map(|digit| DIGITS[(digit - b'0') as usize]).collect()
        } else {
            ascii
        }
    };
    view! {
        <div dir="rtl" lang=lang.code() class="grid justify-items-center gap-3">
            <Drawer open=open show_swipe_handle=true>
                <DrawerTrigger on:click=move |_| goal.set(saved.get_untracked())>
                    {lang.text("فتح هدف النشاط", "פתיחת יעד הפעילות")}
                </DrawerTrigger>
                <DrawerContent>
                    <div class="mx-auto w-full max-w-md px-4">
                        <DrawerHeader class="px-0!">
                            <DrawerTitle>{lang.text("هدف النشاط اليومي", "יעד פעילות יומי")}</DrawerTitle>
                            <DrawerDescription>{lang.text("اضبط هدفك وتابع نشاط الأيام الأخيرة.", "בחרו יעד ועיינו בפעילות בימים האחרונים.")}</DrawerDescription>
                        </DrawerHeader>
                        <div class="mt-4 flex items-center gap-3">
                            <Button variant=Variant::Outline size=Size::Icon
                                attr:aria-label=lang.text("خفض الهدف", "הפחתת היעד")
                                disabled=Signal::derive(move || goal.get() <= 200)
                                on:click=move |_| goal.update(|goal| *goal = goal.saturating_sub(10).max(200))>
                                <Icon d=MINUS />
                            </Button>
                            <div class="flex-1 text-center">
                                <output data-rtl-drawer-goal="" class="text-4xl font-semibold tabular-nums">{move || number(goal.get())}</output>
                                <p class="mt-1 text-sm text-muted-foreground">{lang.text("سعرة حرارية يوميًا", "קלוריות ליום")}</p>
                            </div>
                            <Button variant=Variant::Outline size=Size::Icon
                                attr:aria-label=lang.text("زيادة الهدف", "העלאת היעד")
                                disabled=Signal::derive(move || goal.get() >= 400)
                                on:click=move |_| goal.update(|goal| *goal = (*goal + 10).min(400))>
                                <Icon d=PLUS />
                            </Button>
                        </div>
                        <div class="mt-4">
                            <BarChart data=series aria_label=lang.text("نشاط الأيام الأخيرة", "פעילות בימים האחרונים")
                                animation_duration=0.0 style="height: 7rem">
                                <Grid horizontal=true />
                                <Bar data_key="activity" fill="var(--chart-2)" />
                                <BarXAxis show_all_labels=true />
                            </BarChart>
                        </div>
                        <DrawerFooter class="px-0!">
                            <Button on:click=move |_| {
                                saved.set(goal.get_untracked());
                                changed.set(true);
                                open.set(false);
                            }>{lang.text("حفظ الهدف", "שמירת היעד")}</Button>
                            <DrawerClose>{lang.text("إلغاء", "ביטול")}</DrawerClose>
                        </DrawerFooter>
                    </div>
                </DrawerContent>
            </Drawer>
            <p role="status" class="text-sm text-muted-foreground">
                {move || changed.get().then(|| format!("{} {}", lang.text("الهدف المحفوظ", "היעד שנשמר"), number(saved.get())))}
            </p>
        </div>
    }
}
// </rtl>

// <hero>
fn hero() -> impl IntoView {
    let times = [
        ("delivery-asap", "asap", "Standard delivery", Some("Fastest"), "25–35 min · Driver assigned now"),
        ("delivery-5-00", "5-00", "5:00 PM – 5:15 PM", None, "Prep starts at 4:45 PM"),
        ("delivery-5-30", "5-30", "5:30 PM – 5:45 PM", None, "Good if you're heading home"),
        ("delivery-6-00", "6-00", "6:00 PM – 6:15 PM", None, "Most popular · High demand"),
        ("delivery-6-30", "6-30", "6:30 PM – 6:45 PM", None, "Last slot before kitchen closes"),
    ];
    let mobile = use_is_mobile();
    let direction = Signal::derive(move || if mobile.get() { SwipeDirection::Down } else { SwipeDirection::Right });
    view! {
        <Drawer swipe_direction=direction show_swipe_handle=mobile>
            <DrawerTrigger variant=Variant::Secondary>"Open Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Pick a delivery time"</DrawerTitle>
                    <DrawerDescription>"We'll prepare your order as soon as possible."</DrawerDescription>
                </DrawerHeader>
                <DrawerBody>
                    <RadioGroup default_value="asap" label="Delivery time">
                        {times
                            .into_iter()
                            .map(|(id, value, label, badge, line)| {
                                view! {
                                    <FieldLabel html_for=id>
                                        <Field orientation=FieldOrientation::Horizontal>
                                            <FieldContent>
                                                <FieldTitle>
                                                    {label}
                                                    {badge.map(|badge| view! {
                                                        <span class="inline-flex h-5 items-center rounded-full bg-secondary px-2 text-xs font-medium text-secondary-foreground">
                                                            {badge}
                                                        </span>
                                                    })}
                                                </FieldTitle>
                                                <FieldDescription>{line}</FieldDescription>
                                            </FieldContent>
                                            <RadioGroupItem id=id value=value />
                                        </Field>
                                    </FieldLabel>
                                }
                            })
                            .collect_view()}
                    </RadioGroup>
                </DrawerBody>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Confirm Delivery Time"</DrawerClose>
                    <DrawerClose>"Cancel"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let direction = RwSignal::new(SwipeDirection::Down);
    view! {
        <div class="flex max-w-full flex-wrap items-center justify-center gap-3">
            <label class="text-sm font-medium" for="drawer-animation-direction">"Drawer edge"</label>
            <Select id="drawer-animation-direction" label="Drawer edge" class="min-w-24"
                on_change=move |value: String| direction.set(match value.as_str() {
                    "top" => SwipeDirection::Up,
                    "left" => SwipeDirection::Left,
                    "right" => SwipeDirection::Right,
                    _ => SwipeDirection::Down,
                })>
                <option value="bottom">"Bottom"</option>
                <option value="top">"Top"</option>
                <option value="left">"Left"</option>
                <option value="right">"Right"</option>
            </Select>
            <Drawer animated=true show_swipe_handle=true swipe_direction=direction>
                <DrawerTrigger>"Show order summary"</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>"Order summary"</DrawerTitle>
                        <DrawerDescription>"Two items are ready for delivery."</DrawerDescription>
                    </DrawerHeader>
                    <DrawerFooter><DrawerClose>"Done"</DrawerClose></DrawerFooter>
                </DrawerContent>
            </Drawer>
        </div>
    }
}
// </animated>

// <sides>
fn sides() -> impl IntoView {
    let sides = [
        (SwipeDirection::Left, "Open Left Drawer", "Left drawer"),
        (SwipeDirection::Right, "Open Right Drawer", "Right drawer"),
        (SwipeDirection::Up, "Open Top Drawer", "Top drawer"),
        (SwipeDirection::Down, "Open Bottom Drawer", "Bottom drawer"),
    ];
    view! {
        <div class="flex flex-wrap justify-center gap-2">
            {sides.map(|(direction, trigger, title)| view! {
                <Drawer swipe_direction=direction>
                    <DrawerTrigger variant=Variant::Secondary>{trigger}</DrawerTrigger>
                    <DrawerContent>
                        <DrawerHeader>
                            <DrawerTitle>{title}</DrawerTitle>
                            <DrawerDescription>"Drag toward the edge to dismiss."</DrawerDescription>
                        </DrawerHeader>
                        <DrawerBody>
                            <div class="min-h-24 h-full rounded-lg bg-muted" />
                        </DrawerBody>
                        <DrawerFooter>
                            <DrawerClose>"Close"</DrawerClose>
                        </DrawerFooter>
                    </DrawerContent>
                </Drawer>
            }).collect_view()}
        </div>
    }
}
// </sides>

// <swipe_handle>
fn swipe_handle() -> impl IntoView {
    view! {
        <Drawer show_swipe_handle=true>
            <DrawerTrigger variant=Variant::Secondary>"Open Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Drawer"</DrawerTitle>
                    <DrawerDescription>"Drawer with a swipe handle."</DrawerDescription>
                </DrawerHeader>
                <DrawerBody>
                    <div class="h-80 w-full rounded-2xl bg-muted" />
                </DrawerBody>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </swipe_handle>

// <sizing>
fn sizing() -> impl IntoView {
    let filters = ["Availability", "Price", "Delivery window", "Pickup location", "Product category", "Brand", "Color"];
    view! {
        <Drawer show_swipe_handle=true>
            <DrawerTrigger>"Open Filter Drawer"</DrawerTrigger>
            <DrawerContent class="h-[55dvh] rounded-xl border [--drawer-inset:0.75rem]">
                <DrawerHeader>
                    <DrawerTitle>"Delivery filters"</DrawerTitle>
                    <DrawerDescription>"Choose the details to include in your search."</DrawerDescription>
                </DrawerHeader>
                <DrawerBody>
                    <div class="divide-y rounded-lg border">
                        {filters.map(|label| view! {
                            <label class="flex items-center justify-between gap-3 px-3 py-3">
                                {label}
                                <input type="checkbox" class="size-4 shrink-0 accent-primary" />
                            </label>
                        }).collect_view()}
                    </div>
                </DrawerBody>
                <DrawerFooter>
                    <DrawerClose variant=Variant::Default>"Apply filters"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </sizing>

// <nested>
fn nested() -> impl IntoView {
    let mobile = use_is_mobile();
    let direction = Signal::derive(move || if mobile.get() { SwipeDirection::Down } else { SwipeDirection::Right });
    level(0, direction, mobile)
}

const LEVELS: [(&str, &str, &str); 4] = [
    ("Open Drawer", "Drawer", "Open another drawer from the same direction."),
    ("Open Nested Drawer", "Nested Drawer", "The parent drawer stays mounted behind this one."),
    ("Open Third Drawer", "Third Drawer", "Two drawers are stacked behind this one."),
    ("Open Fourth Drawer", "Fourth Drawer", "This is the frontmost drawer in the stack."),
];

// Each level's footer opens the next one, built inside it so the next one
// knows it is nested.
fn level(depth: usize, direction: Signal<SwipeDirection>, mobile: Signal<bool>) -> AnyView {
    let (trigger, title, line) = LEVELS[depth];
    let variant = if depth == 0 { Variant::Secondary } else { Variant::Outline };
    view! {
        <Drawer swipe_direction=direction show_swipe_handle=mobile>
            <DrawerTrigger variant=variant>{trigger}</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>{title}</DrawerTitle>
                    <DrawerDescription>{line}</DrawerDescription>
                </DrawerHeader>
                <DrawerBody>
                    <div class="bg-muted group-data-[swipe-axis=x]/drawer:size-full group-data-[swipe-axis=y]/drawer:aspect-video group-data-[swipe-axis=y]/drawer:w-full" />
                </DrawerBody>
                <DrawerFooter>
                    {(depth + 1 < LEVELS.len()).then(|| level(depth + 1, direction, mobile))}
                    <DrawerClose>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
    .into_any()
}
// </nested>

// <non_modal>
fn non_modal() -> impl IntoView {
    reference_drawer(false)
}

fn reference_drawer(trap_focus: bool) -> impl IntoView {
    let count = RwSignal::new(0_u32);
    let mobile = use_is_mobile();
    let direction = Signal::derive(move || if mobile.get() { SwipeDirection::Down } else { SwipeDirection::Right });
    let title = if trap_focus { "Focus trap drawer" } else { "Non-modal drawer" };
    let trigger = if trap_focus { "Open Focus Trap Drawer" } else { "Open Non-modal Drawer" };
    view! {
        <div class="flex flex-wrap items-center justify-center gap-2">
            <Drawer modal=false trap_focus=trap_focus disable_pointer_dismissal=true swipe_direction=direction>
                <DrawerTrigger>{trigger}</DrawerTrigger>
                <DrawerContent>
                    <DrawerHeader>
                        <DrawerTitle>{title}</DrawerTitle>
                        <DrawerDescription>"Use the counter on the page while this guide stays open."</DrawerDescription>
                    </DrawerHeader>
                    <DrawerBody>
                        <Field>
                            <FieldLabel>"Reference note"
                                <Input attr:placeholder="Add a note" />
                            </FieldLabel>
                        </Field>
                    </DrawerBody>
                    <DrawerFooter>
                        <DrawerClose variant=Variant::Default>"Close"</DrawerClose>
                    </DrawerFooter>
                </DrawerContent>
            </Drawer>
            <Button variant=Variant::Ghost on:click=move |_| count.update(|n| *n += 1)>"Increment counter"</Button>
            <output class="min-w-4 text-center tabular-nums">{count}</output>
        </div>
    }
}
// </non_modal>

// <trap_focus>
// Include demo: non_modal
fn trap_focus() -> impl IntoView {
    reference_drawer(true)
}
// </trap_focus>

// <snap_points>
fn snap_points() -> impl IntoView {
    let compact = SnapPoint::Share(0.45);
    let full = SnapPoint::Share(1.0);
    let point = RwSignal::new(compact);
    view! {
        <Drawer show_swipe_handle=true snap_points=vec![compact, full] snap_point=point>
            <DrawerTrigger on:click=move |_| point.set(compact)>"Open Snap Drawer"</DrawerTrigger>
            <DrawerContent>
                <DrawerHeader>
                    <DrawerTitle>"Snap points"</DrawerTitle>
                    <DrawerDescription>"Drag the handle or use the resize button."</DrawerDescription>
                </DrawerHeader>
                <DrawerBody>
                    <ul class="grid gap-2">
                        {["Prepare order", "Confirm pickup window", "Release to courier", "Send delivery receipt"].map(|task| view! {
                            <li class="rounded-lg bg-muted px-3 py-3">{task}</li>
                        }).collect_view()}
                    </ul>
                </DrawerBody>
                <DrawerFooter class="flex-row! justify-end">
                    <Button variant=Variant::Outline attr:aria-expanded=move || (point.get() == full).to_string()
                        on:click=move |_| point.update(|current| *current = if *current == full { compact } else { full })>
                        {move || if point.get() == full { "Collapse" } else { "Expand" }}
                    </Button>
                    <DrawerClose variant=Variant::Default>"Close"</DrawerClose>
                </DrawerFooter>
            </DrawerContent>
        </Drawer>
    }
}
// </snap_points>

// <dialog>
fn profile_form(open: RwSignal<bool>, class: &'static str) -> impl IntoView {
    let save = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        open.set(false);
    };
    view! {
        <form class=format!("grid items-start gap-6 {class}") on:submit=save>
            <Field>
                <FieldLabel html_for="drawer-dialog-email">"Email"</FieldLabel>
                <Input attr:id="drawer-dialog-email" attr:r#type="email" attr:value="shadcn@example.com" />
            </Field>
            <Field>
                <FieldLabel html_for="drawer-dialog-username">"Username"</FieldLabel>
                <Input attr:id="drawer-dialog-username" attr:value="@shadcn" />
            </Field>
            <Button attr:r#type="submit">"Save changes"</Button>
        </form>
    }
}

fn dialog() -> impl IntoView {
    let open = RwSignal::new(false);
    let mobile = use_is_mobile();
    move || {
        if mobile.get() {
            view! {
                <Drawer open=open>
                    <DrawerTrigger>"Edit Profile"</DrawerTrigger>
                    <DrawerContent>
                        <DrawerHeader class="text-start!">
                            <DrawerTitle>"Edit profile"</DrawerTitle>
                            <DrawerDescription>"Make changes to your profile here. Click save when you're done."</DrawerDescription>
                        </DrawerHeader>
                        <DrawerBody>{profile_form(open, "")}</DrawerBody>
                        <DrawerFooter><DrawerClose>"Cancel"</DrawerClose></DrawerFooter>
                    </DrawerContent>
                </Drawer>
            }
            .into_any()
        } else {
            view! {
                <Dialog open=open>
                    <DialogTrigger>"Edit Profile"</DialogTrigger>
                    <DialogContent class="sm:max-w-[425px]">
                        <DialogHeader>
                            <DialogTitle>"Edit profile"</DialogTitle>
                            <DialogDescription>"Make changes to your profile here. Click save when you're done."</DialogDescription>
                        </DialogHeader>
                        {profile_form(open, "")}
                    </DialogContent>
                </Dialog>
            }
            .into_any()
        }
    }
}
// </dialog>
