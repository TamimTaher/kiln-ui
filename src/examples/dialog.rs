//! Examples of Dialog: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, CHECK};
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::clipboard::CopyButton;
use crate::ui::dialog::{Dialog, DialogClose, DialogContent, DialogDescription, DialogFooter, DialogHeader, DialogTitle, DialogTrigger};
use crate::ui::field::{Field, FieldContent, FieldDescription, FieldGroup, FieldLabel, FieldLegend, FieldOrientation, FieldSet, FieldTitle, LegendVariant};
use crate::ui::input::Input;
use crate::ui::input_otp::{InputOtp, OtpPattern};
use crate::ui::radio_group::{RadioGroup, RadioGroupItem};
use crate::ui::rating::Rating;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "dialog",
    title: "Dialog",
    summary: "Dialogs for real tasks: sign in and sign up, payment and checkout, plans, invitations, feedback and ratings, a code to verify, onboarding, long text, and confirming a deletion.",
    examples: &[
        ("dialog-card-details", "Card Details", "Standard", "Add a payment card: the name on it, its number, expiry and security code, and a box to make it the default."),
        ("dialog-checkout", "Checkout", "Standard", "Choose monthly or yearly billing, enter a card, and pay. The button shows the price of the cycle you chose."),
        ("dialog-delete-confirmation", "Delete Confirmation", "Standard", "Deleting an account, guarded: the button stays off until you type the phrase exactly."),
        ("dialog-edit-profile", "Edit Profile", "Standard", "A profile editor: a cover and a photo, then name, a username marked as available, a website, and a bio with a count of what's left."),
        ("dialog-feedback", "Feedback", "Standard", "One box for what you think, and two buttons."),
        ("dialog-invite-team-members", "Invite Team Members", "Standard", "Three email fields and a button to send invitations, then a link anyone can join with and a button that copies it."),
        ("dialog-newsletter", "Newsletter", "Standard", "A newsletter sign-up that asks for nothing but an email."),
        ("dialog-onboarding", "Onboarding", "Standard", "Four steps of welcome in one dialog, with dots for where you are, Skip to leave, and Next that turns into Get Started."),
        ("dialog-otp-code", "OTP Code", "Standard", "Six boxes for the code we emailed. Verify stays off until all six are filled, and a link sends the code again."),
        ("dialog-plan-selection", "Plan Selection", "Standard", "Three plans to choose between. The button names the one you picked."),
        ("dialog-rating", "Rating", "Standard", "Five stars and an optional comment. Submit stays off until a star is chosen."),
        ("dialog-scrollable", "Scrollable", "Standard", "A long policy in a dialog. The text scrolls in the middle while the title and the button stay where they are."),
        ("dialog-scrollable-with-sticky-header", "Scrollable with Sticky Header", "Standard", "A changelog whose heading stays at the top while four releases scroll under it."),
        ("dialog-signin-form", "Signin Form", "Standard", "Sign in with email and password, with a box to stay signed in, a link for a forgotten password, and a way over to sign up."),
        ("dialog-signup-form", "Signup Form", "Standard", "Create an account with a name, an email and a password, or continue with Google."),
        ("dialog-standard", "Standard", "Standard", "A link to share, read-only, with a button that copies it, and Close."),
        ("dialog-terms-and-conditions", "Terms and Conditions", "Standard", "Terms you have to reach the end of: I Agree stays off until the text has been scrolled to its last section."),
    ],
    source: include_str!("dialog.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "dialog-card-details" => dialog_card_details().into_any(),
        "dialog-checkout" => dialog_checkout().into_any(),
        "dialog-delete-confirmation" => dialog_delete_confirmation().into_any(),
        "dialog-edit-profile" => dialog_edit_profile().into_any(),
        "dialog-feedback" => dialog_feedback().into_any(),
        "dialog-invite-team-members" => dialog_invite_team_members().into_any(),
        "dialog-newsletter" => dialog_newsletter().into_any(),
        "dialog-onboarding" => dialog_onboarding().into_any(),
        "dialog-otp-code" => dialog_otp_code().into_any(),
        "dialog-plan-selection" => dialog_plan_selection().into_any(),
        "dialog-rating" => dialog_rating().into_any(),
        "dialog-scrollable" => dialog_scrollable().into_any(),
        "dialog-scrollable-with-sticky-header" => dialog_scrollable_with_sticky_header().into_any(),
        "dialog-signin-form" => dialog_signin_form().into_any(),
        "dialog-signup-form" => dialog_signup_form().into_any(),
        "dialog-standard" => dialog_standard().into_any(),
        "dialog-terms-and-conditions" => dialog_terms_and_conditions().into_any(),
        _ => ().into_any(),
    }
}

