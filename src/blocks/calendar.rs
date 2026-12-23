//! Calendar blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, PARTY_POPPER, PLUS};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "calendar",
    title: "Calendar",
    summary: "Time laid out to be used: an agenda by day, slots to book, and birthdays coming up.",
    examples: &[
        ("calendar-agenda-list", "Agenda List Calendar", "Agendas and timelines", "The next days as a list: each day with its events, their times and where they are."),
        ("calendar-booking-slots", "Booking Slots Calendar", "Book a person", "Booking a call: a strip of days, the free times on the chosen day, and a button that says what will be booked."),
        ("calendar-birthday-tracker", "Birthday Tracker Calendar", "Events and occasions", "Birthdays coming up, nearest first, with how many days are left. Today's is marked."),
    ],
    source: include_str!("calendar.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "calendar-agenda-list" => calendar_agenda_list().into_any(),
        "calendar-booking-slots" => calendar_booking_slots().into_any(),
        "calendar-birthday-tracker" => calendar_birthday_tracker().into_any(),
        _ => ().into_any(),
    }
}

// <calendar-agenda-list>
fn calendar_agenda_list() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-2xl">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"This week"</h2>
                            <p class="text-sm text-muted-foreground">"June 15 to 19"</p>
                        </div>
                        <Button size=Size::Sm><Icon d=PLUS />"New event"</Button>
                    </div>
                    <div class="mt-5 grid gap-5">
                        <section class="grid gap-2 @md:grid-cols-[5rem_1fr]">
                            <h3 class="text-sm"><span class="block font-semibold">"Mon"</span><span class="block text-muted-foreground">"Jun 15"</span></h3>
                            <ul class="grid gap-2">
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3"><span class="h-8 w-1 shrink-0 rounded-full" style="background:var(--chart-1)"></span><span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Release review"</span><span class="block text-muted-foreground">"Room 2"</span></span><time class="text-sm tabular-nums text-muted-foreground">"09:30"</time></li>
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3"><span class="h-8 w-1 shrink-0 rounded-full" style="background:var(--chart-3)"></span><span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Lunch with Meridian"</span><span class="block text-muted-foreground">"Cafe Sul"</span></span><time class="text-sm tabular-nums text-muted-foreground">"12:30"</time></li>
                            </ul>
                        </section>
                        <section class="grid gap-2 @md:grid-cols-[5rem_1fr]">
                            <h3 class="text-sm"><span class="block font-semibold">"Tue"</span><span class="block text-muted-foreground">"Jun 16"</span></h3>
                            <ul class="grid gap-2">
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3"><span class="h-8 w-1 shrink-0 rounded-full" style="background:var(--chart-4)"></span><span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"On-call handover"</span><span class="block text-muted-foreground">"Video call"</span></span><time class="text-sm tabular-nums text-muted-foreground">"10:00"</time></li>
                            </ul>
                        </section>
                        <section class="grid gap-2 @md:grid-cols-[5rem_1fr]">
                            <h3 class="text-sm"><span class="block font-semibold">"Wed"</span><span class="block text-muted-foreground">"Jun 17"</span></h3>
                            <ul class="grid gap-2">
                                <li class="rounded-lg border border-dashed border-border p-3 text-sm text-muted-foreground">"Nothing planned"</li>
                            </ul>
                        </section>
                        <section class="grid gap-2 @md:grid-cols-[5rem_1fr]">
                            <h3 class="text-sm"><span class="block font-semibold">"Thu"</span><span class="block text-muted-foreground">"Jun 18"</span></h3>
                            <ul class="grid gap-2">
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3"><span class="h-8 w-1 shrink-0 rounded-full" style="background:var(--chart-1)"></span><span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Ship v2.8"</span><span class="block text-muted-foreground">"Everyone"</span></span><time class="text-sm tabular-nums text-muted-foreground">"14:00"</time></li>
                                <li class="flex items-center gap-3 rounded-lg border border-border p-3"><span class="h-8 w-1 shrink-0 rounded-full" style="background:var(--chart-2)"></span><span class="min-w-0 flex-1 text-sm"><span class="block truncate font-medium">"Retro"</span><span class="block text-muted-foreground">"Room 1"</span></span><time class="text-sm tabular-nums text-muted-foreground">"16:30"</time></li>
                            </ul>
                        </section>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </calendar-agenda-list>

