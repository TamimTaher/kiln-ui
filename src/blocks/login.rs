//! Login blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, KEY};
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::input_otp::{InputOtp, OtpPattern};
use crate::ui::label::Label;
use crate::ui::separator::Separator;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

pub const GALLERY: Gallery = Gallery {
    slug: "login",
    title: "Login",
    summary: "Signing in: a centered form, a form beside the reasons to sign in, and a way in with a backup code.",
    examples: &[
        ("login-card-centered", "Centered Sign In Login", "Centered form", "A sign-in card in the middle of the page: email, password, a way to stay signed in, and a second way in."),
        ("login-benefits-list", "Benefits Accordion Login", "Split with a panel", "A sign-in form on one side and, on the other, a panel of reasons to sign in that open one at a time."),
        ("login-mfa-backup", "Backup Code Login", "Codes and approvals", "The second step of signing in when the phone is not at hand: a backup code in two groups of four, with how many codes are left."),
        ("login-01", "Essential sign-in", "Password", "Use a password or preview a provider sign-in."),
        ("login-02", "Split-screen sign-in", "Cover image", "Put a workspace cover beside the login form."),
        ("login-03", "Muted sign-in card", "Muted background", "Center the form on a muted workspace background."),
        ("login-04", "Photo-card sign-in", "Photo card", "Place the form and photo in one card."),
        ("login-05", "Email-link sign-in", "Email only", "Request a sign-in link with an email address."),
    ],
    source: include_str!("login.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "login-card-centered" => login_card_centered().into_any(),
        "login-benefits-list" => login_benefits_list().into_any(),
        "login-mfa-backup" => login_mfa_backup().into_any(),
        "login-01" => login_01().into_any(),
        "login-02" => login_02().into_any(),
        "login-03" => login_03().into_any(),
        "login-04" => login_04().into_any(),
        "login-05" => login_05().into_any(),
        _ => ().into_any(),
    }
}

pub const SIGNUP_GALLERY: Gallery = Gallery {
    slug: "signup",
    title: "Signup",
    summary: "Account creation with email, third-party provider controls, and responsive workspace layouts.",
    examples: &[
        ("signup-01", "Essential signup", "Password", "Validate the name, email, and password fields."),
        ("signup-02", "Split-screen signup", "Cover image", "Pair the form with a full-height cover."),
        ("signup-03", "Muted signup card", "Muted background", "Display a signup card on a muted background."),
        ("signup-04", "Photo-card signup", "Photo card", "Show the signup form and cover in one bordered card."),
        ("signup-05", "Signup with providers", "Social providers", "Preview Apple or Google signup, or continue with email."),
    ],
    source: include_str!("login.rs"),
    render: render_signup,
};

fn render_signup(slug: &str) -> AnyView {
    match slug {
        "signup-01" => signup_01().into_any(),
        "signup-02" => signup_02().into_any(),
        "signup-03" => signup_03().into_any(),
        "signup-04" => signup_04().into_any(),
        "signup-05" => signup_05().into_any(),
        _ => ().into_any(),
    }
}