// <dialog-card-details>
fn dialog_card_details() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Add Card"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Add Payment Method"</DialogTitle>
                    <DialogDescription>"Add a new card to your account."</DialogDescription>
                </DialogHeader>
                <FieldGroup>
                    <Field>
                        <FieldLabel html_for="card-name">"Name on card"</FieldLabel>
                        <Input attr:id="card-name" attr:autocomplete="cc-name" attr:placeholder="John Doe" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="card-number">"Card number"</FieldLabel>
                        <Input attr:id="card-number" attr:autocomplete="cc-number" attr:inputmode="numeric" attr:placeholder="1234 5678 9012 3456" />
                    </Field>
                    <div class="grid grid-cols-2 gap-4">
                        <Field>
                            <FieldLabel html_for="card-expiry">"Expiry"</FieldLabel>
                            <Input attr:id="card-expiry" attr:autocomplete="cc-exp" attr:placeholder="MM/YY" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="card-cvc">"CVC"</FieldLabel>
                            <Input attr:id="card-cvc" attr:autocomplete="cc-csc" attr:inputmode="numeric" attr:placeholder="123" />
                        </Field>
                    </div>
                    <Field orientation=FieldOrientation::Horizontal>
                        <Checkbox id="card-default" />
                        <FieldLabel html_for="card-default" class="font-normal">"Set as default payment method"</FieldLabel>
                    </Field>
                </FieldGroup>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <DialogClose variant=Variant::Default>"Add Card"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-card-details>

