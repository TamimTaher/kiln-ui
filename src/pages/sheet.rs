use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::{Button, Variant};
use crate::ui::dialog::DialogBody;
use crate::ui::field::*;
use crate::ui::input::Input;
use crate::ui::sheet::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "sheet",
    group: "Overlays",
    title: "Sheet",
    icon: crate::icons::NAV_SHEET,
    summary: "A side panel that slides in from any edge for filters, a cart or an edit form, and keeps focus inside until it closes.",
    intro: "A sheet is a dialog that slides in from one edge of the screen and runs its whole length, for work that needs more room than a centered window: a filter panel, a cart, an edit form next to the list it changes. A short task fits a Dialog in the middle of the screen. On phones, where people expect to swipe a panel away, use a Drawer: a sheet has no gesture, and a button, Escape or a click outside closes it.",
    file: "src/ui/sheet.rs",
    source: include_str!("../ui/sheet.rs"),
    depends: &["dialog"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::sheet::*;

view! {
    <Sheet>
        <SheetTrigger>"Open"</SheetTrigger>
        <SheetContent>
            <SheetHeader>
                <SheetTitle>"Edit profile"</SheetTitle>
                <SheetDescription>"Make changes to your profile here."</SheetDescription>
            </SheetHeader>
            <SheetFooter>
                <SheetClose>"Close"</SheetClose>
            </SheetFooter>
        </SheetContent>
    </Sheet>
}"#,
    a11y: "The panel is the browser's own modal `<dialog>`, named by SheetTitle, an `<h2>`. While it is open, focus stays inside it, the page behind is inert and hidden from screen readers, and Escape closes it and returns focus to the trigger. SheetDescription is announced with the title. Give every sheet a title, hidden with `sr-only` when the design shows none.",
    keys: &[
        ("Enter / Space", "When focus is on the trigger, opens the sheet."),
        ("Tab / Shift + Tab", "Moves focus between the focusable elements in the sheet."),
        ("Esc", "Closes the sheet and moves focus back to the trigger."),
    ],
    demos: &[
        ("animated", "Animated", "Open a sheet from any edge. The panel slides back toward the same edge when it closes."),
        ("side", "Side", "Four buttons open the same edit profile sheet from the top, right, bottom and left, set with `side` on SheetContent, which defaults to right. Top and bottom sheets are capped at half the screen, so the text scrolls between the header and the footer."),
        ("no_close_button", "No close button", "`show_close_button` set to false on SheetContent takes the corner X away. This sheet has nothing else to press, so its description tells people to click outside, and Escape closes it too."),
        ("rtl", "RTL", "The edit profile form in Arabic, with `dir` set to `rtl` and `side` set to `Left` on SheetContent. `side` names a physical edge, so it stays on the left in a right-to-left page; inside, the text follows the reading direction."),
    ],
    demo_source: include_str!("sheet.rs"),
    render,
    api: &[
        ("Sheet", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        (
            "SheetContent",
            &[
                ("side", "Side", "Right", "`Top`, `Right`, `Bottom` or `Left`."),
                ("show_close_button", "bool", "true", "The X in the corner."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("SheetTrigger / SheetClose / SheetHeader / SheetTitle / SheetDescription / SheetFooter", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, side, no_close_button, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open"</SheetTrigger>
            <SheetContent>
                <SheetHeader>
                    <SheetTitle>"Edit profile"</SheetTitle>
                    <SheetDescription>"Make changes to your profile here. Click save when you're done."</SheetDescription>
                </SheetHeader>
                <div class="flex flex-col gap-6 px-4">
                    <Field>
                        <FieldLabel html_for="sheet-name">"Name"</FieldLabel>
                        <Input attr:id="sheet-name" attr:value="Pedro Duarte" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="sheet-username">"Username"</FieldLabel>
                        <Input attr:id="sheet-username" attr:value="@peduarte" />
                    </Field>
                </div>
                <SheetFooter>
                    <SheetClose variant=Variant::Default>"Save changes"</SheetClose>
                    <SheetClose>"Close"</SheetClose>
                </SheetFooter>
            </SheetContent>
        </Sheet>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let sides = [(Side::Right, "Show filters"), (Side::Left, "From left"), (Side::Top, "From top"), (Side::Bottom, "From bottom")];
    view! {
        <div class="flex max-w-full flex-wrap justify-center gap-2">
            {sides.map(|(side, label)| view! {
                <Sheet animated=true>
                    <SheetTrigger>{label}</SheetTrigger>
                    <SheetContent side=side>
                        <SheetHeader>
                            <SheetTitle>"Filters"</SheetTitle>
                            <SheetDescription>"Narrow the projects shown in your workspace."</SheetDescription>
                        </SheetHeader>
                        <SheetFooter><SheetClose>"Done"</SheetClose></SheetFooter>
                    </SheetContent>
                </Sheet>
            }).collect_view()}
        </div>
    }
}
// </animated>

// <side>
fn side() -> impl IntoView {
    let sides = [(Side::Top, "top"), (Side::Right, "right"), (Side::Bottom, "bottom"), (Side::Left, "left")];
    view! {
        <div class="grid grid-cols-2 gap-2">
            {sides
                .map(|(side, name)| {
                    view! {
                        <Sheet>
                            <SheetTrigger class="capitalize">{name}</SheetTrigger>
                            <SheetContent side=side>
                                <SheetHeader>
                                    <SheetTitle>"Edit profile"</SheetTitle>
                                    <SheetDescription>"Make changes to your profile here. Click save when you're done."</SheetDescription>
                                </SheetHeader>
                                <DialogBody label="Profile details" class="mx-0">
                                    {(1..=8)
                                        .map(|n| view! { <p class="mb-2 leading-relaxed">{format!("{n}. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore.")}</p> })
                                        .collect_view()}
                                </DialogBody>
                                <SheetFooter>
                                    <SheetClose variant=Variant::Default>"Save changes"</SheetClose>
                                    <SheetClose>"Cancel"</SheetClose>
                                </SheetFooter>
                            </SheetContent>
                        </Sheet>
                    }
                })
                .collect_view()}
        </div>
    }
}
// </side>

// <no_close_button>
fn no_close_button() -> impl IntoView {
    view! {
        <Sheet>
            <SheetTrigger>"Open Sheet"</SheetTrigger>
            <SheetContent show_close_button=false>
                <SheetHeader>
                    <SheetTitle>"No Close Button"</SheetTitle>
                    <SheetDescription>"This sheet doesn't have a close button in the corner. Click outside to close it."</SheetDescription>
                </SheetHeader>
            </SheetContent>
        </Sheet>
    }
}
// </no_close_button>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let open = RwSignal::new(false);
    let saved = RwSignal::new(false);
    view! {
        <div dir="rtl" lang=lang.code() class="grid justify-items-center gap-3">
            <Sheet open=open>
                <SheetTrigger>{lang.text("فتح", "פתיחה")}</SheetTrigger>
                <SheetContent side=Side::Left show_close_button=false attr:dir="rtl">
                    <SheetHeader>
                        <SheetTitle>{lang.text("تعديل الملف الشخصي", "עריכת פרופיל")}</SheetTitle>
                        <SheetDescription>{lang.text("حدّث الاسم واسم المستخدم الظاهرين لفريقك.", "עדכנו את השם ואת שם המשתמש שמוצגים לצוות שלכם.")}</SheetDescription>
                    </SheetHeader>
                    <form class="flex flex-1 flex-col gap-4" on:submit=move |event: leptos::ev::SubmitEvent| {
                        event.prevent_default();
                        saved.set(true);
                        open.set(false);
                    }>
                        <FieldGroup class="px-4">
                            <Field>
                                <FieldLabel html_for="sheet-rtl-name">{lang.text("الاسم", "שם")}</FieldLabel>
                                <Input attr:id="sheet-rtl-name" attr:value=lang.text("مريم زيدان", "מרים לוי")
                                    attr:dir="auto" attr:required=true />
                            </Field>
                            <Field>
                                <FieldLabel html_for="sheet-rtl-username">{lang.text("اسم المستخدم", "שם משתמש")}</FieldLabel>
                                <Input attr:id="sheet-rtl-username" attr:value="studio.editor"
                                    attr:dir="ltr" attr:required=true />
                            </Field>
                        </FieldGroup>
                        <SheetFooter>
                            <Button attr:r#type="submit">{lang.text("حفظ التغييرات", "שמירת שינויים")}</Button>
                            <SheetClose>{lang.text("إغلاق", "סגירה")}</SheetClose>
                        </SheetFooter>
                    </form>
                </SheetContent>
            </Sheet>
            <p role="status" class="text-sm text-muted-foreground">
                {move || saved.get().then(|| lang.text("تم حفظ التغييرات في المعاينة.", "השינויים נשמרו בתצוגה המקדימה."))}
            </p>
        </div>
    }
}
// </rtl>
