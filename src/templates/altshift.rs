//! Alt+Shift — Beta Launch & Coming Soon: a template, one long page. The page is `altshift()`, and each
//! of its sections is a function under it.

use crate::site::Gallery;
use crate::icons::{Icon, ARROW_LEFT, ARROW_RIGHT, BADGE_CHECK, CAMERA, CHECK, CIRCLE_CHECK, CODE, COMMAND, MENU, MESSAGE_CIRCLE, VIDEO, X};
use crate::ui::avatar::{Avatar, AvatarFallback};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::input::Input;
use crate::ui::label::Label;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "altshift",
    title: "Alt+Shift",
    summary: "A one-screen pre-launch page for a design feedback platform: a beta sign-up, a ticking countdown, and a stack of cards from the product: choosing experts, an invitation and an application.",
    examples: &[("altshift", "Alt+Shift — Beta Launch & Coming Soon", "Beta Launch & Coming Soon", "A coming-soon page on one screen: a headline with one underlined word, a beta sign-up that gives a place in line, a digit-by-digit countdown that ticks, and beside them three working cards: pick experts, accept an invitation, apply as an expert.")],
    source: include_str!("altshift.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "altshift" => altshift().into_any(),
        _ => ().into_any(),
    }
}

// <altshift>
/// Alt+Shift — Beta Launch & Coming Soon.
pub fn altshift() -> impl IntoView {
    view! {
        // The template's own accent: buttons, rings and highlights take it.
        <div class="@container w-full bg-background text-foreground" style="--primary:oklch(0.55 0.2 260);--primary-foreground:oklch(0.985 0 0);--ring:oklch(0.55 0.2 260)">
            {header()}
            {launch()}
            {footer()}
        </div>
    }
}

fn header() -> AnyView {
    let menu = RwSignal::new(false);
    view! {
        <header data-block="" class="border-b border-border bg-background px-6">
            <nav aria-label="Main" class="mx-auto flex h-16 max-w-6xl items-center gap-8">
                <span class="flex items-center gap-2 font-semibold tracking-tight"><span class="flex size-7 items-center justify-center rounded-lg bg-primary text-primary-foreground [&_svg]:size-4"><Icon d=COMMAND /></span>"Alt+Shift"</span>
                <div class="hidden flex-1 items-center gap-6 @3xl:flex"><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"About us"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Pricing"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Blog"</button><button type="button" class="cursor-pointer text-sm text-muted-foreground hover:text-foreground">"Resources"</button></div>
                <div class="ml-auto hidden items-center gap-2 @3xl:flex"><Button variant=Variant::Ghost size=Size::Sm>"Apply as an expert"<Icon d=ARROW_RIGHT /></Button><Button size=Size::Sm>"Contact sales"</Button></div>
                <Button variant=Variant::Ghost size=Size::IconSm class="ml-auto @3xl:hidden" attr:aria-label="Menu" attr:aria-expanded=move || menu.get().to_string() on:click=move |_| menu.update(|open| *open = !*open)>
                    {move || if menu.get() { view! { <Icon d=X /> }.into_any() } else { view! { <Icon d=MENU /> }.into_any() }}
                </Button>
            </nav>
            <div class="mx-auto grid max-w-6xl gap-1 pb-4 @3xl:hidden" class:hidden=move || !menu.get()>
                <button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"About us"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Pricing"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Blog"</button><button type="button" class="cursor-pointer rounded-md px-2 py-2 text-left text-sm hover:bg-muted">"Resources"</button>
                <div class="mt-2 flex gap-2"><Button variant=Variant::Ghost size=Size::Sm>"Apply as an expert"<Icon d=ARROW_RIGHT /></Button><Button size=Size::Sm>"Contact sales"</Button></div>
            </div>
        </header>
    }
    .into_any()
}

