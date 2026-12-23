//! Form blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::ui::accordion::{Accordion, AccordionContent, AccordionItem, AccordionTrigger};
use crate::ui::button::{Button, Variant};
use crate::ui::checkbox::Checkbox;
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "form",
    title: "Form",
    summary: "Forms laid out for the job: sections that fold, a grid of checkboxes, and a matrix of switches.",
    examples: &[
        ("form-accordion-sections", "Accordion Sections Form", "Layouts", "A long form cut into sections that open one at a time, so only a few fields show at once."),
        ("form-checkbox-grid", "Amenities Checkbox Grid Form", "Checkboxes and radios", "A grid of checkboxes for what a place offers, with a count of how many are ticked."),
        ("form-toggle-notification-prefs", "Channel Notification Preferences Toggle Form", "Switches and toggles", "A matrix of switches: a row for each kind of news, a column for each way of hearing about it."),
    ],
    source: include_str!("form.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "form-accordion-sections" => form_accordion_sections().into_any(),
        "form-checkbox-grid" => form_checkbox_grid().into_any(),
        "form-toggle-notification-prefs" => form_toggle_notification_prefs().into_any(),
        _ => ().into_any(),
    }
}

// <form-accordion-sections>
fn form_accordion_sections() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <form on:submit=|ev| ev.prevent_default()>
                    <h2 class="text-xl font-semibold tracking-tight">"New supplier"</h2>
                    <p class="text-sm text-muted-foreground">"Three short sections. You can come back to any of them."</p>
                    <Accordion class="mt-4" default_value=vec!["company".to_string()]>
                        <AccordionItem value="company">
                            <AccordionTrigger>"1. Company"</AccordionTrigger>
                            <AccordionContent>
                                <div class="grid gap-4 pb-2 @md:grid-cols-2"><div class="grid gap-2 "><Label html_for="form-acc-name">"Legal name"</Label><Input attr:id="form-acc-name" /></div><div class="grid gap-2 "><Label html_for="form-acc-tax">"Tax number"</Label><Input attr:id="form-acc-tax" /></div></div>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="contact">
                            <AccordionTrigger>"2. Contact"</AccordionTrigger>
                            <AccordionContent>
                                <div class="grid gap-4 pb-2 @md:grid-cols-2"><div class="grid gap-2 "><Label html_for="form-acc-person">"Contact person"</Label><Input attr:id="form-acc-person" /></div><div class="grid gap-2 "><Label html_for="form-acc-email">"Email"</Label><Input attr:id="form-acc-email" attr:r#type="email" /></div></div>
                            </AccordionContent>
                        </AccordionItem>
                        <AccordionItem value="bank">
                            <AccordionTrigger>"3. Payment"</AccordionTrigger>
                            <AccordionContent>
                                <div class="grid gap-4 pb-2 @md:grid-cols-2"><div class="grid gap-2 "><Label html_for="form-acc-bank">"Bank"</Label><Input attr:id="form-acc-bank" /></div><div class="grid gap-2 "><Label html_for="form-acc-terms">"Payment terms, in days"</Label><Input attr:id="form-acc-terms" attr:r#type="number" attr:placeholder="30" /></div></div>
                            </AccordionContent>
                        </AccordionItem>
                    </Accordion>
                    <div class="mt-5 flex justify-end gap-2"><Button variant=Variant::Outline>"Save draft"</Button><Button attr:r#type="submit">"Add supplier"</Button></div>
                </form>
            </div>
        </section>
    }
}
// </form-accordion-sections>

// <form-checkbox-grid>
fn form_checkbox_grid() -> impl IntoView {
    let chosen = RwSignal::new(vec![true, true, false, false, false, true, false, false, false]);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <form on:submit=|ev| ev.prevent_default()>
                        <div class="flex items-baseline justify-between gap-3">
                            <h2 class="font-semibold">"What does the place offer?"</h2>
                            <p class="text-sm text-muted-foreground" role="status">{move || format!("{} chosen", chosen.with(|all| all.iter().filter(|on| **on).count()))}</p>
                        </div>
                        <fieldset class="mt-4 grid grid-cols-2 gap-3 @2xl:grid-cols-3">
                            <legend class="sr-only">"Amenities"</legend>
                            {["Wi-Fi", "Kitchen", "Washing machine", "Parking", "Air conditioning", "Heating", "Desk", "Balcony", "Lift"]
                                .into_iter()
                                .enumerate()
                                .map(|(i, name)| {
                                    let id = format!("form-amenity-{i}");
                                    view! {
                                        <div class="flex items-center gap-2 rounded-lg border border-border p-3">
                                            <Checkbox id=id.clone() checked=Signal::derive(move || chosen.with(|all| all[i])) on_checked_change=Callback::new(move |on| chosen.update(|all| all[i] = on)) />
                                            <Label html_for=id>{name}</Label>
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </fieldset>
                        <Button class="mt-5" attr:r#type="submit">"Save amenities"</Button>
                    </form>
                </div>
            </div>
        </section>
    }
}
// </form-checkbox-grid>

// <form-toggle-notification-prefs>
fn form_toggle_notification_prefs() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Notifications"</h2>
                    <p class="text-sm text-muted-foreground">"Choose how you hear about each thing."</p>
                    <div class="mt-4 overflow-x-auto">
                        <table class="w-full text-sm">
                            <thead>
                                <tr class="text-left text-muted-foreground"><th class="py-2 font-medium">"Tell me about"</th><th class="w-20 py-2 text-center font-medium">"Email"</th><th class="w-20 py-2 text-center font-medium">"Push"</th><th class="w-20 py-2 text-center font-medium">"Chat"</th></tr>
                            </thead>
                            <tbody class="divide-y divide-border border-t border-border">
                                {[("Failed releases", "When a release stops or is rolled back.", [true, true, true]), ("Approvals", "When someone needs your sign-off.", [true, true, false]), ("Comments", "Replies and mentions.", [false, true, false]), ("Weekly digest", "A summary every Monday.", [true, false, false])]
                                    .into_iter()
                                    .map(|(name, about, on)| view! {
                                        <tr>
                                            <th scope="row" class="py-3 text-left font-normal"><span class="block font-medium">{name}</span><span class="block text-muted-foreground">{about}</span></th>
                                            {["email", "push", "chat"]
                                                .into_iter()
                                                .zip(on)
                                                .map(|(channel, checked)| view! { <td class="py-3 text-center"><Switch label=format!("{name} by {channel}") default_checked=checked /></td> })
                                                .collect_view()}
                                        </tr>
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </form-toggle-notification-prefs>
