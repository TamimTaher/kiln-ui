//! CRUD blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BOOKMARK, KEY, PLUS, TRASH};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::textarea::Textarea;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "crud",
    title: "CRUD",
    summary: "Lists you can add to, change and take from: contacts, API keys and announcements.",
    examples: &[
        ("crud-address-book", "Address Book CRUD", "Tables and records", "Contacts in a table with a form above it. Adding a contact puts a row in the table, and each row can be removed."),
        ("crud-api-keys", "API Keys CRUD", "Keys and endpoints", "API keys you can make and revoke. A new key takes the name typed in the field, and a revoked one leaves the list."),
        ("crud-announcement-board", "Announcement Board CRUD", "Writing and publishing", "A board of announcements. Post a new one, pin one to the top, or delete it."),
    ],
    source: include_str!("crud.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "crud-address-book" => crud_address_book().into_any(),
        "crud-api-keys" => crud_api_keys().into_any(),
        "crud-announcement-board" => crud_announcement_board().into_any(),
        _ => ().into_any(),
    }
}

// <crud-address-book>
fn crud_address_book() -> impl IntoView {
    let contacts = RwSignal::new(vec![
        ("Amara Okafor".to_string(), "amara@northline.dev".to_string()),
        ("Jonas Keller".to_string(), "jonas@meridian.dev".to_string()),
        ("Rina Sato".to_string(), "rina@quanta.dev".to_string()),
    ]);
    let (name, email) = (RwSignal::new(String::new()), RwSignal::new(String::new()));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Address book"</h2>
                    <form class="mt-4 grid gap-3 @lg:grid-cols-[1fr_1fr_auto]" on:submit=move |ev| {
                        ev.prevent_default();
                        let (who, mail) = (name.get_untracked().trim().to_string(), email.get_untracked().trim().to_string());
                        if !who.is_empty() && !mail.is_empty() {
                            contacts.update(|all| all.push((who, mail)));
                            name.set(String::new());
                            email.set(String::new());
                        }
                    }>
                        <Input attr:aria-label="Name" attr:placeholder="Name" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                        <Input attr:r#type="email" attr:aria-label="Email" attr:placeholder="Email" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                        <Button attr:r#type="submit"><Icon d=PLUS />"Add contact"</Button>
                    </form>
                    <div class="mt-4 overflow-x-auto rounded-lg border border-border">
                        <table class="w-full text-sm">
                            <thead><tr class="border-b border-border text-left text-muted-foreground"><th class="px-3 py-2 font-medium">"Name"</th><th class="px-3 py-2 font-medium">"Email"</th><th class="w-10 px-3 py-2"><span class="sr-only">"Actions"</span></th></tr></thead>
                            <tbody class="divide-y divide-border">
                                {move || contacts.get()
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, (who, mail))| view! {
                                        <tr>
                                            <td class="px-3 py-2 font-medium">{who.clone()}</td>
                                            <td class="px-3 py-2 text-muted-foreground">{mail}</td>
                                            <td class="px-3 py-1"><Button variant=Variant::Ghost size=Size::IconSm attr:aria-label=format!("Remove {who}") on:click=move |_| contacts.update(|all| { all.remove(i); })><Icon d=TRASH /></Button></td>
                                        </tr>
                                    })
                                    .collect_view()}
                            </tbody>
                        </table>
                    </div>
                    <p class="mt-3 text-xs text-muted-foreground" role="status">{move || format!("{} contacts", contacts.with(Vec::len))}</p>
                </div>
            </div>
        </section>
    }
}
// </crud-address-book>

