//! Examples of Card: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::avatar::{Avatar, AvatarFallback, AvatarGroup, AvatarImage};
use crate::ui::badge::{Badge, BadgeVariant};
use crate::ui::button::{Button, Variant};
use crate::ui::card::{Card, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::ui::field::{Field, FieldLabel};
use crate::ui::input::Input;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "card",
    title: "Card",
    summary: "Cards put to work: the plain one, a login form, a property listing with a photo, and meeting notes with attendees.",
    examples: &[
        ("image-card", "Image Card", "Standard", "A property listing: a photo edge to edge, the title, three facts as badges, and the price."),
        ("login-card", "Login Card", "Standard", "A sign-in form in a card: email, password with a reset link, two ways to log in, and a link to sign up."),
        ("meeting-notes-card", "Meeting Notes Card", "Standard", "Notes from a meeting: a line of summary, the decisions as a numbered list, and who was there."),
        ("standard-card", "Standard Card", "Standard", "Every part of a card in its usual place: title, description, content, and two actions in the footer."),
    ],
    source: include_str!("card.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "image-card" => image_card().into_any(),
        "login-card" => login_card().into_any(),
        "meeting-notes-card" => meeting_notes_card().into_any(),
        "standard-card" => standard_card().into_any(),
        _ => ().into_any(),
    }
}

// <image-card>
fn image_card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm overflow-hidden pt-0">
            <img
                alt="A white house with a dark roof behind a green lawn"
                class="aspect-video w-full object-cover"
                height="360"
                width="640"
                src="https://images.unsplash.com/photo-1568605114967-8130f3a36994?w=640&q=80"
            />
            <CardHeader>
                <CardTitle>"3-Bedroom House"</CardTitle>
                <CardDescription>"A quiet street, ten minutes from the center."</CardDescription>
            </CardHeader>
            <CardContent class="flex flex-wrap gap-2">
                <Badge variant=BadgeVariant::Secondary>"3 bedrooms"</Badge>
                <Badge variant=BadgeVariant::Secondary>"2 bathrooms"</Badge>
                <Badge variant=BadgeVariant::Secondary>"240m²"</Badge>
            </CardContent>
            <CardFooter>
                <p class="text-2xl font-semibold tabular-nums">"$425,000"</p>
            </CardFooter>
        </Card>
    }
}
// </image-card>

// <login-card>
fn login_card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Login to your account"</CardTitle>
                <CardDescription>"Enter your email below to login to your account"</CardDescription>
            </CardHeader>
            <CardContent>
                <form class="flex flex-col gap-6">
                    <Field class="gap-2">
                        <FieldLabel html_for="login-card-email">"Email"</FieldLabel>
                        <Input attr:id="login-card-email" attr:placeholder="m@example.com" attr:required=true attr:r#type="email" />
                    </Field>
                    <Field class="gap-2">
                        <div class="flex items-center">
                            <FieldLabel html_for="login-card-password">"Password"</FieldLabel>
                            <a class="ms-auto inline-block text-sm underline-offset-4 hover:underline" href="#">"Forgot your password?"</a>
                        </div>
                        <Input attr:id="login-card-password" attr:required=true attr:r#type="password" />
                    </Field>
                </form>
            </CardContent>
            <CardFooter class="flex-col gap-2">
                <Button class="w-full">"Login"</Button>
                <Button class="w-full" variant=Variant::Outline>"Login with Google"</Button>
                <p class="mt-2 text-sm text-muted-foreground">
                    "Don't have an account? "
                    <a class="text-foreground underline underline-offset-4" href="#">"Sign up"</a>
                </p>
            </CardFooter>
        </Card>
    }
}
// </login-card>

// <meeting-notes-card>
fn meeting_notes_card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Meeting Notes"</CardTitle>
                <CardDescription>"Transcript from the meeting with the client."</CardDescription>
            </CardHeader>
            <CardContent class="text-sm">
                <p>"The client asked for a simpler dashboard. We agreed on the following:"</p>
                <ol class="mt-4 flex list-decimal flex-col gap-2 ps-5">
                    <li>"A new analytics widget for daily and weekly figures."</li>
                    <li>"A shorter navigation menu, with settings moved to the account page."</li>
                    <li>"A dark mode that follows the system setting."</li>
                    <li>"A timeline for the six-week rollout."</li>
                    <li>"A follow-up meeting on next Tuesday."</li>
                </ol>
            </CardContent>
            <CardFooter>
                <AvatarGroup>
                    <Avatar>
                        <AvatarImage alt="@shadcn" src="https://github.com/shadcn.png" />
                        <AvatarFallback>"CN"</AvatarFallback>
                    </Avatar>
                    <Avatar>
                        <AvatarImage alt="@maxleiter" src="https://github.com/maxleiter.png" />
                        <AvatarFallback>"LR"</AvatarFallback>
                    </Avatar>
                    <Avatar>
                        <AvatarImage alt="@evilrabbit" src="https://github.com/evilrabbit.png" />
                        <AvatarFallback>"ER"</AvatarFallback>
                    </Avatar>
                </AvatarGroup>
            </CardFooter>
        </Card>
    }
}
// </meeting-notes-card>

// <standard-card>
fn standard_card() -> impl IntoView {
    view! {
        <Card class="w-full max-w-sm">
            <CardHeader>
                <CardTitle>"Card Title"</CardTitle>
                <CardDescription>"Card description goes here."</CardDescription>
            </CardHeader>
            <CardContent>
                <p class="text-sm">"This is the card's content. Put text, a form or a chart here."</p>
            </CardContent>
            <CardFooter class="justify-end gap-2">
                <Button variant=Variant::Outline>"Cancel"</Button>
                <Button>"Submit"</Button>
            </CardFooter>
        </Card>
    }
}
// </standard-card>
