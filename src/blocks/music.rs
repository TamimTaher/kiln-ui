//! Music blocks: one function each, between its markers.

use crate::site::Gallery;
use crate::icons::{Icon, BADGE_CHECK, PLAY};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "music",
    title: "Music",
    summary: "Screens from a music app: a shelf of albums, an artist's page, and the knobs that change the sound.",
    examples: &[
        ("music-album-grid", "Album Grid Music", "Albums and playlist readouts", "Albums in a grid: a cover, a title, the artist and the year, with a play button on each cover."),
        ("music-artist-profile", "Artist Profile Music", "Artists, credits and genres", "An artist's page: a banner with the name and listeners, a follow button, and the five most played tracks."),
        ("music-audio-effects", "Audio Effects Music", "Sound and settings", "A panel of sound effects: presets, four sliders with their values read back, and two switches."),
    ],
    source: include_str!("music.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "music-album-grid" => music_album_grid().into_any(),
        "music-artist-profile" => music_artist_profile().into_any(),
        "music-audio-effects" => music_audio_effects().into_any(),
        _ => ().into_any(),
    }
}

// <music-album-grid>
fn music_album_grid() -> impl IntoView {
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-5xl">
                <div class=" max-w-2xl">
                    <p class="font-mono text-xs uppercase tracking-widest text-muted-foreground">"Albums"</p>
                    <h2 class="mt-3 text-balance text-3xl @2xl:text-4xl font-semibold tracking-tight">"New this week"</h2>
                </div>
                <ul class="mt-8 grid grid-cols-2 gap-5 @2xl:grid-cols-3 @4xl:grid-cols-4">
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-3) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Low Tide"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Low Tide"</p>
                        <p class="truncate text-sm text-muted-foreground">"Marlowe & the Quay · 2026"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Paper Lanterns"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Paper Lanterns"</p>
                        <p class="truncate text-sm text-muted-foreground">"Aiko Mori · 2026"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Night Ferry"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Night Ferry"</p>
                        <p class="truncate text-sm text-muted-foreground">"The Corvids · 2025"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Salt Road"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Salt Road"</p>
                        <p class="truncate text-sm text-muted-foreground">"Ines Marlowe · 2026"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-5) 60%, transparent), color-mix(in oklab, var(--chart-2) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Small Engines"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Small Engines"</p>
                        <p class="truncate text-sm text-muted-foreground">"Tomas Reyes · 2025"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 60%, transparent), color-mix(in oklab, var(--chart-4) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Field Notes"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Field Notes"</p>
                        <p class="truncate text-sm text-muted-foreground">"Halcyon Days · 2026"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Open Windows"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Open Windows"</p>
                        <p class="truncate text-sm text-muted-foreground">"Fathom · 2024"</p>
                    </li>
                    <li>
                        <div class="group relative aspect-square overflow-hidden rounded-xl border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 60%, transparent), color-mix(in oklab, var(--chart-5) 50%, transparent))">
                            <Button size=Size::Icon class="absolute bottom-3 right-3 rounded-full shadow-lg" attr:aria-label="Play Second Summer"><Icon d=PLAY /></Button>
                        </div>
                        <p class="mt-3 truncate font-medium">"Second Summer"</p>
                        <p class="truncate text-sm text-muted-foreground">"Solstice · 2026"</p>
                    </li>
                </ul>
            </div>
        </section>
    }
}
// </music-album-grid>