// <crud-api-keys>
fn crud_api_keys() -> impl IntoView {
    let keys = RwSignal::new(vec![("Production server".to_string(), "ak_live_9f3c".to_string()), ("CI pipeline".to_string(), "ak_live_71be".to_string())]);
    let name = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"API keys"</h2>
                    <form class="mt-4 flex gap-2" on:submit=move |ev| {
                        ev.prevent_default();
                        let label = name.get_untracked().trim().to_string();
                        if !label.is_empty() {
                            keys.update(|all| all.push((label, format!("ak_live_{:04x}", 0x71be + all.len() * 0x1f3))));
                            name.set(String::new());
                        }
                    }>
                        <Input attr:aria-label="Name for the new key" attr:placeholder="What is it for? e.g. CI pipeline" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                        <Button attr:r#type="submit">"Create key"</Button>
                    </form>
                    <ul class="mt-4 divide-y divide-border">
                        {move || {
                            let all = keys.get();
                            if all.is_empty() {
                                return view! { <li class="py-6 text-center text-sm text-muted-foreground">"No keys. Make one above."</li> }.into_any();
                            }
                            all.into_iter()
                                .enumerate()
                                .map(|(i, (label, prefix))| view! {
                                    <li class="flex items-center gap-3 py-3">
                                        <span class="flex shrink-0 text-muted-foreground [&_svg]:size-4"><Icon d=KEY /></span>
                                        <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">{label}</span><span class="block font-mono text-xs text-muted-foreground">{format!("{prefix}••••••••")}</span></span>
                                        <Button variant=Variant::Ghost size=Size::Sm class="text-destructive" on:click=move |_| keys.update(|all| { all.remove(i); })>"Revoke"</Button>
                                    </li>
                                })
                                .collect_view()
                                .into_any()
                        }}
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </crud-api-keys>

// <crud-announcement-board>
fn crud_announcement_board() -> impl IntoView {
    let posts = RwSignal::new(vec![
        ("Office closed on Friday for the summer party.".to_string(), true),
        ("v2.8 ships Thursday at 14:00. Freeze starts Wednesday.".to_string(), false),
        ("New starter on Monday: say hello to Priya.".to_string(), false),
    ]);
    let draft = RwSignal::new(String::new());
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <h2 class="font-semibold">"Announcements"</h2>
                    <form class="mt-4 grid gap-2" on:submit=move |ev| {
                        ev.prevent_default();
                        let text = draft.get_untracked().trim().to_string();
                        if !text.is_empty() {
                            posts.update(|all| all.insert(0, (text, false)));
                            draft.set(String::new());
                        }
                    }>
                        <Textarea attr:rows="2" attr:aria-label="New announcement" attr:placeholder="Tell the team something" prop:value=move || draft.get() on:input=move |ev| draft.set(event_target_value(&ev)) />
                        <Button size=Size::Sm class="justify-self-end" attr:r#type="submit">"Post"</Button>
                    </form>
                    <ul class="mt-4 grid gap-3">
                        {move || {
                            let mut all: Vec<_> = posts.get().into_iter().enumerate().collect();
                            // Pinned posts first, the rest as they are.
                            all.sort_by_key(|(_, post)| !post.1);
                            all.into_iter()
                                .map(|(i, (text, pinned))| view! {
                                    <li class="flex items-start gap-3 rounded-lg border border-border p-3" class:bg-muted=pinned>
                                        <p class="min-w-0 flex-1 text-pretty text-sm">{pinned.then(|| view! { <span class="mr-2 rounded bg-primary px-1.5 py-0.5 text-xs font-medium text-primary-foreground">"Pinned"</span> })}{text}</p>
                                        <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label={if pinned { "Unpin" } else { "Pin to the top" }} attr:aria-pressed=pinned.to_string() on:click=move |_| posts.update(|all| all[i].1 = !all[i].1)><Icon d=BOOKMARK /></Button>
                                        <Button variant=Variant::Ghost size=Size::IconSm attr:aria-label="Delete" on:click=move |_| posts.update(|all| { all.remove(i); })><Icon d=TRASH /></Button>
                                    </li>
                                })
                                .collect_view()
                        }}
                    </ul>
                </div>
            </div>
        </section>
    }
}
// </crud-announcement-board>
