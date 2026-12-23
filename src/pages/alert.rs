use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::alert::*;
use crate::ui::button::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "alert",
    group: "Feedback",
    title: "Alert",
    icon: crate::icons::ALERT,
    summary: "An alert that keeps a success, warning or error message in the page, with an icon, a title and an optional action button.",
    intro: "An alert is a bordered box in the flow of the page that holds one message: an icon, a title, a line or two of description and an optional next step. It stays until your code removes it, so it suits news the reader may look back at, such as a failed payment above the form they have to fix. For a message that should show briefly and go away by itself, use a Toast. When the reader has to answer before going on, use an Alert Dialog.",
    file: "src/ui/alert.rs",
    source: include_str!("../ui/alert.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::alert::*;

view! {
    <Alert class="max-w-md">
        <Icon d=CIRCLE_CHECK />
        <AlertTitle>"Payment successful"</AlertTitle>
        <AlertDescription>"A receipt has been sent to your email address."</AlertDescription>
    </Alert>
}"#,
    a11y: "Alert renders a div with `role=\"alert\"`, which makes it an assertive live region: when one is added to the page or its text changes, a screen reader announces it straight away, ahead of whatever it was reading. Keep that for news that can't wait, such as a failed payment, and pass `role=\"status\"` for a confirmation that can wait its turn. The icon means nothing to a screen reader and is hidden from it, so let the title say what happened. AlertTitle is a div, not a heading, so the alert doesn't appear in the page's outline.",
    keys: &[],
    demos: &[
        ("basic", "Basic", "A confirmation that the account was updated, with a check icon, a title and one sentence saying the profile was saved. This is the default variant, on the card background with nothing tinted. Use it after a save, when the reader may glance back to check that it worked. The icon is hidden from screen readers, so the title alone has to say what happened."),
        ("destructive", "Destructive", "Payment failed, with `variant` set to `Destructive`, which turns the title, the description and the icon the theme's destructive red while the background stays the card's. Pick it when something the reader did has failed and they have to act on it, and let the description say what to do next. A plan about to expire is a warning, not an error."),
        ("action", "Action", "A notice that dark mode is available, with an Enable button in AlertAction, which pins it to the alert's top end corner. There is no icon, so the title starts at the alert's edge. Use an action when the notice has one obvious next step the reader can take on the spot."),
        ("colors", "Colors", "A notice that the subscription expires in three days, colored amber by classes on Alert for the border, the background and the text, each with a `dark:` version. The title and icon follow the amber, while AlertDescription keeps its own muted color. The built-in `Warning` variant would suit this message, so keep classes like these for a color no variant has, such as your brand's."),
        ("rtl", "RTL", "The payment confirmation and dark mode notice in Arabic or Hebrew. The icons, text, and padding follow the reading direction."),
    ],
    demo_source: include_str!("alert.rs"),
    render,
    api: &[
        (
            "Alert",
            &[
                ("variant", "AlertVariant", "Default", "`Default`, `Destructive`, `Info`, `Success` or `Warning`."),
                ("role", "String", "\"alert\"", "`status` for news that can wait its turn."),
                ("class", "String", "\"\"", "Extra classes."),
            ],
        ),
        ("AlertTitle / AlertDescription / AlertAction", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, basic, destructive, action, colors, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-md items-start gap-4">
            <Alert>
                <Icon d=CIRCLE_CHECK />
                <AlertTitle>"Payment successful"</AlertTitle>
                <AlertDescription>"Your payment of $29.99 has been processed. A receipt has been sent to your email address."</AlertDescription>
            </Alert>
            <Alert>
                <Icon d=INFO />
                <AlertTitle>"New feature available"</AlertTitle>
                <AlertDescription>"We've added dark mode support. You can enable it in your account settings."</AlertDescription>
            </Alert>
        </div>
    }
}
// </hero>

// <basic>
fn basic() -> impl IntoView {
    view! {
        <Alert class="max-w-md">
            <Icon d=CIRCLE_CHECK />
            <AlertTitle>"Account updated successfully"</AlertTitle>
            <AlertDescription>"Your profile information has been saved. Changes will be reflected immediately."</AlertDescription>
        </Alert>
    }
}
// </basic>

// <destructive>
fn destructive() -> impl IntoView {
    view! {
        <Alert class="max-w-md" variant=AlertVariant::Destructive>
            <Icon d=CIRCLE_ALERT />
            <AlertTitle>"Payment failed"</AlertTitle>
            <AlertDescription>"Your payment could not be processed. Please check your payment method and try again."</AlertDescription>
        </Alert>
    }
}
// </destructive>

// <action>
fn action() -> impl IntoView {
    view! {
        <Alert class="max-w-md">
            <AlertTitle>"Dark mode is now available"</AlertTitle>
            <AlertDescription>"Enable it under your profile settings to get started."</AlertDescription>
            <AlertAction><Button size=Size::Xs>"Enable"</Button></AlertAction>
        </Alert>
    }
}
// </action>

// <colors>
fn colors() -> impl IntoView {
    view! {
        <Alert class="max-w-md border-amber-200 bg-amber-50 text-amber-900 dark:border-amber-900 dark:bg-amber-950 dark:text-amber-50">
            <Icon d=ALERT />
            <AlertTitle>"Your subscription will expire in 3 days."</AlertTitle>
            <AlertDescription>"Renew now to avoid service interruption or upgrade to a paid plan to continue using the service."</AlertDescription>
        </Alert>
    }
}
// </colors>

// <rtl>
fn rtl() -> impl IntoView {
    let lang = RtlLanguage::current();
    view! {
        <div class="grid w-full max-w-md items-start gap-4" dir="rtl" lang=lang.code()>
            <Alert>
                <Icon d=CIRCLE_CHECK />
                <AlertTitle>{lang.text("تم الدفع بنجاح", "התשלום התקבל")}</AlertTitle>
                <AlertDescription>{lang.text(
                    "استلمنا دفعتك البالغة 29.99 دولارًا وأرسلنا الإيصال إلى بريدك الإلكتروني.",
                    "קיבלנו את התשלום בסך 29.99 דולר ושלחנו קבלה לכתובת הדוא״ל שלך.",
                )}</AlertDescription>
            </Alert>
            <Alert>
                <Icon d=INFO />
                <AlertTitle>{lang.text("ميزة جديدة متاحة", "תכונה חדשה זמינה")}</AlertTitle>
                <AlertDescription>{lang.text(
                    "أصبح بإمكانك تفعيل الوضع الداكن من إعدادات الحساب.",
                    "כעת אפשר להפעיל מצב כהה בהגדרות החשבון.",
                )}</AlertDescription>
            </Alert>
        </div>
    }
}
// </rtl>
