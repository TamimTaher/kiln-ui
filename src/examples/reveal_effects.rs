use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::reveal_effects::{scoped_transition, AutoHeight, BurstShape, DistortionWave, Entrance, EntranceMotion, ImageGenerationReveal, ImageRevealPreset, MotionGrid, PageTransitionShared, PointerBurst, PointerMotion, PointerMotionKind, ScrollProgress, Shine, Spring, WaveDirection};
use crate::ui::select::Select;
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "reveal-effects",
    title: "Reveal Effects",
    summary: "Reveal prepared images and transition between live views.",
    examples: &[
        ("image-generation-reveal", "Image Generation Reveal", "Image", "Preview a pixel or gradient loader as it dissolves into a prepared image."),
        ("distortion-wave-transition", "Distortion Wave", "Transition", "Send a vertical, horizontal, or centered wave across a live view."),
        ("motion-entrance-presets", "Entrance Motion", "Motion", "Replay separate fade, blur, slide, and zoom effects, or combine them."),
        ("auto-height-panel", "Auto Height", "Motion", "Expand the explanation while the card animates to the content’s measured height."),
        ("interactive-card-motion", "Magnetic and Tilt", "Motion", "Move a mouse over the surfaces to pull one card and tilt the other."),
        ("pointer-burst-effects", "Pointer Effects", "Motion", "Choose a ring, ripple, crosshair, burst, or particles, then click the surface."),
        ("particle-celebration", "Particle Celebration", "Motion", "Send a short particle burst when an item is liked."),
        ("motion-grid-frames", "Motion Grid", "Motion", "Start or pause the frame sequence in each dot grid."),
        ("scroll-progress-motion", "Scroll Progress", "Motion", "Scroll the article or the cards to see their progress indicators move."),
        ("spring-handle", "Spring Handle", "Motion", "Drag the handle or press Enter to stretch and release the coil."),
        ("page-motion", "Page Transitions", "Transition", "Choose a transition and switch views within the preview."),
        ("theme-wipe", "Theme Wipe", "Transition", "Switch a preview between light and dark and choose the direction of the wipe."),
        ("shine-sweep", "Shine Sweep", "Motion", "Play a single sweep or repeat it while the control is on."),
    ],
    source: include_str!("reveal_effects.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "image-generation-reveal" => image_generation().into_any(),
        "distortion-wave-transition" => wave_transition().into_any(),
        "motion-entrance-presets" => motion_entrance().into_any(),
        "auto-height-panel" => auto_height().into_any(),
        "interactive-card-motion" => pointer_motion().into_any(),
        "pointer-burst-effects" => click_effects().into_any(),
        "particle-celebration" => particles().into_any(),
        "motion-grid-frames" => grid_frames().into_any(),
        "scroll-progress-motion" => scroll_progress().into_any(),
        "spring-handle" => spring_handle().into_any(),
        "page-motion" => page_motion().into_any(),
        "theme-wipe" => theme_wipe().into_any(),
        "shine-sweep" => shine_sweep().into_any(),
        _ => ().into_any(),
    }
}

// <image-generation-reveal>
fn image_generation() -> impl IntoView {
    let preset = RwSignal::new(ImageRevealPreset::OrganicPixels);
    let pending = RwSignal::new(false);
    let replay = move |_| {
        pending.set(true);
        set_timeout(move || { let _ = pending.try_set(false); }, Duration::from_millis(900));
    };
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <ImageGenerationReveal src="/cult-media/glass-mountains.webp" alt="Mountain peaks above a sea of clouds"
                pending=pending preset=preset class="rounded-xl border" />
            <div class="flex flex-wrap items-end justify-between gap-3">
                <div class="grid gap-1.5 text-sm font-medium">
                    <span>"Reveal style"</span>
                    <Select label="Reveal style" class="h-9! bg-background"
                        on_change=move |value: String| preset.set(match value.as_str() {
                            "mechanic" => ImageRevealPreset::MechanicPixels,
                            "sweep" => ImageRevealPreset::GradientSweep,
                            _ => ImageRevealPreset::OrganicPixels,
                        })>
                        <option value="organic">"Organic pixels"</option>
                        <option value="mechanic">"Mechanical pixels"</option>
                        <option value="sweep">"Gradient sweep"</option>
                    </Select>
                </div>
                <button type="button" class="h-9 rounded-md bg-primary px-3 text-sm font-medium text-primary-foreground disabled:opacity-50"
                    disabled=pending on:click=replay>
                    {move || if pending.get() { "Preparing image" } else { "Replay reveal" }}
                </button>
            </div>
        </div>
    }
}
// </image-generation-reveal>

