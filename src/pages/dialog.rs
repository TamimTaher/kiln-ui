use crate::examples::rtl_locale::RtlLanguage;
use crate::site::Doc;
use crate::ui::button::Button;
use crate::ui::dialog::*;
use crate::ui::field::*;
use crate::ui::input::Input;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "dialog",
    group: "Overlays",
    title: "Dialog",
    icon: crate::icons::NAV_DIALOG,
    summary: "A modal window that keeps focus inside until people save or cancel, anchored to the bottom on phones.",
    intro: "A dialog opens a window over the page for a short task with a clear end, such as editing a profile or copying a share link. Until the person saves or cancels, focus stays inside it and the page behind can't be used. To confirm something destructive, reach for an Alert Dialog, which a click outside won't dismiss. A long form or a set of filters fits better in a Sheet that slides in from the edge of the screen.",
    file: "src/ui/dialog.rs",
    source: include_str!("../ui/dialog.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css")), 
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::dialog::*;

view! {
    <Dialog>
        <DialogTrigger>"Open Dialog"</DialogTrigger>
        <DialogContent>
            <DialogHeader>
                <DialogTitle>"Edit profile"</DialogTitle>
                <DialogDescription>"Make changes to your profile here."</DialogDescription>
            </DialogHeader>
            <DialogFooter>
                <DialogClose>"Cancel"</DialogClose>
            </DialogFooter>
        </DialogContent>
    </Dialog>
}"#,
    a11y: "The window is the browser's own modal `<dialog>`, named by DialogTitle, an `<h2>`, and described by DialogDescription. While it is open, Tab stays inside it, the page behind is inert and hidden from screen readers, and Escape closes it and returns focus to the trigger. Give every dialog a title, hidden with `sr-only` when the design shows none.",
    keys: &[
        ("Enter / Space", "When focus is on the trigger, opens the dialog."),
        ("Tab / Shift + Tab", "Moves focus between the focusable elements in the dialog."),
        ("Esc", "Closes the dialog and moves focus back to the trigger."),
    ],
    demos: &[
        ("animated", "Animated", "Choose the edge the panel tips from as the backdrop dims and blurs. Escape closes the dialog."),
        ("close_button", "Custom Close Button", "Share opens a read-only link with a labeled Close button in the footer."),
        ("no_close_button", "No close button", "`show_close_button` set to false on DialogContent removes the corner X. This one holds only a title and a sentence, so Escape and a click outside are the only ways out."),
        ("controlled", "Controlled", "The name shown above the Edit name button is page state. The dialog's open state lives in a signal too, and Save stores the new name and then closes the dialog, while Cancel still goes through DialogClose. Hold the state yourself whenever closing depends on your code."),
        ("sticky_footer", "Sticky Footer", "The header and Close button stay in view while the terms scroll in a keyboard-focusable DialogBody."),
        ("scrollable_content", "Scrollable Content", "The title stays in view while the release notes scroll. Close with the corner button or Escape."),
        ("rtl", "RTL", "Edit a profile in Arabic or Hebrew. The labels and footer follow the reading direction, and the localized corner close button sits on the left."),
    ],
    demo_source: include_str!("dialog.rs"),
    render,
    api: &[
        ("Dialog", &[("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that.")]),
        ("DialogTrigger / DialogClose", &[("variant", "Variant", "Outline", "The button's variant."), ("size", "Size", "Md", "The button's size.")]),
        (
            "DialogContent",
            &[
                ("show_close_button", "bool", "true", "The X in the corner."),
                ("close_label", "&str", "Close", "The accessible name of the corner close button."),
                ("dismissible", "bool", "true", "A press outside closes it."),
                ("role", "&'static str", "\"dialog\"", "`alertdialog` for an Alert Dialog."),
                ("from", "Signal<DialogDirection>", "Top", "The edge the animated panel tips from."),
                ("class", "String", "\"\"", "Extra classes; a width replaces `sm:max-w-sm`."),
            ],
        ),
        ("DialogBody", &[("label", "Option<&str>", "None", "Names a scrollable region and makes it keyboard-focusable."), ("class", "String", "\"\"", "Extra classes for the scroll region.")]),
        ("DialogHeader / DialogTitle / DialogDescription / DialogFooter", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, close_button, no_close_button, controlled, sticky_footer, scrollable_content, rtl);

// <hero>
fn hero() -> impl IntoView {
    let open = RwSignal::new(false);
    view! {
        <Dialog open=open>
            <DialogTrigger>"Open Dialog"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Edit profile"</DialogTitle>
                    <DialogDescription>"Make changes to your profile here. Click save when you're done."</DialogDescription>
                </DialogHeader>
                <DialogBody class="flex flex-col gap-4">
                    <Field>
                        <FieldLabel html_for="profile-name">"Name"</FieldLabel>
                        <Input attr:id="profile-name" attr:value="Pedro Duarte" attr:autofocus=true />
                    </Field>
                    <Field>
                        <FieldLabel html_for="profile-username">"Username"</FieldLabel>
                        <Input attr:id="profile-username" attr:value="@peduarte" />
                    </Field>
                </DialogBody>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <Button on:click=move |_| open.set(false)>"Save changes"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let from = RwSignal::new(DialogDirection::Top);
    view! {
        <div class="flex max-w-full flex-wrap items-center justify-center gap-3">
            <label class="text-sm font-medium" for="dialog-animation-direction">"Animation direction"</label>
            <Select id="dialog-animation-direction" label="Animation direction" class="min-w-24"
                on_change=move |value: String| from.set(match value.as_str() {
                    "bottom" => DialogDirection::Bottom,
                    "left" => DialogDirection::Left,
                    "right" => DialogDirection::Right,
                    _ => DialogDirection::Top,
                })>
                <option value="top">"Top"</option>
                <option value="bottom">"Bottom"</option>
                <option value="left">"Left"</option>
                <option value="right">"Right"</option>
            </Select>
            <Dialog animated=true>
                <DialogTrigger>"Show project details"</DialogTrigger>
                <DialogContent from=from>
                    <DialogHeader>
                        <DialogTitle>"Project details"</DialogTitle>
                        <DialogDescription>"This project is ready for review."</DialogDescription>
                    </DialogHeader>
                    <DialogFooter><DialogClose>"Done"</DialogClose></DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
// </animated>

// <close_button>
fn close_button() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Share"</DialogTrigger>
            <DialogContent class="sm:max-w-md" show_close_button=false>
                <DialogHeader>
                    <DialogTitle>"Share link"</DialogTitle>
                    <DialogDescription>"Anyone who has this link will be able to view this."</DialogDescription>
                </DialogHeader>
                <Field>
                    <FieldLabel html_for="share-link" class="sr-only">"Link"</FieldLabel>
                    <Input attr:id="share-link" attr:readonly=true attr:value="https://ui.shadcn.com/docs/installation" />
                </Field>
                <DialogFooter class="sm:justify-start">
                    <DialogClose>"Close"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </close_button>

// <no_close_button>
fn no_close_button() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"No Close Button"</DialogTrigger>
            <DialogContent show_close_button=false>
                <DialogHeader>
                    <DialogTitle>"No Close Button"</DialogTitle>
                    <DialogDescription>
                        "This dialog doesn't have a close button in the top-right corner. Press Escape or click outside to close it."
                    </DialogDescription>
                </DialogHeader>
            </DialogContent>
        </Dialog>
    }
}
// </no_close_button>

// <controlled>
fn controlled() -> impl IntoView {
    let open = RwSignal::new(false);
    let name = RwSignal::new("Pedro Duarte".to_string());
    let draft = RwSignal::new(name.get_untracked());
    Effect::new(move |_| {
        if open.get() {
            draft.set(name.get_untracked());
        }
    });
    view! {
        <div class="flex flex-col items-center gap-3">
            <p class="text-sm text-muted-foreground">"Name: " {name}</p>
            <Dialog open=open>
                <DialogTrigger>"Edit name"</DialogTrigger>
                <DialogContent>
                    <DialogHeader>
                        <DialogTitle>"Edit name"</DialogTitle>
                        <DialogDescription>"The name people see on your profile."</DialogDescription>
                    </DialogHeader>
                    <DialogBody>
                        <Field>
                            <FieldLabel html_for="edit-name">"Name"</FieldLabel>
                            <Input attr:id="edit-name" prop:value=move || draft.get()
                                on:input=move |ev| draft.set(event_target_value(&ev)) />
                        </Field>
                    </DialogBody>
                    <DialogFooter>
                        <DialogClose>"Cancel"</DialogClose>
                        <Button
                            on:click=move |_| {
                                if !draft.get_untracked().trim().is_empty() {
                                    name.set(draft.get_untracked());
                                }
                                open.set(false);
                            }
                        >
                            "Save"
                        </Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
        </div>
    }
}
// </controlled>

// <sticky_footer>
fn sticky_footer() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Sticky Footer"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Terms of service"</DialogTitle>
                    <DialogDescription>"Please read the terms before you continue."</DialogDescription>
                </DialogHeader>
                <DialogBody label="Terms of service" class="max-h-[50dvh]">
                    {(1..=10)
                        .map(|n| view! {
                            <p class="mb-4 leading-normal">
                                {format!("{n}. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam, quis nostrud exercitation ullamco laboris.")}
                            </p>
                        })
                        .collect_view()}
                </DialogBody>
                <DialogFooter>
                    <DialogClose>"Close"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </sticky_footer>

// <scrollable_content>
fn scrollable_content() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Scrollable Content"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Release notes"</DialogTitle>
                    <DialogDescription>"What changed in this version."</DialogDescription>
                </DialogHeader>
                <DialogBody label="Release notes" class="max-h-[50dvh]">
                    {(1..=10)
                        .map(|n| view! {
                            <p class="mb-4 leading-normal">
                                {format!("{n}. Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod tempor incididunt ut labore et dolore magna aliqua.")}
                            </p>
                        })
                        .collect_view()}
                </DialogBody>
            </DialogContent>
        </Dialog>
    }
}
// </scrollable_content>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    let open = RwSignal::new(false);
    let saved = RwSignal::new(false);
    view! {
        <div dir="rtl" lang=lang.code() class="grid justify-items-center gap-3">
            <Dialog open=open>
                <DialogTrigger>{lang.text("تعديل الملف الشخصي", "עריכת פרופיל")}</DialogTrigger>
                <DialogContent close_label=lang.text("إغلاق", "סגירה")>
                    <DialogHeader>
                        <DialogTitle>{lang.text("تعديل الملف الشخصي", "עריכת פרופיל")}</DialogTitle>
                        <DialogDescription>{lang.text("حدّث الاسم واسم المستخدم الظاهرين للزملاء.", "עדכנו את השם ואת שם המשתמש שיוצגו לעמיתים.")}</DialogDescription>
                    </DialogHeader>
                    <DialogBody>
                        <form id="rtl-profile-form" on:submit=move |event: leptos::ev::SubmitEvent| {
                            event.prevent_default();
                            saved.set(true);
                            open.set(false);
                        }>
                            <FieldGroup>
                                <Field>
                                    <FieldLabel html_for="rtl-profile-name">{lang.text("الاسم", "שם")}</FieldLabel>
                                    <Input attr:id="rtl-profile-name" attr:dir="auto" attr:required=true
                                        attr:value=lang.text("ليلى نور", "ליאת אור") />
                                </Field>
                                <Field>
                                    <FieldLabel html_for="rtl-profile-username">{lang.text("اسم المستخدم", "שם משתמש")}</FieldLabel>
                                    <Input attr:id="rtl-profile-username" attr:dir="ltr" attr:required=true attr:value="studio.editor" />
                                </Field>
                            </FieldGroup>
                        </form>
                    </DialogBody>
                    <DialogFooter>
                        <DialogClose>{lang.text("إلغاء", "ביטול")}</DialogClose>
                        <Button attr:r#type="submit" attr:form="rtl-profile-form">{lang.text("حفظ التغييرات", "שמירת שינויים")}</Button>
                    </DialogFooter>
                </DialogContent>
            </Dialog>
            <p role="status" class="text-sm text-muted-foreground">
                {move || saved.get().then(|| lang.text("تم حفظ التغييرات في المعاينة.", "השינויים נשמרו בתצוגה המקדימה."))}
            </p>
        </div>
    }
}
// </rtl>
