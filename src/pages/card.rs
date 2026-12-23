use crate::examples::rtl_locale::RtlLanguage;
use crate::icons::*;
use crate::site::Doc;
use crate::ui::badge::*;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::card::*;
use crate::ui::field::*;
use crate::ui::input::Input;
use crate::ui::toggle::{ToggleSize, ToggleVariant};
use crate::ui::toggle_group::*;
use leptos::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};

pub const DOC: Doc = Doc {
    slug: "card",
    group: "Layout",
    title: "Card",
    icon: crate::icons::NAV_CARD,
    summary: "A surface for one subject, with a title, a corner action, a body and a footer, sized for a login or a pricing plan.",
    intro: "A card is a surface with its own background and outline that holds one subject: a title with a short description under it, an optional action in the top corner, the body, and a footer for the buttons. Reach for it when a block has to stand on its own, like a login form, a pricing plan or an upcoming event. For rows that repeat, such as files or team members, an Item is lighter. To put several panels under one heading, use a Frame.",
    file: "src/ui/card.rs",
    source: include_str!("../ui/card.rs"),
    depends: &[],
    extra_files: &[
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::card::*;

view! {
    <Card>
        <CardHeader>
            <CardTitle>"Card Title"</CardTitle>
            <CardDescription>"Card Description"</CardDescription>
            <CardAction>"Card Action"</CardAction>
        </CardHeader>
        <CardContent><p>"Card Content"</p></CardContent>
        <CardFooter><p>"Card Footer"</p></CardFooter>
    </Card>
}"#,
    a11y: "The card is a plain div with no role, and it takes no focus or keys of its own. The links, fields and buttons inside it keep their own semantics and tab order. CardTitle renders an h2, so each title is a heading a screen reader can jump to. Make sure that level fits the page, and change it where the cards sit under an h2 of their own.",
    keys: &[],
    demos: &[
        ("small", "Small", "The Scheduled reports feature card sets `size` to `CardSize::Sm` on Card, which tightens `--card-spacing`, and pairs it with small buttons in the footer. Reach for it in a grid of feature cards or a hint beside a settings form, where a full-size card would outweigh what is around it. A form people fill in reads better at the default size."),
        ("spacing", "Spacing", "A toggle above the login card sets `--card-spacing` to 16, 20, 24 or 32 pixels, and the side insets of every part and the gaps between them follow that one value. Set the variable with a class on Card when the default is too tight for a marketing page or too loose for a dense admin screen."),
        ("nested", "Nested cards", "An outer small card uses a custom inset. The inner card has its own default spacing and footer."),
        ("edge_to_edge", "Edge to edge", "The terms of service scroll in a muted box that reaches both side edges of the card: it takes `-mx-(--card-spacing)` and puts the same value back as padding, and a negative bottom margin on CardContent closes the gap above the footer. The box is a named region in the tab order, so a keyboard can scroll it. Use this for an agreement, a table or a log."),
        ("image", "Image", "A cover image sits flush with the top edge of the card. The Featured badge and event details stay below the image."),
        ("rtl", "RTL", "A login card in Arabic or Hebrew. The sign-up action and forgot-password link stay at the inline end while the email address reads left to right."),
    ],
    demo_source: include_str!("card.rs"),
    render,
    api: &[
        ("Card", &[("size", "CardSize", "Default", "`Sm` tightens `--card-spacing` to 12 pixels."), ("class", "MaybeProp<String>", "None", "Extra classes, such as `[--card-spacing:--spacing(6)]`.")]),
        ("CardHeader", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CardTitle", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CardDescription", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CardAction", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CardContent", &[("class", "String", "\"\"", "Extra classes.")]),
        ("CardFooter", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, small, spacing, nested, edge_to_edge, image, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! { <LoginCard class="w-full max-w-sm" /> }
}

#[component]
fn LoginCard(
    #[prop(optional, into)] class: MaybeProp<String>,
    #[prop(optional)] language: Option<RtlLanguage>,
) -> impl IntoView {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let form = format!("card-login-{id}");
    let form_id = form.clone();
    let heading = format!("card-login-heading-{id}");
    let labelled_by = heading.clone();
    let email = format!("card-email-{id}");
    let password = format!("card-password-{id}");
    let t = move |en, ar, he| language.map_or(en, |lang| lang.text(ar, he));
    let status = RwSignal::new("");
    view! {
        <Card class=class attr:dir=if language.is_some() { "rtl" } else { "ltr" }
            attr:lang=language.map_or("en", RtlLanguage::code)>
            <CardHeader>
                <CardTitle attr:id=heading>{t("Login to your account", "تسجيل الدخول إلى حسابك", "כניסה לחשבון")}</CardTitle>
                <CardDescription>{t("Enter your email below to login to your account", "أدخل بريدك الإلكتروني أدناه لتسجيل الدخول إلى حسابك", "הזינו את כתובת הדוא״ל כדי להיכנס לחשבון.")}</CardDescription>
                <CardAction>
                    <Button variant=Variant::Link class="h-auto! min-h-8 whitespace-normal! py-1.5"
                        on:click=move |_| status.set(t("Sign-up preview selected.", "تم اختيار معاينة إنشاء حساب.", "נבחרה תצוגת ההרשמה."))>
                        {t("Sign Up", "إنشاء حساب", "יצירת חשבון")}
                    </Button>
                </CardAction>
            </CardHeader>
            <CardContent>
                <form id=form_id aria-labelledby=labelled_by class="flex flex-col gap-6" on:submit=move |event| {
                    event.prevent_default();
                    status.set(t("Demo form submitted.", "تم إرسال نموذج المعاينة.", "טופס ההדגמה נשלח."));
                }>
                    <Field class="gap-2">
                        <FieldLabel html_for=email.clone() class="leading-snug">{t("Email", "البريد الإلكتروني", "דוא״ל")}</FieldLabel>
                        <Input attr:id=email attr:placeholder="m@example.com" attr:dir="ltr"
                            attr:name="email" attr:autocomplete="username" attr:required=true attr:r#type="email" />
                    </Field>
                    <Field class="gap-2">
                        <div class="flex flex-wrap items-center gap-x-2 gap-y-1">
                            <FieldLabel html_for=password.clone() class="leading-snug">{t("Password", "كلمة المرور", "סיסמה")}</FieldLabel>
                            <button type="button" class="ms-auto text-end text-sm underline-offset-4 hover:underline"
                                on:click=move |_| status.set(t("Password reset preview selected.", "تم اختيار معاينة إعادة تعيين كلمة المرور.", "נבחרה תצוגת איפוס הסיסמה."))>
                                {t("Forgot your password?", "نسيت كلمة المرور؟", "שכחתם את הסיסמה?")}
                            </button>
                        </div>
                        <Input attr:id=password attr:name="password" attr:autocomplete="current-password"
                            attr:required=true attr:r#type="password" />
                    </Field>
                </form>
            </CardContent>
            <CardFooter class="flex-col gap-2">
                <Button class="w-full" attr:r#type="submit" attr:form=form>
                    {t("Login", "تسجيل الدخول", "כניסה")}
                </Button>
                <Button class="h-auto! min-h-8 w-full whitespace-normal! py-1.5" variant=Variant::Outline
                    on:click=move |_| status.set(t("Google sign-in preview selected.", "تم اختيار معاينة تسجيل الدخول باستخدام Google.", "נבחרה תצוגת הכניסה באמצעות Google."))>
                    <span>{t("Login with ", "تسجيل الدخول باستخدام ", "כניסה באמצעות ")}<bdi dir="ltr">"Google"</bdi></span>
                </Button>
                <p role="status" class="text-center text-sm text-muted-foreground" class:sr-only=move || status.get().is_empty()>{status}</p>
            </CardFooter>
        </Card>
    }
}
// </hero>

// <small>
fn small() -> impl IntoView {
    let points = ["Choose a schedule (daily, or weekly).", "Send to channels or specific teammates.", "Include charts, tables, and key metrics."];
    view! {
        <Card class="mx-auto w-full max-w-xs" size=CardSize::Sm>
            <CardHeader>
                <CardTitle>"Scheduled reports"</CardTitle>
                <CardDescription>"Weekly snapshots. No more manual exports."</CardDescription>
            </CardHeader>
            <CardContent>
                <ul class="grid gap-2 py-2 text-sm">
                    {points
                        .map(|point| {
                            view! {
                                <li class="flex gap-2">
                                    <span class="mt-0.5 flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=CHEVRON_RIGHT /></span>
                                    <span>{point}</span>
                                </li>
                            }
                        })
                        .collect_view()}
                </ul>
            </CardContent>
            <CardFooter class="flex-col gap-2">
                <Button class="h-auto! min-h-7 w-full whitespace-normal! py-1" size=Size::Sm>"Set up scheduled reports"</Button>
                <Button class="h-auto! min-h-7 w-full whitespace-normal! py-1" size=Size::Sm variant=Variant::Outline>"See what's new"</Button>
            </CardFooter>
        </Card>
    }
}
// </small>

// <spacing>
fn spacing() -> impl IntoView {
    // Each class is written out whole, so Tailwind finds it.
    let options = [("4", "16px", "[--card-spacing:--spacing(4)]"), ("5", "20px", "[--card-spacing:--spacing(5)]"), ("6", "24px", "[--card-spacing:--spacing(6)]"), ("8", "32px", "[--card-spacing:--spacing(8)]")];
    let spacing = RwSignal::new(vec!["4".to_string()]);
    let class = move || {
        let picked = spacing.get();
        options.iter().find(|(value, ..)| picked.first().is_some_and(|p| p == value)).map(|(.., class)| class.to_string())
    };
    view! {
        <div class="mx-auto grid w-full max-w-sm min-w-0 grid-cols-[minmax(0,1fr)] gap-4">
            <ToggleGroup
                class="mx-auto max-w-full flex-wrap justify-center"
                label="Card spacing"
                size=ToggleSize::Sm
                variant=ToggleVariant::Outline
                value=spacing
                on_value_change=Callback::new(move |value: Vec<String>| {
                    // Pressing the pressed item again keeps it.
                    if !value.is_empty() {
                        spacing.set(value);
                    }
                })
            >
                {options.map(|(value, label, _)| view! { <ToggleGroupItem value=value>{label}</ToggleGroupItem> }).collect_view()}
            </ToggleGroup>
            <LoginCard class=Signal::derive(class) />
        </div>
    }
}
// </spacing>

// <nested>
fn nested() -> impl IntoView {
    let automatic = RwSignal::new(false);
    view! {
        <Card class="w-full max-w-sm [--card-spacing:--spacing(5)]" size=CardSize::Sm>
            <CardHeader>
                <CardTitle>"Export preferences"</CardTitle>
                <CardDescription>"Manage your recurring exports."</CardDescription>
            </CardHeader>
            <CardContent>
                <Card>
                    <CardHeader>
                        <CardTitle>"Weekly summary"</CardTitle>
                        <CardDescription>"A digest of activity from the past week."</CardDescription>
                    </CardHeader>
                    <CardFooter>
                        <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || automatic.get().to_string()
                            class="h-auto! min-h-7 max-w-full whitespace-normal! py-1 aria-pressed:bg-muted"
                            on:click=move |_| automatic.update(|on| *on = !*on)>
                            "Automatic export"
                        </Button>
                    </CardFooter>
                </Card>
            </CardContent>
        </Card>
    }
}
// </nested>

// <edge_to_edge>
fn edge_to_edge() -> impl IntoView {
    view! {
        <Card class="mx-auto w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Terms of Service"</CardTitle>
                <CardDescription>"Review the terms before accepting the agreement."</CardDescription>
            </CardHeader>
            <CardContent class="-mb-(--card-spacing)">
                // In the tab order, so a keyboard can focus and scroll it.
                <div
                    aria-label="Terms of Service"
                    role="region"
                    tabindex="0"
                    class="-mx-(--card-spacing) flex max-h-48 flex-col gap-4 overflow-y-scroll border-t border-border bg-muted/50 px-(--card-spacing) py-4 text-sm leading-relaxed outline-none focus-visible:ring-[3px] focus-visible:ring-inset focus-visible:ring-ring/50"
                >
                    <p>"These terms govern your use of the workspace, including access to shared documents, project files, and collaboration tools."</p>
                    <p>"You are responsible for the content you upload and for ensuring that your team has the appropriate permissions to view or edit it."</p>
                    <p>"We may update features or limits as the service evolves. When those changes materially affect your workflow, we will notify your workspace administrators."</p>
                    <p>"By continuing, you agree to keep your account credentials secure and to follow your organization's acceptable use policies."</p>
                </div>
            </CardContent>
            <CardFooter class="flex-wrap justify-end gap-2">
                <Button variant=Variant::Outline>"Decline"</Button>
                <Button>"Accept"</Button>
            </CardFooter>
        </Card>
    }
}
// </edge_to_edge>

// <image>
fn image() -> impl IntoView {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    let details_id = format!("card-event-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let details = RwSignal::new(false);
    view! {
        <Card class="mx-auto w-full max-w-sm">
            <img
                alt="Event cover"
                class="aspect-video w-full object-cover brightness-75 grayscale dark:brightness-60"
                height="360"
                width="640"
                src="https://avatar.vercel.sh/shadcn1"
            />
            <CardHeader>
                <CardTitle>"Design systems meetup"</CardTitle>
                <CardDescription>"A practical talk on component APIs, accessibility, and shipping faster."</CardDescription>
                <CardAction><Badge variant=BadgeVariant::Secondary>"Featured"</Badge></CardAction>
            </CardHeader>
            <CardContent attr:id=details_id.clone() attr:hidden=move || !details.get()>
                <p>"A 45-minute talk followed by a live Q&A."</p>
            </CardContent>
            <CardFooter>
                <Button class="w-full" attr:aria-expanded=move || details.get().to_string()
                    attr:aria-controls=details_id.clone() on:click=move |_| details.update(|open| *open = !*open)>
                    {move || if details.get() { "Hide event details" } else { "View Event" }}
                </Button>
            </CardFooter>
        </Card>
    }
}
// </image>

// <rtl>
pub(crate) fn rtl() -> impl IntoView {
    view! { <LoginCard language=RtlLanguage::current() class="w-full max-w-sm" /> }
}
// </rtl>