// <distortion-wave-transition>
fn wave_transition() -> impl IntoView {
    let revealed = RwSignal::new(false);
    let direction = RwSignal::new(WaveDirection::Vertical);
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <DistortionWave revealed=revealed direction=direction class="rounded-xl border"
                revealed_content=Box::new(move || view! {
                    <section class="grid min-h-36 content-center gap-2 bg-emerald-100 p-6 text-emerald-950 dark:bg-emerald-950 dark:text-emerald-100">
                        <h2 class="text-xl font-semibold">"Proof approved"</h2>
                        <p class="text-sm">"This print can now be sent to the press."</p>
                    </section>
                }.into_any())>
                <section class="grid min-h-36 content-center gap-2 bg-card p-6 text-card-foreground">
                    <h2 class="text-xl font-semibold">"Review print proof"</h2>
                    <p class="text-sm text-muted-foreground">"Confirm the final proof before printing."</p>
                </section>
            </DistortionWave>
            <div class="flex flex-wrap items-end justify-between gap-3">
                <div class="grid gap-1.5 text-sm font-medium">
                    <span>"Wave direction"</span>
                    <Select label="Wave direction" class="h-9! bg-background"
                        on_change=move |value: String| direction.set(match value.as_str() {
                            "horizontal" => WaveDirection::Horizontal,
                            "center" => WaveDirection::Center,
                            _ => WaveDirection::Vertical,
                        })>
                        <option value="vertical">"Vertical"</option>
                        <option value="horizontal">"Horizontal"</option>
                        <option value="center">"Center outward"</option>
                    </Select>
                </div>
                <button type="button" class="h-9 rounded-md bg-primary px-3 text-sm font-medium text-primary-foreground"
                    on:click=move |_| revealed.update(|on| *on = !*on)>
                    {move || if revealed.get() { "Back to proof" } else { "Approve proof" }}
                </button>
            </div>
        </div>
    }
}
// </distortion-wave-transition>

// <motion-entrance-presets>
fn motion_entrance() -> impl IntoView {
    let shown = RwSignal::new(true);
    let run = StoredValue::new(0_u32);
    let replay = move |_| {
        let next = run.get_value().wrapping_add(1);
        run.set_value(next);
        shown.set(false);
        set_timeout(move || {
            if run.try_get_value() == Some(next) { let _ = shown.try_set(true); }
        }, Duration::from_millis(340));
    };
    view! {
        <div class="grid w-full max-w-lg gap-4">
            <div class="grid grid-cols-2 gap-2 sm:grid-cols-5">
                {[(EntranceMotion::Fade, "Fade"), (EntranceMotion::Blur, "Blur"), (EntranceMotion::Slide, "Slide"), (EntranceMotion::Zoom, "Zoom"), (EntranceMotion::Combined, "Combined")]
                    .map(|(motion, name)| view! {
                        <Entrance shown=shown motion=motion class="grid min-h-18 place-items-center rounded-lg border bg-card p-3 text-sm">
                            {name}
                        </Entrance>
                    }).collect_view()}
            </div>
            <Button size=Size::Sm variant=Variant::Outline class="justify-self-start" on:click=replay>"Replay entrances"</Button>
        </div>
    }
}
// </motion-entrance-presets>