// <access-block-support>
#[derive(Clone, Copy, PartialEq, Eq)]
enum AccessMode {
    Login,
    Signup,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AccessLayout {
    Plain,
    Cover,
    Tinted,
    PhotoCard,
    EmailOnly,
    Providers,
}

fn access_block(mode: AccessMode, layout: AccessLayout, id: &'static str) -> impl IntoView {
    let signup = mode == AccessMode::Signup;
    let email_only = layout == AccessLayout::EmailOnly;
    let social_only = layout == AccessLayout::Providers;
    let has_name = signup && !social_only && layout != AccessLayout::PhotoCard;
    let confirm_password = signup && !social_only;
    let image = matches!(layout, AccessLayout::Cover | AccessLayout::PhotoCard);
    let card = matches!(layout, AccessLayout::Tinted | AccessLayout::PhotoCard);
    let name_id = format!("{id}-name");
    let email_id = format!("{id}-email");
    let password_id = format!("{id}-password");
    let password_hint = format!("{id}-hint");
    let confirmation_id = format!("{id}-confirmation");
    let confirmation_hint = format!("{id}-confirmation-hint");
    let mismatch = RwSignal::new(false);
    let status = RwSignal::new("");
    let apple = ("Apple", "Apple is selected in this demo.");
    let google = ("Google", "Google is selected in this demo.");
    let github = ("GitHub", "GitHub is selected in this demo.");
    let meta = ("Meta", "Meta is selected in this demo.");
    let providers = match (mode, layout) {
        (_, AccessLayout::PhotoCard) => vec![apple, google, meta],
        (_, AccessLayout::Cover) => vec![github],
        (AccessMode::Login, AccessLayout::Tinted | AccessLayout::EmailOnly) | (_, AccessLayout::Providers) => vec![apple, google],
        (AccessMode::Signup, AccessLayout::Tinted) => Vec::new(),
        _ => vec![google],
    };
    let title = if signup { "Create an account" } else if email_only { "Sign in with email" } else { "Sign in to Fieldwork" };
    let help = if signup { "Set up your workspace for collections and site visits." }
        else if email_only { "Use an email link to access your workspace." }
        else { "Open your collections and site notes." };
    let action = if email_only { "Preview sign-in link" } else if signup { "Create account" } else { "Sign in" };
    let submit = move |event: leptos::ev::SubmitEvent| {
        event.prevent_default();
        status.set("");
        if confirm_password {
            let form = event_target::<web_sys::HtmlFormElement>(&event);
            let Ok(data) = web_sys::FormData::new_with_form(&form) else { return };
            let different = data.get("password").as_string() != data.get("confirmation").as_string();
            mismatch.set(different);
            if different {
                if let Some(field) = form.query_selector("input[name=confirmation]").ok().flatten()
                    .and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = field.focus();
                }
                return;
            }
        }
        status.set(if email_only { "Sign-in link requested in this demo." }
            else if signup { "Your signup form is valid." }
            else { "Your sign-in form is valid." });
    };
    view! {
        <section data-block=id class="@container w-full bg-background text-foreground" class:bg-muted=card>
            <div class=match layout {
                AccessLayout::Cover => "mx-auto grid min-h-[35rem] max-w-7xl @3xl:grid-cols-[1fr_1.15fr]",
                AccessLayout::PhotoCard => "mx-auto max-w-5xl p-4 @2xl:p-8",
                _ => "mx-auto flex min-h-[30rem] max-w-6xl items-center justify-center p-5 @2xl:p-10",
            }>
                <div class=match layout {
                    AccessLayout::PhotoCard => "col-span-full grid overflow-hidden rounded-xl border bg-card @3xl:grid-cols-2",
                    AccessLayout::Cover => "contents",
                    AccessLayout::Tinted => "w-full max-w-md rounded-xl border bg-card",
                    _ => "w-full max-w-md",
                }>
                    <div class="grid min-w-0 place-items-center p-6 @md:p-9">
                        <div class="w-full max-w-sm">
                            <p class="mb-5 flex items-center gap-2 text-sm font-semibold">
                                <span aria-hidden="true" class="grid size-6 place-items-center rounded-md bg-primary text-primary-foreground">"F"</span>
                                "Fieldwork"
                            </p>
                            <h2 class="text-balance text-2xl font-semibold tracking-tight @lg:text-3xl">{title}</h2>
                            <p class="mt-2 text-sm text-muted-foreground">{help}</p>
                            <form class="mt-5 grid gap-4" aria-label=title on:submit=submit>
                                {has_name.then(|| view! {
                                    <div class="grid gap-1.5">
                                        <Label html_for=name_id.clone()>"Full name"</Label>
                                        <Input attr:id=name_id attr:name="name" attr:autocomplete="name" attr:required=true />
                                    </div>
                                })}
                                <div class="grid gap-1.5">
                                    <Label html_for=email_id.clone()>"Email"</Label>
                                    <Input attr:id=email_id attr:name="email" attr:r#type="email" attr:autocomplete="email"
                                        attr:placeholder="you@example.com" attr:required=true />
                                </div>
                                {(!email_only && !social_only).then(|| view! {
                                    <div class="grid gap-1.5">
                                        <div class="flex flex-wrap items-center justify-between gap-1.5">
                                            <Label html_for=password_id.clone()>"Password"</Label>
                                            {(!signup).then(|| view! {
                                                <button type="button" class="cursor-pointer text-xs underline underline-offset-4"
                                                    on:click=move |_| status.set("Password reset requested in this demo.")>"Forgot password?"</button>
                                            })}
                                        </div>
                                        <Input attr:id=password_id attr:name="password" attr:r#type="password" attr:required=true
                                            attr:autocomplete=if signup { "new-password" } else { "current-password" }
                                            attr:minlength=signup.then_some("8") attr:aria-describedby=signup.then(|| password_hint.clone())
                                            on:input=move |_| mismatch.set(false) />
                                        {signup.then(|| view! { <p id=password_hint class="text-xs text-muted-foreground">"Use at least eight characters."</p> })}
                                    </div>
                                })}
                                {confirm_password.then(|| view! {
                                    <div class="grid gap-1.5">
                                        <Label html_for=confirmation_id.clone()>"Confirm password"</Label>
                                        <Input attr:id=confirmation_id attr:name="confirmation" attr:r#type="password" attr:required=true
                                            attr:autocomplete="new-password" attr:aria-invalid=move || mismatch.get().to_string()
                                            attr:aria-describedby=confirmation_hint.clone() on:input=move |_| mismatch.set(false) />
                                        <p id=confirmation_hint aria-live="polite" class="text-xs"
                                            class:text-destructive=move || mismatch.get() class:text-muted-foreground=move || !mismatch.get()>
                                            {move || if mismatch.get() { "The passwords must match." } else { "Enter the same password again." }}
                                        </p>
                                    </div>
                                })}
                                <Button attr:r#type="submit" class="w-full">
                                    {if social_only { "Continue with email" } else { action }}
                                </Button>
                            </form>
                            {(!providers.is_empty()).then(|| view! {
                                <div class="mt-4 grid gap-2">
                                    <div class="flex items-center gap-3 text-xs text-muted-foreground">
                                        <Separator class="flex-1" />"or"<Separator class="flex-1" />
                                    </div>
                                    <div class="flex flex-wrap gap-2">
                                        {providers.into_iter().map(|(name,response)| view! {
                                            <Button variant=Variant::Outline class="flex-1" attr:aria-label=format!("Continue with {name}")
                                                on:click=move |_| status.set(response)>
                                                {name}
                                            </Button>
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}
                            <p role="status" class="mt-3 min-h-5 text-sm text-muted-foreground">{status}</p>
                            <p class="mt-3 text-sm text-muted-foreground">
                                {if signup { "Have an account? " } else { "New to Fieldwork? " }}
                                <a class="font-medium text-foreground underline underline-offset-4"
                                    href=if signup { "/blocks/login-01" } else { "/blocks/signup-01" }>
                                    {if signup { "Sign in" } else { "Create an account" }}
                                </a>
                            </p>
                        </div>
                    </div>
                    {image.then(|| view! {
                        <div class="relative hidden min-h-84 overflow-hidden bg-muted @3xl:block">
                            <img class="absolute size-full object-cover" loading="lazy" alt=""
                                src="https://images.unsplash.com/photo-1586871608630-9c995c2f68d3?auto=format&fit=crop&w=960&q=75" />
                        </div>
                    })}
                </div>
            </div>
        </section>
    }
}
// </access-block-support>

// <login-01>
fn login_01() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Login, AccessLayout::Plain, "login-01")
}
// </login-01>

// <login-02>
fn login_02() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Login, AccessLayout::Cover, "login-02")
}
// </login-02>

// <login-03>
fn login_03() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Login, AccessLayout::Tinted, "login-03")
}
// </login-03>

