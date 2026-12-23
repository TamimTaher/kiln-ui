use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::{Icon, SHARE, TRASH};
use crate::site::Doc;
use crate::ui::alert_dialog::*;
use crate::ui::button::Variant;
use crate::ui::select::Select;
use leptos::prelude::*;
use std::time::Duration;

pub const DOC: Doc = Doc {
    slug: "alert-dialog",
    group: "Overlays",
    title: "Alert Dialog",
    icon: crate::icons::NAV_ALERT_DIALOG,
    summary: "A confirmation that asks before something can't be undone, ignores clicks outside, and has a compact size and an icon slot.",
    intro: "An alert dialog stops the page to ask one question before something that can't be undone, such as deleting an account or leaving with unsaved changes. A click outside doesn't dismiss it, so the answer is always Cancel or the action, chosen on purpose. When people have fields to fill in or options to pick, use a Dialog. A message that needs no answer belongs in an Alert on the page.",
    file: "src/ui/alert_dialog.rs",
    source: include_str!("../ui/alert_dialog.rs"),
    depends: &["dialog", "button"],
    extra_files: &[("src/ui/overlay_motion.css", include_str!("../ui/overlay_motion.css"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::alert_dialog::*;

view! {
    <AlertDialog>
        <AlertDialogTrigger>"Show Dialog"</AlertDialogTrigger>
        <AlertDialogContent>
            <AlertDialogHeader>
                <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                <AlertDialogDescription>"This action cannot be undone."</AlertDialogDescription>
            </AlertDialogHeader>
            <AlertDialogFooter>
                <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                <AlertDialogAction>"Continue"</AlertDialogAction>
            </AlertDialogFooter>
        </AlertDialogContent>
    </AlertDialog>
}"#,
    a11y: "The window has the alertdialog role, which tells a screen reader it is waiting for an answer, and AlertDialogTitle gives it its name. Focus stays inside until it closes, the page behind is inert, and Escape closes it as Cancel would, returning focus to the trigger. AlertDialogCancel receives focus by default, including when the description contains links.",
    keys: &[
        ("Enter / Space", "On the trigger, opens the dialog. On a button, presses it."),
        ("Tab / Shift + Tab", "Moves focus between the buttons, staying inside."),
        ("Esc", "Closes the dialog as Cancel would and returns focus to the trigger."),
    ],
    demos: &[
        ("animated", "Animated", "Choose the edge the confirmation tips from. The backdrop dims while the panel enters, and Cancel receives focus first. Import `overlay_motion.css` when using the variant in your app."),
        ("basic", "Basic", "The account deletion question: a title asking if they are sure, one sentence on what is lost, and Cancel ahead of Continue in the footer. Both buttons close the dialog. Start from this for any yes-or-no question that needs no icon."),
        ("small", "Small", "`size` set to `Sm` on AlertDialogContent narrows the panel around a permission prompt: one question, one sentence, and Don't allow beside Allow in two equal columns. Use the small size when the whole message fits in a line or two."),
        ("media", "Media", "A prompt titled Share this project?, with an icon in AlertDialogMedia and a sentence saying anyone with the link can view and edit it. An icon helps when an app asks several similar questions and people should tell them apart at a glance."),
        ("small_media", "Small media", "The small size and an icon together: a Bluetooth mark in AlertDialogMedia over the question about a Bluetooth accessory, with Don't allow and Allow side by side. This suits device and connection prompts."),
        ("destructive", "Destructive", "Deleting a chat, with a destructive trigger and action and a matching trash icon. The description includes a Settings link, and focus starts on Cancel."),
        ("async_action", "Async action", "Pressing Delete starts a request, faked here with a timer, and the dialog stays open with Delete disabled until the request finishes, then closes from the open state the demo holds. `close` set to false on the action keeps it from closing at once."),
        ("rtl", "RTL", "Two confirmations in Arabic or Hebrew. The account prompt uses the default size, and the Bluetooth prompt uses the compact size."),
    ],
    demo_source: include_str!("alert_dialog.rs"),
    render,
    api: &[
        ("AlertDialog", &[
            ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
            ("animated", "bool", "false", "Enable the panel and backdrop animation."),
        ]),
        ("AlertDialogContent", &[
            ("size", "AlertDialogSize", "Default", "`Sm` or `Default`."),
            ("from", "Signal<AlertDialogDirection>", "Top", "The physical edge the animated panel tips from. Choose `Top`, `Bottom`, `Left`, or `Right`."),
        ]),
        ("AlertDialogCancel", &[("autofocus", "bool", "true", "Receives focus when the dialog opens."), ("class", "String", "\"\"", "Extra classes.")]),
        (
            "AlertDialogAction",
            &[
                ("variant", "Variant", "Default", "The button's variant."),
                ("close", "bool", "true", "Closes the dialog when pressed."),
                ("disabled", "MaybeProp<bool>", "false", "Blocks presses."),
                ("on_click", "Option<Callback<()>>", "None", "Runs when pressed."),
            ],
        ),
        ("AlertDialogTrigger / AlertDialogMedia / AlertDialogHeader / AlertDialogTitle / AlertDialogDescription / AlertDialogFooter", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, animated, basic, small, media, small_media, destructive, async_action, rtl);

// <bluetooth-icon>
const BLUETOOTH: &str = "M7 7l10 10-5 5V2l5 5L7 17";
// </bluetooth-icon>

// <hero>
fn hero() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Dialog"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This action cannot be undone. This will permanently delete your account from our servers."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </hero>

// <animated>
fn animated() -> impl IntoView {
    let from = RwSignal::new(AlertDialogDirection::Top);
    view! {
        <div class="flex max-w-full flex-wrap items-center justify-center gap-3">
            <label class="text-sm font-medium" for="alert-dialog-animation-direction">"Animation direction"</label>
            <Select id="alert-dialog-animation-direction" label="Animation direction" class="min-w-24"
                on_change=move |value: String| from.set(match value.as_str() {
                    "bottom" => AlertDialogDirection::Bottom,
                    "left" => AlertDialogDirection::Left,
                    "right" => AlertDialogDirection::Right,
                    _ => AlertDialogDirection::Top,
                })>
                <option value="top">"Top"</option>
                <option value="bottom">"Bottom"</option>
                <option value="left">"Left"</option>
                <option value="right">"Right"</option>
            </Select>
            <AlertDialog animated=true>
                <AlertDialogTrigger>"Archive draft"</AlertDialogTrigger>
                <AlertDialogContent from=from>
                    <AlertDialogHeader>
                        <AlertDialogTitle>"Archive this draft?"</AlertDialogTitle>
                        <AlertDialogDescription>"You can restore it from the archive later."</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                        <AlertDialogAction>"Archive"</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    }
}
// </animated>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Delete account"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Are you absolutely sure?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This action cannot be undone. This will permanently delete your account from our servers."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Continue"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </basic>

// <small>
fn small() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Show Dialog"</AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Allow notifications?"</AlertDialogTitle>
                    <AlertDialogDescription>"We'll only tell you about replies and mentions."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Don't allow"</AlertDialogCancel>
                    <AlertDialogAction>"Allow"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </small>

// <media>
fn media() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Share Project"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=SHARE /></AlertDialogMedia>
                    <AlertDialogTitle>"Share this project?"</AlertDialogTitle>
                    <AlertDialogDescription>"Anyone with the link will be able to view and edit this project."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction>"Share"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </media>

// <small_media>
fn small_media() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger>"Connect Device"</AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogMedia><Icon d=BLUETOOTH /></AlertDialogMedia>
                    <AlertDialogTitle>"Allow accessory to connect?"</AlertDialogTitle>
                    <AlertDialogDescription>"Do you want to allow the Bluetooth keyboard to connect?"</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Don't allow"</AlertDialogCancel>
                    <AlertDialogAction>"Allow"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </small_media>

// <destructive>
fn destructive() -> impl IntoView {
    view! {
        <AlertDialog>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete Chat"</AlertDialogTrigger>
            <AlertDialogContent size=AlertDialogSize::Sm>
                <AlertDialogHeader>
                    <AlertDialogMedia class="bg-destructive/10 text-destructive"><Icon d=TRASH /></AlertDialogMedia>
                    <AlertDialogTitle>"Delete chat?"</AlertDialogTitle>
                    <AlertDialogDescription>
                        "This permanently deletes this chat. Visit "
                        <a href="/blocks/settings">"Settings"</a>
                        " to manage saved information."
                    </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive>"Delete"</AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </destructive>

// <async_action>
fn async_action() -> impl IntoView {
    let open = RwSignal::new(false);
    let busy = RwSignal::new(false);
    // Stands in for a request that takes two seconds.
    let delete = move |_: ()| {
        busy.set(true);
        set_timeout(
            move || {
                busy.set(false);
                open.set(false);
            },
            Duration::from_secs(2),
        );
    };
    view! {
        <AlertDialog open=open>
            <AlertDialogTrigger variant=Variant::Destructive>"Delete project"</AlertDialogTrigger>
            <AlertDialogContent>
                <AlertDialogHeader>
                    <AlertDialogTitle>"Delete this project?"</AlertDialogTitle>
                    <AlertDialogDescription>"Its files and history will be gone for good."</AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                    <AlertDialogCancel>"Cancel"</AlertDialogCancel>
                    <AlertDialogAction variant=Variant::Destructive close=false disabled=busy on_click=delete>
                        {move || if busy.get() { "Deleting..." } else { "Delete" }}
                    </AlertDialogAction>
                </AlertDialogFooter>
            </AlertDialogContent>
        </AlertDialog>
    }
}
// </async_action>

// <rtl>
// Include demo: bluetooth-icon
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div dir="rtl" lang=lang.code() class="flex flex-wrap gap-2">
            <AlertDialog>
                <AlertDialogTrigger>{lang.text("حذف الحساب", "מחיקת החשבון")}</AlertDialogTrigger>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{lang.text("هل تريد حذف الحساب؟", "למחוק את החשבון?")}</AlertDialogTitle>
                        <AlertDialogDescription>{lang.text(
                            "سيُحذف الحساب نهائيًا ولا يمكن التراجع عن ذلك.",
                            "החשבון יימחק לצמיתות. אי אפשר לבטל פעולה זו.",
                        )}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{lang.text("إلغاء", "ביטול")}</AlertDialogCancel>
                        <AlertDialogAction>{lang.text("متابعة", "המשך")}</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
            <AlertDialog>
                <AlertDialogTrigger>{lang.text("توصيل جهاز", "חיבור התקן")}</AlertDialogTrigger>
                <AlertDialogContent size=AlertDialogSize::Sm>
                    <AlertDialogHeader>
                        <AlertDialogMedia><Icon d=BLUETOOTH /></AlertDialogMedia>
                        <AlertDialogTitle>{lang.text("السماح بتوصيل الملحق؟", "לאפשר חיבור של האביזר?")}</AlertDialogTitle>
                        <AlertDialogDescription>{lang.text(
                            "تطلب لوحة مفاتيح بلوتوث الاتصال بجهازك.",
                            "מקלדת Bluetooth מבקשת להתחבר למכשיר שלך.",
                        )}</AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{lang.text("عدم السماح", "דחייה")}</AlertDialogCancel>
                        <AlertDialogAction>{lang.text("سماح", "אישור")}</AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    }
}
// </rtl>