// <auto-height-panel>
fn auto_height() -> impl IntoView {
    let expanded = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <AutoHeight class="rounded-xl border bg-card">
                <div class="grid gap-2 p-4 text-sm">
                    <h3 class="font-medium">"Draft delivery"</h3>
                    <p class="text-muted-foreground">"The print proof is ready for a first review."</p>
                    <Show when=move || expanded.get()>
                        <p class="text-muted-foreground">"Check the margins, compare both type sizes, and flag anything that should move before the next proof."</p>
                        <p class="text-muted-foreground">"The notes stay with this version for the next reviewer."</p>
                    </Show>
                </div>
            </AutoHeight>
            <Button size=Size::Sm variant=Variant::Outline
                attr:aria-expanded=move || expanded.get().to_string() class="justify-self-start"
                on:click=move |_| expanded.update(|open| *open = !*open)>{move || if expanded.get() { "Show less" } else { "Show more" }}</Button>
        </div>
    }
}
// </auto-height-panel>

// <interactive-card-motion>
fn pointer_motion() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-lg gap-3 sm:grid-cols-2">
            <PointerMotion kind=PointerMotionKind::Magnetic class="grid min-h-32 place-items-center rounded-xl border bg-muted/40 p-4">
                <div class="rounded-lg border bg-card px-5 py-3 text-sm font-medium shadow-sm">"Magnetic"</div>
            </PointerMotion>
            <PointerMotion kind=PointerMotionKind::Tilt strength=17.0 class="grid min-h-32 place-items-center rounded-xl border bg-muted/40 p-4">
                <div class="rounded-lg border bg-card px-6 py-3 text-sm font-medium shadow-sm">"Tilt"</div>
            </PointerMotion>
        </div>
    }
}
// </interactive-card-motion>

// <pointer-burst-effects>
fn click_effects() -> impl IntoView {
    let shape = RwSignal::new(BurstShape::Ring);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <PointerBurst shape=shape class="overflow-hidden rounded-xl border">
                <button type="button" class="min-h-36 w-full rounded-xl bg-card px-5 text-center text-sm outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring">
                    "Click to play the pointer effect"
                </button>
            </PointerBurst>
            <Select label="Pointer effect" on_change=move |value: String| shape.set(match value.as_str() {
                "ripple" => BurstShape::Ripple,
                "crosshair" => BurstShape::Crosshair,
                "burst" => BurstShape::Burst,
                "particles" => BurstShape::Particles,
                _ => BurstShape::Ring,
            })>
                <option value="ring">"Ring"</option><option value="ripple">"Ripple"</option>
                <option value="crosshair">"Crosshair"</option><option value="burst">"Burst"</option>
                <option value="particles">"Particles"</option>
            </Select>
        </div>
    }
}
// </pointer-burst-effects>

// <particle-celebration>
fn particles() -> impl IntoView {
    let liked = RwSignal::new(false);
    view! {
        <PointerBurst center=true shape=BurstShape::Particles class="min-w-32 rounded-lg p-9">
            <Button variant=Variant::Outline attr:aria-pressed=move || liked.get().to_string()
                on:click=move |_| liked.update(|liked| *liked = !*liked)>
                <crate::icons::Icon d=crate::icons::HEART />
                {move || if liked.get() { "Liked" } else { "Like" }}
            </Button>
        </PointerBurst>
    }
}
// </particle-celebration>