// <login-04>
fn login_04() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Login, AccessLayout::PhotoCard, "login-04")
}
// </login-04>

// <login-05>
fn login_05() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Login, AccessLayout::EmailOnly, "login-05")
}
// </login-05>

// <signup-01>
fn signup_01() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Signup, AccessLayout::Plain, "signup-01")
}
// </signup-01>

// <signup-02>
fn signup_02() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Signup, AccessLayout::Cover, "signup-02")
}
// </signup-02>

// <signup-03>
fn signup_03() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Signup, AccessLayout::Tinted, "signup-03")
}
// </signup-03>

// <signup-04>
fn signup_04() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Signup, AccessLayout::PhotoCard, "signup-04")
}
// </signup-04>

// <signup-05>
fn signup_05() -> impl IntoView {
    // Include demo: access-block-support
    access_block(AccessMode::Signup, AccessLayout::Providers, "signup-05")
}
// </signup-05>

// <login-card-centered>
fn login_card_centered() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-sm">
                <div class="rounded-xl border border-border bg-card p-8">
                    <div class="flex justify-center"><span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span></div>
                    <h1 class="mt-6 text-center text-xl font-semibold tracking-tight">"Welcome back"</h1>
                    <p class="mt-1 text-center text-sm text-muted-foreground">"Sign in to your workspace."</p>
                    <form class="mt-6 grid gap-4" on:submit=|ev| ev.prevent_default()>
                        <div class="grid gap-2 "><Label html_for="login-centered-email">"Email"</Label><Input attr:id="login-centered-email" attr:r#type="email" attr:placeholder="you@company.com" /></div>
                        <div class="grid gap-2">
                            <div class="flex items-center justify-between"><Label html_for="login-centered-password">"Password"</Label><button type="button" class="cursor-pointer text-sm text-muted-foreground underline underline-offset-4">"Forgot it?"</button></div>
                            <Input attr:id="login-centered-password" attr:r#type="password" />
                        </div>
                        <div class="flex items-center gap-2"><Checkbox id="login-centered-remember" /><Label html_for="login-centered-remember">"Keep me signed in"</Label></div>
                        <Button attr:r#type="submit">"Sign in"</Button>
                    </form>
                    <div class="my-5 flex items-center gap-3 text-xs text-muted-foreground"><Separator class="flex-1" />"or"<Separator class="flex-1" /></div>
                    <Button variant=Variant::Outline class="w-full"><Icon d=KEY />"Continue with a passkey"</Button>
                    <p class="mt-5 text-center text-sm text-muted-foreground">"New here? "<button type="button" class="cursor-pointer font-medium text-foreground underline underline-offset-4">"Create an account"</button></p>
                </div>
            </div>
        </section>
    }
}
// </login-card-centered>