fn launch() -> AnyView {
    // Twelve days, four hours and thirty-one minutes to go, ticking down.
    let left = RwSignal::new(12 * 86_400 + 4 * 3_600 + 31 * 60u64);
    let handle = set_interval_with_handle(
        move || {
            // The signal may be gone by the time a late tick fires.
            let _ = left.try_update(|left| *left = left.saturating_sub(1));
        },
        std::time::Duration::from_secs(1),
    )
    .ok();
    on_cleanup(move || {
        if let Some(handle) = handle {
            handle.clear();
        }
    });
    let (email, place) = (RwSignal::new(String::new()), RwSignal::new(None::<u32>));
    let picked = RwSignal::new(vec![false, true, true]);
    let (joined, dismissed, applied) = (RwSignal::new(false), RwSignal::new(false), RwSignal::new(false));
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-6xl">
                <div class="grid items-start gap-12 @4xl:grid-cols-[1.15fr_1fr]">
                    <div>
                        <span class="inline-flex items-center gap-2 rounded-full border border-border bg-card px-3 py-1 text-xs [&_svg]:size-3.5"><Icon d=BADGE_CHECK />"Senior designer? Review for us"<Icon d=ARROW_RIGHT /></span>
                        <h1 class="mt-6 text-balance text-5xl font-semibold leading-[1.05] tracking-tight @3xl:text-6xl">"Your designs, "<span class="text-primary underline decoration-primary decoration-4 underline-offset-8">"reviewed"</span>" by people who have shipped them"</h1>
                        <p class="mt-5 max-w-lg text-pretty text-lg text-muted-foreground">"Join the beta and get your first flow reviewed by a senior designer who has built one like it."</p>
                        <div class="mt-8">
                            <div class="w-full max-w-md" role="status">
                                {move || match place.get() {
                                    Some(n) => view! {
                                        <p class="flex items-center justify-center gap-2 rounded-xl border border-border bg-card px-4 py-3 text-sm"><span class="flex shrink-0 text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span><span>"You are on the list. Your place: "<span class="font-semibold tabular-nums">{format!("#{n}")}</span></span></p>
                                    }.into_any(),
                                    None => view! {
                                        <form class="flex flex-col gap-2 @md:flex-row" on:submit=move |ev| {
                                            ev.prevent_default();
                                            if email.with_untracked(|email| email.contains('@')) {
                                                place.set(Some(1307));
                                            }
                                        }>

                                            <Input attr:id="altshift-email" attr:r#type="email" attr:required=true attr:aria-label="Email" attr:placeholder="you@email.com" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                                            <Button attr:r#type="submit">"Join the beta"</Button>
                                        </form>
                                        <p class="mt-2 text-xs text-muted-foreground">"We let people in by the week. You will hear from us once."</p>
                                    }.into_any(),
                                }}
                            </div>
                        </div>
                        <div class="mt-6 flex items-center gap-3"><div class="flex -space-x-2"><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"AK"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"LM"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"TR"</AvatarFallback></Avatar><Avatar class="size-8 ring-2 ring-background"><AvatarFallback>"SO"</AvatarFallback></Avatar></div><p class="text-sm"><span class="block font-semibold">"1,700+"</span><span class="block text-muted-foreground">"designers already waiting"</span></p></div>
                        <p class="mt-10 text-sm font-medium">"Opening in"</p>
                        <div class="mt-3 flex flex-wrap items-center gap-2" role="timer" aria-live="off" aria-label="Time until launch: days, hours, minutes and seconds">
                            {[(86_400u64, 100u64), (3_600, 24), (60, 60), (1, 60)]
                                .into_iter()
                                .enumerate()
                                .map(|(n, (size, wrap))| view! {
                                    {(n > 0).then(|| view! { <span class="text-xl font-semibold text-muted-foreground">":"</span> })}
                                    {move || format!("{:02}", left.get() / size % wrap).chars().map(|digit| view! {
                                        <span class="flex h-12 w-9 items-center justify-center rounded-lg border border-border bg-card font-mono text-2xl font-semibold">{digit.to_string()}</span>
                                    }).collect_view()}
                                })
                                .collect_view()}
                        </div>
                    </div>
                    <div class="grid gap-4">
                        <div class="rounded-2xl border border-border bg-card p-4 shadow-lg">
                            <p class="text-sm font-semibold">"Choose your experts"</p>
                            <div class="mt-3 grid gap-2">
                                <button type="button" class="flex w-full cursor-pointer items-center gap-3 rounded-xl border border-border px-3 py-2 text-left" class:border-primary={move || picked.with(|p| p[0])} aria-pressed={move || picked.with(|p| p[0]).to_string()} on:click=move |_| picked.update(|p| p[0] = !p[0])>
                                    <Avatar class="size-9"><AvatarFallback>"BO"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Bradley Okoye"</span><span class="block text-xs text-muted-foreground">"Certified expert · View profile"</span></span>
                                    <span class="flex size-5 items-center justify-center rounded-full border border-border [&_svg]:size-3" class:bg-primary={move || picked.with(|p| p[0])} class:text-primary-foreground={move || picked.with(|p| p[0])}>{move || picked.with(|p| p[0]).then(|| view! { <Icon d=CHECK /> })}</span>
                                </button>
                                <button type="button" class="flex w-full cursor-pointer items-center gap-3 rounded-xl border border-border px-3 py-2 text-left" class:border-primary={move || picked.with(|p| p[1])} aria-pressed={move || picked.with(|p| p[1]).to_string()} on:click=move |_| picked.update(|p| p[1] = !p[1])>
                                    <Avatar class="size-9"><AvatarFallback>"MS"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Mina Sato"</span><span class="block text-xs text-muted-foreground">"Certified expert · View profile"</span></span>
                                    <span class="flex size-5 items-center justify-center rounded-full border border-border [&_svg]:size-3" class:bg-primary={move || picked.with(|p| p[1])} class:text-primary-foreground={move || picked.with(|p| p[1])}>{move || picked.with(|p| p[1]).then(|| view! { <Icon d=CHECK /> })}</span>
                                </button>
                                <button type="button" class="flex w-full cursor-pointer items-center gap-3 rounded-xl border border-border px-3 py-2 text-left" class:border-primary={move || picked.with(|p| p[2])} aria-pressed={move || picked.with(|p| p[2]).to_string()} on:click=move |_| picked.update(|p| p[2] = !p[2])>
                                    <Avatar class="size-9"><AvatarFallback>"JW"</AvatarFallback></Avatar>
                                    <span class="min-w-0 flex-1 text-sm"><span class="block font-medium">"Jonas Weber"</span><span class="block text-xs text-muted-foreground">"Certified expert · View profile"</span></span>
                                    <span class="flex size-5 items-center justify-center rounded-full border border-border [&_svg]:size-3" class:bg-primary={move || picked.with(|p| p[2])} class:text-primary-foreground={move || picked.with(|p| p[2])}>{move || picked.with(|p| p[2]).then(|| view! { <Icon d=CHECK /> })}</span>
                                </button>
                            </div>
                            <div class="mt-3 flex items-center justify-between text-xs text-muted-foreground [&_svg]:size-4"><Icon d=ARROW_LEFT />"1 of 14"<Icon d=ARROW_RIGHT /></div>
                            <Button class="mt-3 w-full">{move || match picked.with(|p| p.iter().filter(|on| **on).count()) { 0 => "Choose an expert".to_string(), 1 => "Continue with 1 expert".to_string(), n => format!("Continue with {n} experts") }}</Button>
                        </div>
                        <div class="rounded-2xl border border-border bg-card p-4 shadow-lg" class:hidden=move || dismissed.get()>
                            {move || if joined.get() {
                                view! { <p class="flex items-center gap-2 text-sm font-medium" role="status"><span class="flex text-primary [&_svg]:size-4"><Icon d=CIRCLE_CHECK /></span>"Welcome to the expert network. Check your email."</p> }.into_any()
                            } else {
                                view! {
                                    <p class="font-semibold">"You are in the expert pool"</p>
                                    <p class="mt-1 text-sm text-muted-foreground">"Your portfolio passed review. Experts get paid reviews and an invite to our hiring board."</p>
                                    <div class="mt-4 grid grid-cols-2 gap-2">
                                        <Button variant=Variant::Outline on:click=move |_| dismissed.set(true)>"No thanks"</Button>
                                        <Button on:click=move |_| joined.set(true)>"Join now"</Button>
                                    </div>
                                }.into_any()
                            }}
                        </div>
                        <div class="rounded-2xl border border-border bg-card p-4 shadow-lg">
                            <p class="font-semibold">"Review designs, get paid"</p>
                            <p class="mt-1 text-sm text-muted-foreground">"Senior designers review flows in their speciality and earn $80 to $150 a review."</p>
                            {move || if applied.get() {
                                view! { <p class="mt-4 text-sm font-medium" role="status">"Thanks. We review applications within a week."</p> }.into_any()
                            } else {
                                view! {
                                    <form class="mt-4 grid gap-3" on:submit=move |ev| { ev.prevent_default(); applied.set(true); }>
                                        <div class="grid gap-2 "><Label html_for="altshift-portfolio">"Portfolio link"</Label><Input attr:id="altshift-portfolio" attr:r#type="url" attr:placeholder="https://" /></div>
                                        <div class="grid gap-2">
                                            <Label html_for="altshift-area">"Speciality"</Label>
                                            <Select id="altshift-area" label="Speciality" class="w-full">
                                                <option value="onboarding">"Onboarding and activation"</option>
                                                <option value="fintech">"Fintech and payments"</option>
                                                <option value="mobile">"Mobile apps"</option>
                                            </Select>
                                        </div>
                                        <Button class="justify-self-start" attr:r#type="submit">"Apply"</Button>
                                    </form>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
    .into_any()
}

fn footer() -> AnyView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground border-t border-border px-6 py-6">
            <div class="mx-auto w-full max-w-6xl">
                <div class="flex flex-wrap items-center justify-between gap-4 text-sm text-muted-foreground"><p>"© 2026 Alt+Shift. Made by designers, for designers."</p><div class="flex gap-4"><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Code"><Icon d=CODE /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Videos"><Icon d=VIDEO /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Photos"><Icon d=CAMERA /></button><button type="button" class="flex cursor-pointer hover:text-foreground [&_svg]:size-4" aria-label="Community"><Icon d=MESSAGE_CIRCLE /></button></div></div>
            </div>
        </section>
    }
    .into_any()
}
// </altshift>