// <motion-grid-frames>
fn grid_frames() -> impl IntoView {
    const SWEEP: &[u64] = &[0b00001_00001_00001_00001_00001, 0b00010_00010_00010_00010_00010, 0b00100_00100_00100_00100_00100, 0b01000_01000_01000_01000_01000, 0b10000_10000_10000_10000_10000];
    const ORBIT: &[u64] = &[0b00100, 0b01000_00000, 0b10000_00000_00000, 0b01000_00000_00000_00000, 0b00100_00000_00000_00000_00000, 0b00010_00000_00000_00000, 0b00001_00000_00000, 0b00010_00000];
    const PULSE: &[u64] = &[0b00100_00100_11111_00100_00100, 0b00000_01110_01110_01110_00000, 0b01110_10001_10001_10001_01110];
    let playing = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <div class="flex justify-around gap-3 rounded-xl border bg-card p-4">
                {[(SWEEP, "Sweep"), (ORBIT, "Orbit"), (PULSE, "Pulse")].map(|(frames, label)| view! {
                    <MotionGrid frames=frames playing=playing label=label />
                }).collect_view()}
            </div>
            <Button size=Size::Sm variant=Variant::Outline class="justify-self-start" on:click=move |_| playing.update(|on| *on = !*on)>
                {move || if playing.get() { "Pause grids" } else { "Play grids" }}
            </Button>
        </div>
    }
}
// </motion-grid-frames>

// <scroll-progress-motion>
fn scroll_progress() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <ScrollProgress label="Production notes" class="rounded-xl border bg-card">
                <div class="grid gap-6 p-5 text-sm">
                    {["Choose a paper stock", "Check colors on the proof", "Adjust the crop marks", "Approve the print run", "Review the shipping label"]
                        .map(|label| view! { <div class="grid min-h-14 content-center border-b">{label}</div> }).collect_view()}
                </div>
            </ScrollProgress>
            <ScrollProgress horizontal=true label="Print stages" class="min-w-0 rounded-xl border bg-card">
                <div class="flex w-max gap-3 p-4 text-sm">
                    {["Draft", "Review", "Approved", "Printing", "Delivered"].map(|label| view! { <span class="rounded-md bg-muted px-3 py-2">{label}</span> }).collect_view()}
                </div>
            </ScrollProgress>
        </div>
    }
}
// </scroll-progress-motion>

// <spring-handle>
fn spring_handle() -> impl IntoView {
    view! { <Spring class="w-full max-w-sm rounded-xl border bg-muted/40">"Drag"</Spring> }
}
// </spring-handle>

// <page-motion>
fn page_motion() -> impl IntoView {
    let scope = NodeRef::<leptos::html::Div>::new();
    let page = RwSignal::new(0_usize);
    let effect = RwSignal::new("slide".to_string());
    let go = move |next: usize| {
        let current = page.get_untracked();
        if next == current { return; }
        let Some(scope) = scope.get_untracked() else { page.set(next); return };
        let _ = scope.set_attribute("data-direction", if next > current { "forward" } else { "back" });
        let effect = effect.get_untracked();
        let chosen = if effect == "random" {
            let choices = ["slide", "fade", "zoom", "iris", "wipe", "bands", "stack", "flow", "chop", "push"];
            choices[(web_sys::js_sys::Math::random() * choices.len() as f64) as usize]
        } else {
            &effect
        };
        let _ = scope.set_attribute("data-effect", chosen);
        scoped_transition(&scope, move || { let _ = page.try_set(next); });
    };
    let names = ["Overview", "Process", "Results"];
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <style>{PAGE_TRANSITIONS}</style>
            <div role="group" aria-label="Choose a page" class="flex flex-wrap gap-2">
                {names.into_iter().enumerate().map(|(index, label)| view! {
                    <Button size=Size::Sm variant=Variant::Outline attr:aria-pressed=move || (index == page.get()).to_string()
                        on:click=move |_| go(index)>{label}</Button>
                }).collect_view()}
            </div>
            <div node_ref=scope data-slot="page-motion" class="overflow-hidden rounded-xl border bg-card [view-transition-scope:all]">
                <section class="grid min-h-44 content-center gap-2 p-5"
                    class:pr-16=move || page.get() != 1>
                    <PageTransitionShared name="print-studio-cover" class="relative aspect-square size-11 overflow-hidden rounded-lg bg-[linear-gradient(145deg,#ad6d51,#572e28_70%)] data-[wide]:h-12 data-[wide]:w-full data-[wide]:aspect-auto"
                        attr:data-wide=move || (page.get() == 1).then_some("")>
                        <span aria-hidden="true" class="absolute inset-x-0 bottom-0 h-1/2 -skew-x-12 bg-[repeating-linear-gradient(60deg,transparent_0_9px,#fff5_9px_10px)]"></span>
                    </PageTransitionShared>
                    <h3 class="font-medium">{move || names[page.get()]}</h3>
                    <p class="text-sm text-muted-foreground">{move || ["The print studio’s quarterly report.", "A review of the proofing and production workflow.", "The color and registration held across the full run."][page.get()]}</p>
                </section>
            </div>
            <Select label="Page effect" on_change=move |next| effect.set(next)>
                <option value="slide">"Slide"</option><option value="fade">"Fade"</option><option value="push">"Push"</option>
                <option value="zoom">"Zoom"</option><option value="iris">"Iris"</option><option value="wipe">"Wipe"</option>
                <option value="bands">"Bands"</option><option value="stack">"Stack"</option><option value="flow">"Flow"</option><option value="chop">"Chop"</option>
                <option value="random">"Random"</option>
            </Select>
        </div>
    }
}