// <login-benefits-list>
fn login_benefits_list() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto grid max-w-5xl overflow-hidden rounded-2xl border border-border @3xl:grid-cols-2">
                <div class="p-8">
                    <span class="flex items-center gap-2 font-semibold tracking-tight "><span class="flex size-6 items-center justify-center rounded-md bg-primary text-xs text-primary-foreground">"A"</span>"Acme"</span>
                    <h1 class="mt-8 text-2xl font-semibold tracking-tight">"Sign in"</h1>
                    <form class="mt-6 grid gap-4" on:submit=|ev| ev.prevent_default()>
                        <div class="grid gap-2 "><Label html_for="login-benefits-email">"Work email"</Label><Input attr:id="login-benefits-email" attr:r#type="email" attr:placeholder="you@company.com" /></div>
                        <div class="grid gap-2 "><Label html_for="login-benefits-password">"Password"</Label><Input attr:id="login-benefits-password" attr:r#type="password" /></div>
                        <Button attr:r#type="submit">"Sign in"</Button>
                    </form>
                    <p class="mt-5 text-sm text-muted-foreground">"No account yet? "<button type="button" class="cursor-pointer font-medium text-foreground underline underline-offset-4">"Start a trial"</button></p>
                </div>
                <div class="border-t border-border bg-muted/50 p-8 @3xl:border-l @3xl:border-t-0">
                    <h2 class="font-semibold">"What is waiting for you"</h2>
                    <Accordion class="mt-3" default_value=vec!["sync".to_string()]>
                        <AccordionItem value="sync">
                            <AccordionTrigger>"Your pipelines, as you left them"</AccordionTrigger>
                            <AccordionContent>
                                <p class="text-pretty text-sm text-muted-foreground">"Every draft and paused release is kept. Pick up on any device."</p>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="alerts">
                            <AccordionTrigger>"Alerts that reach the right person"</AccordionTrigger>
                            <AccordionContent>
                                <p class="text-pretty text-sm text-muted-foreground">"Signed-in teams route failures to whoever is on call, not to everyone."</p>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="history">
                            <AccordionTrigger>"A year of history"</AccordionTrigger>
                            <AccordionContent>
                                <p class="text-pretty text-sm text-muted-foreground">"See who released what, and roll any of it back."</p>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                </div>
            </div>
        </section>
    }
}
// </login-benefits-list>

// <login-mfa-backup>
fn login_mfa_backup() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-sm">
                <div class="rounded-xl border border-border bg-card p-8">
                    <span class="mx-auto flex size-12 items-center justify-center rounded-full bg-muted [&_svg]:size-5"><Icon d=KEY /></span>
                    <h1 class="mt-5 text-center text-xl font-semibold tracking-tight">"Enter a backup code"</h1>
                    <p class="mt-1 text-center text-sm text-muted-foreground">"One of the eight-digit codes you saved when you turned on two-step sign-in."</p>
                    <form class="mt-6 grid justify-items-center gap-4" on:submit=|ev| ev.prevent_default()>
                        <InputOtp label="Backup code" length=8 groups=&[4, 4] pattern=OtpPattern::Digits />
                        <Button class="w-full" attr:r#type="submit">"Verify"</Button>
                    </form>
                    <p class="mt-4 text-center text-xs text-muted-foreground">"Each code works once. You have 6 of 10 left."</p>
                    <div class="mt-5 border-t border-border pt-4 text-center text-sm"><button type="button" class="cursor-pointer text-muted-foreground underline underline-offset-4">"Use the authenticator app instead"</button></div>
                </div>
            </div>
        </section>
    }
}
// </login-mfa-backup>