// <music-artist-profile>
fn music_artist_profile() -> impl IntoView {
    let following = RwSignal::new(false);
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-16">
            <div class="mx-auto w-full max-w-2xl">
                <div class="overflow-hidden rounded-2xl border border-border bg-card">
                    <div class="flex h-44 items-end p-6" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 60%, transparent), color-mix(in oklab, var(--chart-1) 50%, transparent))">
                        <div>
                            <p class="flex items-center gap-1.5 text-sm"><span class="flex shrink-0  [&_svg]:size-4"><Icon d=BADGE_CHECK /></span>"Verified artist"</p>
                            <h1 class="mt-1 text-4xl font-semibold tracking-tight">"Aiko Mori"</h1>
                            <p class="mt-1 text-sm">"1,284,300 monthly listeners"</p>
                        </div>
                    </div>
                    <div class="flex items-center gap-3 px-6 py-4">
                        <Button size=Size::Icon class="rounded-full" attr:aria-label="Play"><Icon d=PLAY /></Button>
                        <Button variant=Variant::Outline attr:aria-pressed=move || following.get().to_string() on:click=move |_| following.update(|on| *on = !*on)>{move || if following.get() { "Following" } else { "Follow" }}</Button>
                    </div>
                    <ol class="px-3 pb-3">
                        <li class="flex items-center gap-4 rounded-lg px-3 py-2 hover:bg-muted">
                            <span class="w-4 text-center text-sm tabular-nums text-muted-foreground">"1"</span>
                            <span class="size-10 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-4) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Paper Lanterns"</span><span class="block text-xs text-muted-foreground">"48.2M plays"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"3:41"</span>
                        </li>
                        <li class="flex items-center gap-4 rounded-lg px-3 py-2 hover:bg-muted">
                            <span class="w-4 text-center text-sm tabular-nums text-muted-foreground">"2"</span>
                            <span class="size-10 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-1) 45%, transparent), color-mix(in oklab, var(--chart-3) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Harbor Lights"</span><span class="block text-xs text-muted-foreground">"31.7M plays"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"4:02"</span>
                        </li>
                        <li class="flex items-center gap-4 rounded-lg px-3 py-2 hover:bg-muted">
                            <span class="w-4 text-center text-sm tabular-nums text-muted-foreground">"3"</span>
                            <span class="size-10 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-3) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Second Summer"</span><span class="block text-xs text-muted-foreground">"22.9M plays"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"3:18"</span>
                        </li>
                        <li class="flex items-center gap-4 rounded-lg px-3 py-2 hover:bg-muted">
                            <span class="w-4 text-center text-sm tabular-nums text-muted-foreground">"4"</span>
                            <span class="size-10 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-2) 45%, transparent), color-mix(in oklab, var(--chart-5) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Open Windows"</span><span class="block text-xs text-muted-foreground">"17.4M plays"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"2:56"</span>
                        </li>
                        <li class="flex items-center gap-4 rounded-lg px-3 py-2 hover:bg-muted">
                            <span class="w-4 text-center text-sm tabular-nums text-muted-foreground">"5"</span>
                            <span class="size-10 shrink-0 rounded-md border border-border" style="background:linear-gradient(135deg, color-mix(in oklab, var(--chart-4) 45%, transparent), color-mix(in oklab, var(--chart-1) 35%, transparent))"></span>
                            <span class="min-w-0 flex-1"><span class="block truncate font-medium">"Small Hours"</span><span class="block text-xs text-muted-foreground">"12.0M plays"</span></span>
                            <span class="text-sm tabular-nums text-muted-foreground">"5:10"</span>
                        </li>
                    </ol>
                </div>
            </div>
        </section>
    }
}
// </music-artist-profile>

// <music-audio-effects>
fn music_audio_effects() -> impl IntoView {
    let levels = [RwSignal::new(vec![70.0]), RwSignal::new(vec![25.0]), RwSignal::new(vec![45.0]), RwSignal::new(vec![55.0])];
    view! {
        <section data-block="" class="@container w-full bg-background text-foreground px-6 py-12">
            <div class="mx-auto w-full max-w-md">
                <div class="rounded-xl border border-border bg-card p-6">
                    <div class="flex items-center justify-between gap-3">
                        <h2 class="font-semibold">"Effects"</h2>
                        <div class="flex gap-1" role="group" aria-label="Preset">
                            {[("Flat", [0.0, 0.0, 50.0, 50.0]), ("Hall", [70.0, 25.0, 45.0, 55.0]), ("Tape", [20.0, 40.0, 60.0, 35.0])]
                                .into_iter()
                                .map(|(name, values)| view! {
                                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| { for (level, value) in levels.into_iter().zip(values) { level.set(vec![value]); } }>{name}</Button>
                                })
                                .collect_view()}
                        </div>
                    </div>
                    <div class="mt-5 grid gap-5">
                        {["Reverb", "Delay", "Low", "High"]
                            .into_iter()
                            .zip(levels)
                            .map(|(name, level)| view! {
                                <div class="grid gap-2">
                                    <div class="flex justify-between text-sm"><span class="font-medium">{name}</span><output class="tabular-nums text-muted-foreground">{move || format!("{:.0}%", level.with(|value| value[0]))}</output></div>
                                    <Slider label=name value=level />
                                </div>
                            })
                            .collect_view()}
                    </div>
                    <div class="mt-5 grid gap-3 border-t border-border pt-4">
                        <div class="flex items-center justify-between"><span class="text-sm font-medium">"Normalize volume"</span><Switch label="Normalize volume" default_checked=true /></div>
                        <div class="flex items-center justify-between"><span class="text-sm font-medium">"Crossfade between tracks"</span><Switch label="Crossfade between tracks" /></div>
                    </div>
                </div>
            </div>
        </section>
    }
}
// </music-audio-effects>