// <calendar-booking-slots>
fn calendar_booking_slots() -> impl IntoView {
    // The next five working days, and the free times on each.
    let days: [(&str, &str, &[&str]); 5] = [
        ("Mon", "15", &["09:00", "09:30", "11:00", "14:30"]),
        ("Tue", "16", &["10:00", "10:30", "15:00"]),
        ("Wed", "17", &["09:00", "13:00", "13:30", "16:00", "16:30"]),
        ("Thu", "18", &["11:30"]),
        ("Fri", "19", &["09:30", "10:00", "12:00", "14:00"]),
    ];
    let (day, time) = (RwSignal::new(0usize), RwSignal::new(None::<&str>));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Book a 30-minute call"</h2>
                            <p class="text-sm text-muted-foreground">"With Leo, Customer Success. Times are in Lisbon time."</p>
                        </div>

                    </div>
                    <div class="mt-5 grid grid-cols-5 gap-2" role="radiogroup" aria-label="Day">
                        {days
                            .into_iter()
                            .enumerate()
                            .map(|(i, (name, date, _))| view! {
                                <button type="button" role="radio" aria-checked=move || (day.get() == i).to_string() on:click=move |_| { day.set(i); time.set(None); } class="cursor-pointer rounded-lg border border-border py-2 text-center hover:bg-muted aria-checked:border-primary aria-checked:bg-primary aria-checked:text-primary-foreground">
                                    <span class="block text-xs opacity-70">{name}</span>
                                    <span class="block font-semibold tabular-nums">{date}</span>
                                </button>
                            })
                            .collect_view()}
                    </div>
                    <div class="mt-4 grid grid-cols-3 gap-2 @md:grid-cols-4" role="radiogroup" aria-label="Time">
                        {move || days[day.get()].2
                            .iter()
                            .map(|slot| {
                                let slot = *slot;
                                view! {
                                    <button type="button" role="radio" aria-checked=move || (time.get() == Some(slot)).to_string() on:click=move |_| time.set(Some(slot)) class="cursor-pointer rounded-lg border border-border py-2 text-center text-sm tabular-nums hover:bg-muted aria-checked:border-primary aria-checked:ring-1 aria-checked:ring-primary">{slot}</button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <Button class="mt-5 w-full" disabled=Signal::derive(move || time.get().is_none())>
                        {move || match time.get() {
                            Some(slot) => format!("Book {} June at {slot}", days[day.get()].1),
                            None => "Pick a time".to_string(),
                        }}
                    </Button>
                </div>
            </div>
        </section>
    }
}
// </calendar-booking-slots>

// <calendar-birthday-tracker>
fn calendar_birthday_tracker() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex flex-wrap items-center justify-between gap-3">
                        <div>
                            <h2 class="font-semibold">"Birthdays"</h2>
                            <p class="text-sm text-muted-foreground">"Four in the next month."</p>
                        </div>

                    </div>
                    <ul class="mt-5 grid gap-2">
                        <li class="flex items-center gap-3 rounded-lg p-3 bg-primary/10 ring-1 ring-primary/30">
                            <Avatar class="size-10"><AvatarFallback>"RS"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Rina Sato"</span><span class="block text-muted-foreground">"June 15 · turns 34"</span></span>
                            <span class="flex items-center gap-1.5 text-sm font-medium"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=PARTY_POPPER /></span>"Today"</span>
                        </li>
                        <li class="flex items-center gap-3 rounded-lg p-3 border border-border">
                            <Avatar class="size-10"><AvatarFallback>"JK"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Jonas Keller"</span><span class="block text-muted-foreground">"June 16 · turns 41"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"in 1 day"</span>
                        </li>
                        <li class="flex items-center gap-3 rounded-lg p-3 border border-border">
                            <Avatar class="size-10"><AvatarFallback>"DN"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Dana Novak"</span><span class="block text-muted-foreground">"June 27 · turns 29"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"in 12 days"</span>
                        </li>
                        <li class="flex items-center gap-3 rounded-lg p-3 border border-border">
                            <Avatar class="size-10"><AvatarFallback>"PS"</AvatarFallback></Avatar>
                            <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Priya Shah"</span><span class="block text-muted-foreground">"July 9 · turns 38"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"in 24 days"</span>
                        </li>
                    </ul>
                    <div class="mt-4"><Button variant=Variant::Outline size=Size::Sm><Icon d=PLUS />"Add a birthday"</Button></div>
                </div>
            </div>
        </section>
    }
}
// </calendar-birthday-tracker>