const PAGE_TRANSITIONS: &str = r#"
[data-slot="page-motion"]::view-transition { overflow: clip; }
[data-slot="page-motion"]::view-transition-group(root) { animation-duration: 380ms; }
[data-slot="page-motion"]::view-transition-group(print-studio-cover) { animation-duration: 380ms; animation-timing-function: cubic-bezier(.2,.7,.25,1); }
[data-slot="page-motion"]::view-transition-old(root) { animation: kiln-page-leave 300ms ease-in both; }
[data-slot="page-motion"]::view-transition-new(root) { animation: kiln-page-enter 380ms cubic-bezier(.2,.7,.25,1) both; }
[data-slot="page-motion"][data-direction="back"] { --kiln-page-dir: -1; }
[data-slot="page-motion"][data-effect="slide"] { --kiln-page-in: translateX(calc(var(--kiln-page-dir,1)*22%)); --kiln-page-out: translateX(calc(var(--kiln-page-dir,1)*-16%)); }
[data-slot="page-motion"][data-effect="push"] { --kiln-page-in: translateX(calc(var(--kiln-page-dir,1)*100%)); --kiln-page-out: translateX(calc(var(--kiln-page-dir,1)*-100%)); }
[data-slot="page-motion"][data-effect="zoom"] { --kiln-page-in: scale(.86); --kiln-page-out: scale(1.08); }
[data-slot="page-motion"][data-effect="stack"] { --kiln-page-in: translateY(35%) scale(.9); --kiln-page-out: scale(.88); }
[data-slot="page-motion"][data-effect="flow"] { --kiln-page-in: translateX(calc(var(--kiln-page-dir,1)*35%)) skewX(-14deg); --kiln-page-out: translateX(calc(var(--kiln-page-dir,1)*-20%)) skewX(-8deg); }
[data-slot="page-motion"][data-effect="iris"]::view-transition-new(root) { animation-name: kiln-page-iris; }
[data-slot="page-motion"][data-effect="wipe"] { --kiln-page-clip: inset(0 100% 0 0); }
[data-slot="page-motion"][data-effect="wipe"][data-direction="back"] { --kiln-page-clip: inset(0 0 0 100%); }
[data-slot="page-motion"][data-effect="bands"] { --kiln-page-clip: inset(45% 0 45% 0); }
[data-slot="page-motion"][data-effect="chop"] { --kiln-page-clip: inset(0 0 100% 0); }
@keyframes kiln-page-enter { from { opacity: 0; clip-path: var(--kiln-page-clip,inset(0)); transform: var(--kiln-page-in,none); } to { opacity: 1; clip-path: inset(0); transform: none; } }
@keyframes kiln-page-leave { to { opacity: 0; transform: var(--kiln-page-out,none); } }
@keyframes kiln-page-iris { from { clip-path: circle(0%); } to { clip-path: circle(72%); } }
"#;
// </page-motion>