// <dialog-checkout>
fn dialog_checkout() -> impl IntoView {
    let cycle = RwSignal::new("monthly".to_string());
    view! {
        <Dialog>
            <DialogTrigger>"Checkout"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Checkout"</DialogTitle>
                    <DialogDescription>"Choose how you'd like to be billed."</DialogDescription>
                </DialogHeader>
                <RadioGroup class="grid grid-cols-2 gap-3" label="Billing cycle" default_value="monthly" on_value_change=Callback::new(move |value| cycle.set(value))>
                    <FieldLabel html_for="cycle-monthly">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Monthly"</FieldTitle>
                                <FieldDescription>"$29 a month"</FieldDescription>
                            </FieldContent>
                            <RadioGroupItem id="cycle-monthly" value="monthly" />
                        </Field>
                    </FieldLabel>
                    <FieldLabel html_for="cycle-yearly">
                        <Field orientation=FieldOrientation::Horizontal>
                            <FieldContent>
                                <FieldTitle>"Yearly"</FieldTitle>
                                <FieldDescription>"$290 a year"</FieldDescription>
                            </FieldContent>
                            <RadioGroupItem id="cycle-yearly" value="yearly" />
                        </Field>
                    </FieldLabel>
                </RadioGroup>
                <FieldGroup>
                    <Field>
                        <FieldLabel html_for="checkout-number">"Card number"</FieldLabel>
                        <Input attr:id="checkout-number" attr:autocomplete="cc-number" attr:inputmode="numeric" attr:placeholder="1234 5678 9012 3456" />
                    </Field>
                    <div class="grid grid-cols-2 gap-4">
                        <Field>
                            <FieldLabel html_for="checkout-expiry">"Expiry"</FieldLabel>
                            <Input attr:id="checkout-expiry" attr:autocomplete="cc-exp" attr:placeholder="MM/YY" />
                        </Field>
                        <Field>
                            <FieldLabel html_for="checkout-cvc">"CVC"</FieldLabel>
                            <Input attr:id="checkout-cvc" attr:autocomplete="cc-csc" attr:inputmode="numeric" attr:placeholder="123" />
                        </Field>
                    </div>
                </FieldGroup>
                <DialogFooter>
                    <DialogClose variant=Variant::Default class="w-full">
                        {move || if cycle.with(|cycle| cycle == "yearly") { "Pay $290" } else { "Pay $29" }}
                    </DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-checkout>

// <dialog-delete-confirmation>
fn dialog_delete_confirmation() -> impl IntoView {
    let typed = RwSignal::new(String::new());
    view! {
        <Dialog>
            <DialogTrigger variant=Variant::Destructive>"Delete Account"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Delete account"</DialogTitle>
                    <DialogDescription>"This removes your account and everything in it. It can't be undone."</DialogDescription>
                </DialogHeader>
                <Field>
                    <FieldLabel html_for="delete-phrase">
                        <span class="font-normal">"Type "<span class="font-medium">"delete my account"</span>" to confirm"</span>
                    </FieldLabel>
                    <Input attr:id="delete-phrase" attr:autocomplete="off" on:input=move |ev| typed.set(event_target_value(&ev)) />
                </Field>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <Button variant=Variant::Destructive disabled=Signal::derive(move || typed.with(|typed| typed != "delete my account"))>"Delete Account"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-delete-confirmation>

// <dialog-edit-profile>
fn dialog_edit_profile() -> impl IntoView {
    const START: &str = "Hey, I'm Margaret. I make things for the web.";
    let used = RwSignal::new(START.chars().count());
    view! {
        <Dialog>
            <DialogTrigger>"Edit Profile"</DialogTrigger>
            <DialogContent class="overflow-hidden">
                <DialogHeader>
                    <DialogTitle>"Edit Profile"</DialogTitle>
                    <DialogDescription>"Change how you appear to others."</DialogDescription>
                </DialogHeader>
                <div class="-mx-4 h-24 bg-linear-to-r from-indigo-500 via-purple-500 to-pink-500"></div>
                <Avatar class="-mt-12 size-16 ring-4 ring-card">
                    <AvatarImage alt="" src="https://avatar.vercel.sh/margaret" />
                    <AvatarFallback>"MV"</AvatarFallback>
                </Avatar>
                <FieldGroup>
                    <Field>
                        <FieldLabel html_for="profile-edit-name">"Name"</FieldLabel>
                        <Input attr:id="profile-edit-name" attr:value="Margaret Villard" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="profile-edit-username">"Username"</FieldLabel>
                        <div class="relative">
                            <Input attr:id="profile-edit-username" attr:value="margaret-villard" attr:aria-describedby="profile-edit-username-ok" class="pe-9" />
                            <span id="profile-edit-username-ok" class="absolute inset-y-0 end-3 flex items-center text-emerald-600 [&_svg]:size-4">
                                <Icon d=CHECK />
                                <span class="sr-only">"Available"</span>
                            </span>
                        </div>
                    </Field>
                    <Field>
                        <FieldLabel html_for="profile-edit-website">"Website"</FieldLabel>
                        <Input attr:id="profile-edit-website" attr:r#type="url" attr:value="https://margaret.example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="profile-edit-bio">"Bio"</FieldLabel>
                        <Textarea attr:id="profile-edit-bio" attr:maxlength="180" attr:aria-describedby="profile-edit-bio-count" prop:value=START on:input=move |ev| used.set(event_target_value(&ev).chars().count()) />
                        <FieldDescription id="profile-edit-bio-count" class="text-end tabular-nums">{move || format!("{} characters left", 180 - used.get().min(180))}</FieldDescription>
                    </Field>
                </FieldGroup>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <DialogClose variant=Variant::Default>"Save changes"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-edit-profile>

// <dialog-feedback>
fn dialog_feedback() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Send Feedback"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Send us feedback"</DialogTitle>
                    <DialogDescription>"What should we do better? We read every message."</DialogDescription>
                </DialogHeader>
                <Field>
                    <FieldLabel html_for="dialog-feedback-text">"Your feedback"</FieldLabel>
                    <Textarea attr:id="dialog-feedback-text" class="min-h-28" attr:placeholder="Tell us what you think" />
                </Field>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <DialogClose variant=Variant::Default>"Submit Feedback"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-feedback>

// <dialog-invite-team-members>
fn dialog_invite_team_members() -> impl IntoView {
    let link = "https://example.com/invite/8f3k2x";
    view! {
        <Dialog>
            <DialogTrigger>"Invite Members"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Invite team members"</DialogTitle>
                    <DialogDescription>"Send an invitation by email, or share the link."</DialogDescription>
                </DialogHeader>
                <FieldSet>
                    <FieldLegend variant=LegendVariant::Label>"Invite by email"</FieldLegend>
                    <div class="flex flex-col gap-2">
                        {(1..=3)
                            .map(|n| view! {
                                <Input attr:aria-label=format!("Email {n}") attr:r#type="email" attr:placeholder=format!("teammate{n}@example.com") />
                            })
                            .collect_view()}
                    </div>
                </FieldSet>
                <DialogClose variant=Variant::Default class="w-full">"Send Invitations"</DialogClose>
                <Field>
                    <FieldLabel html_for="invite-link">"Invite link"</FieldLabel>
                    <div class="flex gap-2">
                        <Input attr:id="invite-link" attr:readonly=true attr:value=link />
                        <CopyButton value=link variant=Variant::Outline />
                    </div>
                </Field>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-invite-team-members>

// <dialog-newsletter>
fn dialog_newsletter() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Subscribe"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Subscribe to our newsletter"</DialogTitle>
                    <DialogDescription>"One email a month with what's new. No spam."</DialogDescription>
                </DialogHeader>
                <Field>
                    <FieldLabel html_for="newsletter-email">"Email"</FieldLabel>
                    <Input attr:id="newsletter-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="you@example.com" />
                </Field>
                <DialogFooter>
                    <DialogClose>"Maybe Later"</DialogClose>
                    <DialogClose variant=Variant::Default>"Subscribe"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-newsletter>

// <dialog-onboarding>
fn dialog_onboarding() -> impl IntoView {
    let open = RwSignal::new(false);
    let step = RwSignal::new(0usize);
    let steps = [
        ("Welcome aboard", "A quick look at what you can do here. It takes a minute."),
        ("Create a project", "Projects hold your work. Start one from the dashboard."),
        ("Invite your team", "Add the people you work with and choose what each can do."),
        ("You're all set", "That's everything. You can come back to this from Help."),
    ];
    view! {
        <Dialog open=open>
            <DialogTrigger>"Start Onboarding"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>{move || steps[step.get()].0}</DialogTitle>
                    <DialogDescription>{move || steps[step.get()].1}</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center gap-1.5" role="img" aria-label=move || format!("Step {} of 4", step.get() + 1)>
                    {(0..4)
                        .map(|n| view! {
                            <span class="size-2 rounded-full bg-muted transition-colors" class:bg-primary=move || step.get() == n></span>
                        })
                        .collect_view()}
                </div>
                <DialogFooter>
                    <DialogClose variant=Variant::Ghost>"Skip"</DialogClose>
                    <Button on:click=move |_| if step.get() == 3 { open.set(false) } else { step.update(|n| *n += 1) }>
                        {move || if step.get() == 3 { "Get Started" } else { "Next" }}
                    </Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-onboarding>

// <dialog-otp-code>
fn dialog_otp_code() -> impl IntoView {
    let code = RwSignal::new(String::new());
    view! {
        <Dialog>
            <DialogTrigger>"Verify Email"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Verify your email"</DialogTitle>
                    <DialogDescription>"Enter the 6-digit code we sent to m@example.com."</DialogDescription>
                </DialogHeader>
                <div class="flex flex-col items-center gap-3">
                    <InputOtp label="Verification code" pattern=OtpPattern::Digits on_change=Callback::new(move |value| code.set(value)) />
                    <p class="text-sm text-muted-foreground">
                        "Didn't get it? "
                        <Button variant=Variant::Link class="h-auto p-0">"Resend"</Button>
                    </p>
                </div>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <Button disabled=Signal::derive(move || code.with(|code| code.chars().count() < 6))>"Verify"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-otp-code>

// <dialog-plan-selection>
fn dialog_plan_selection() -> impl IntoView {
    let plan = RwSignal::new("Pro".to_string());
    let plans = [
        ("Hobby", "$0", "For trying things out."),
        ("Pro", "$29", "For work you get paid for."),
        ("Enterprise", "$99", "For the whole company."),
    ];
    view! {
        <Dialog>
            <DialogTrigger>"Choose Plan"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Choose a plan"</DialogTitle>
                    <DialogDescription>"You can change it whenever you like."</DialogDescription>
                </DialogHeader>
                <RadioGroup label="Plan" default_value="Pro" on_value_change=Callback::new(move |value| plan.set(value))>
                    {plans
                        .map(|(name, price, line)| view! {
                            <FieldLabel html_for=format!("plan-choice-{name}")>
                                <Field orientation=FieldOrientation::Horizontal>
                                    <FieldContent>
                                        <FieldTitle>{name}<Badge variant=BadgeVariant::Secondary>{price}</Badge></FieldTitle>
                                        <FieldDescription>{line}</FieldDescription>
                                    </FieldContent>
                                    <RadioGroupItem id=format!("plan-choice-{name}") value=name />
                                </Field>
                            </FieldLabel>
                        })
                        .collect_view()}
                </RadioGroup>
                <DialogFooter>
                    <DialogClose variant=Variant::Default class="w-full">{move || format!("Continue with {}", plan.get())}</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-plan-selection>

// <dialog-rating>
fn dialog_rating() -> impl IntoView {
    let stars = RwSignal::new(0.0);
    view! {
        <Dialog>
            <DialogTrigger>"Rate Us"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Rate your experience"</DialogTitle>
                    <DialogDescription>"How did we do?"</DialogDescription>
                </DialogHeader>
                <div class="flex justify-center">
                    <Rating on_value_change=Callback::new(move |value| stars.set(value)) />
                </div>
                <Field>
                    <FieldLabel html_for="rating-comment">"Comment "<span class="font-normal text-muted-foreground">"(optional)"</span></FieldLabel>
                    <Textarea attr:id="rating-comment" attr:placeholder="Anything you'd like to add" />
                </Field>
                <DialogFooter>
                    <DialogClose>"Cancel"</DialogClose>
                    <Button disabled=Signal::derive(move || stars.get() == 0.0)>"Submit Rating"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-rating>

// <dialog-scrollable>
fn dialog_scrollable() -> impl IntoView {
    let sections = [
        ("What we collect.", "Your name and email when you sign up, and what you do in the app so we can keep it working."),
        ("How we use it.", "To run the service, to tell you about changes to it, and to find and fix problems."),
        ("Who sees it.", "The companies that host and deliver the service for us, under contract, and nobody else."),
        ("How long we keep it.", "For as long as you have an account. When you close it, we delete your data within thirty days."),
        ("Your choices.", "You can see, correct, export or delete your data from your account settings at any time."),
        ("Changes.", "When this policy changes in a way that matters, we tell you by email before the change takes effect."),
    ];
    view! {
        <Dialog>
            <DialogTrigger>"Privacy Policy"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Privacy Policy"</DialogTitle>
                    <DialogDescription>"How we handle your data."</DialogDescription>
                </DialogHeader>
                <div class="-mx-4 flex max-h-64 flex-col gap-3 overflow-y-auto px-4 text-muted-foreground" tabindex="0" role="region" aria-label="Privacy policy text">
                    {sections.map(|(title, text)| view! { <p><span class="font-medium text-foreground">{title}</span>" "{text}</p> }).collect_view()}
                </div>
                <DialogFooter>
                    <DialogClose variant=Variant::Default>"I Understand"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-scrollable>

// <dialog-scrollable-with-sticky-header>
fn dialog_scrollable_with_sticky_header() -> impl IntoView {
    let releases = [
        ("Version 2.1.0", "March 2026", ["Dark mode follows the system setting", "Faster search across projects", "Export to CSV"]),
        ("Version 2.0.0", "January 2026", ["A new dashboard", "Teams and roles", "Keyboard shortcuts for every menu"]),
        ("Version 1.9.0", "November 2025", ["Two-factor sign in", "Comments on tasks", "Fixed a crash on slow networks"]),
        ("Version 1.8.0", "September 2025", ["Recurring tasks", "A lighter mobile layout", "Smaller downloads"]),
    ];
    view! {
        <Dialog>
            <DialogTrigger>"View Changelog"</DialogTrigger>
            <DialogContent class="gap-0 p-0">
                <div class="max-h-96 overflow-y-auto rounded-[14px]" tabindex="0" role="region" aria-label="Changelog">
                    <DialogHeader class="sticky top-0 border-b border-border bg-card p-4">
                        <DialogTitle>"Changelog"</DialogTitle>
                        <DialogDescription>"What's new, newest first."</DialogDescription>
                    </DialogHeader>
                    <div class="flex flex-col gap-5 p-4">
                        {releases
                            .map(|(version, date, changes)| view! {
                                <section>
                                    <h3 class="font-medium">{version}<span class="ms-2 font-normal text-muted-foreground">{date}</span></h3>
                                    <ul class="mt-2 flex list-disc flex-col gap-1 ps-5 text-muted-foreground">
                                        {changes.map(|change| view! { <li>{change}</li> }).collect_view()}
                                    </ul>
                                </section>
                            })
                            .collect_view()}
                    </div>
                </div>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-scrollable-with-sticky-header>

// <dialog-signin-form>
fn dialog_signin_form() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Sign In"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Sign in"</DialogTitle>
                    <DialogDescription>"Welcome back. Enter your details to continue."</DialogDescription>
                </DialogHeader>
                <form class="flex flex-col gap-4" on:submit=|ev| ev.prevent_default()>
                    <Field>
                        <FieldLabel html_for="signin-email">"Email"</FieldLabel>
                        <Input attr:id="signin-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="m@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="signin-password">"Password"</FieldLabel>
                        <Input attr:id="signin-password" attr:r#type="password" attr:autocomplete="current-password" />
                    </Field>
                    <div class="flex items-center justify-between">
                        <Field orientation=FieldOrientation::Horizontal class="w-fit">
                            <Checkbox id="signin-remember" />
                            <FieldLabel html_for="signin-remember" class="font-normal">"Remember me"</FieldLabel>
                        </Field>
                        <a class="text-sm underline-offset-4 hover:underline" href="#">"Forgot password?"</a>
                    </div>
                    <Button attr:r#type="submit" class="w-full">"Sign In"</Button>
                </form>
                <p class="text-center text-sm text-muted-foreground">
                    "Don't have an account? "
                    <a class="text-foreground underline underline-offset-4" href="#">"Sign up"</a>
                </p>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-signin-form>

// <dialog-signup-form>
fn dialog_signup_form() -> impl IntoView {
    view! {
        <Dialog>
            <DialogTrigger>"Sign Up"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Create an account"</DialogTitle>
                    <DialogDescription>"It takes less than a minute."</DialogDescription>
                </DialogHeader>
                <form class="flex flex-col gap-4" on:submit=|ev| ev.prevent_default()>
                    <Field>
                        <FieldLabel html_for="signup-name">"Name"</FieldLabel>
                        <Input attr:id="signup-name" attr:autocomplete="name" attr:placeholder="John Doe" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="signup-email">"Email"</FieldLabel>
                        <Input attr:id="signup-email" attr:r#type="email" attr:autocomplete="email" attr:placeholder="m@example.com" />
                    </Field>
                    <Field>
                        <FieldLabel html_for="signup-password">"Password"</FieldLabel>
                        <Input attr:id="signup-password" attr:r#type="password" attr:autocomplete="new-password" />
                    </Field>
                    <Button attr:r#type="submit" class="w-full">"Create Account"</Button>
                    <Button variant=Variant::Outline class="w-full">"Continue with Google"</Button>
                </form>
                <p class="text-center text-sm text-muted-foreground">
                    "Already have an account? "
                    <a class="text-foreground underline underline-offset-4" href="#">"Sign in"</a>
                </p>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-signup-form>

// <dialog-standard>
fn dialog_standard() -> impl IntoView {
    let link = "https://example.com/share/abc123";
    view! {
        <Dialog>
            <DialogTrigger>"Share"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Share link"</DialogTitle>
                    <DialogDescription>"Anyone with this link can view the page."</DialogDescription>
                </DialogHeader>
                <div class="flex gap-2">
                    <Input attr:aria-label="Link" attr:readonly=true attr:value=link />
                    <CopyButton value=link variant=Variant::Outline />
                </div>
                <DialogFooter>
                    <DialogClose>"Close"</DialogClose>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-standard>

// <dialog-terms-and-conditions>
fn dialog_terms_and_conditions() -> impl IntoView {
    let read = RwSignal::new(false);
    view! {
        <Dialog>
            <DialogTrigger>"View Terms"</DialogTrigger>
            <DialogContent>
                <DialogHeader>
                    <DialogTitle>"Terms and Conditions"</DialogTitle>
                    <DialogDescription>"Scroll to the end to agree."</DialogDescription>
                </DialogHeader>
                <div
                    class="-mx-4 flex max-h-56 flex-col gap-3 overflow-y-auto px-4 text-muted-foreground"
                    tabindex="0"
                    role="region"
                    aria-label="Terms and conditions text"
                    on:scroll=move |ev| {
                        let text = event_target::<web_sys::HtmlElement>(&ev);
                        if text.scroll_top() + text.client_height() >= text.scroll_height() - 4 {
                            read.set(true);
                        }
                    }
                >
                    {(1..=6)
                        .map(|n| view! {
                            <p>
                                <span class="font-medium text-foreground">{format!("Section {n}.")}</span>
                                " You agree to use the service lawfully, to keep your account secure, and to accept changes to these terms after notice. The service is provided as it is, without warranty."
                            </p>
                        })
                        .collect_view()}
                </div>
                <DialogFooter>
                    <DialogClose>"Decline"</DialogClose>
                    <Button disabled=Signal::derive(move || !read.get())>"I Agree"</Button>
                </DialogFooter>
            </DialogContent>
        </Dialog>
    }
}
// </dialog-terms-and-conditions>