// <theme-wipe>
fn theme_wipe() -> impl IntoView {
    let scope = NodeRef::<leptos::html::Div>::new();
    let dark = RwSignal::new(false);
    let direction = RwSignal::new("east".to_string());
    let toggle = move |_| {
        let Some(scope) = scope.get_untracked() else { return };
        let _ = scope.set_attribute("data-wipe", &direction.get_untracked());
        scoped_transition(&scope, move || { let _ = dark.try_update(|dark| *dark = !*dark); });
    };
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <style>{THEME_WIPE}</style>
            <div data-slot="theme-wipe" node_ref=scope class=move || if dark.get() {
                "grid min-h-32 content-center gap-2 overflow-hidden rounded-xl border border-neutral-700 bg-neutral-950 p-5 text-neutral-100"
            } else {
                "grid min-h-32 content-center gap-2 overflow-hidden rounded-xl border border-neutral-300 bg-neutral-50 p-5 text-neutral-950"
            }>
                <h3 class="font-semibold">"Field notes"</h3>
                <p class="text-sm">{move || if dark.get() { "Dark theme" } else { "Light theme" }}</p>
            </div>
            <div class="flex flex-wrap items-center gap-2">
                <Button size=Size::Sm variant=Variant::Outline on:click=toggle>"Toggle preview theme"</Button>
                <Select label="Wipe direction" on_change=move |next| direction.set(next)>
                    <option value="east">"Left to right"</option><option value="west">"Right to left"</option>
                    <option value="south">"Top to bottom"</option><option value="north">"Bottom to top"</option>
                </Select>
            </div>
        </div>
    }
}

const THEME_WIPE: &str = r#"
[data-slot="theme-wipe"]::view-transition { overflow: clip; }
[data-slot="theme-wipe"]::view-transition-group(root) { animation-duration: 680ms; }
[data-slot="theme-wipe"]::view-transition-old(root) { animation: none; }
[data-slot="theme-wipe"]::view-transition-new(root) { animation: kiln-theme-wipe 680ms ease-in-out both; mix-blend-mode: normal; }
[data-slot="theme-wipe"][data-wipe="west"] { --kiln-theme-crop: inset(0 0 0 100%); }
[data-slot="theme-wipe"][data-wipe="south"] { --kiln-theme-crop: inset(0 0 100% 0); }
[data-slot="theme-wipe"][data-wipe="north"] { --kiln-theme-crop: inset(100% 0 0 0); }
@keyframes kiln-theme-wipe { from { clip-path: var(--kiln-theme-crop,inset(0 100% 0 0)); } to { clip-path: inset(0); } }
"#;
// </theme-wipe>

// <shine-sweep>
fn shine_sweep() -> impl IntoView {
    let run = RwSignal::new(0_u32);
    let looping = RwSignal::new(false);
    let play = move || run.update(|epoch| *epoch = epoch.wrapping_add(1));
    Effect::new(move |_| {
        if looping.get() {
            play();
            if let Ok(timer) = set_interval_with_handle(play, Duration::from_millis(1700)) {
                on_cleanup(move || timer.clear());
            }
        }
    });
    view! {
        <div class="grid w-full max-w-xs gap-3">
            <Shine run=run class="grid min-h-22 place-items-center rounded-xl border bg-card text-sm font-medium">"Read the field notes"</Shine>
            <div class="flex flex-wrap gap-2">
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| play()>"Play sweep"</Button>
                <Button size=Size::Sm variant=Variant::Outline on:click=move |_| looping.update(|playing| *playing = !*playing)>
                    {move || if looping.get() { "Stop sweeps" } else { "Repeat sweeps" }}
                </Button>
            </div>
        </div>
    }
}
// </shine-sweep>
