//! Additional examples built from the kit's existing components.

use crate::site::Gallery;
use crate::ui::ai_elements::{PromptInput, PromptSubmission};
use crate::ui::backspace_text::BackspaceText;
use crate::ui::bubble::{Bubble, BubbleVariant};
use crate::ui::button::{Button, Size, Variant};
use crate::ui::charts::Row;
use crate::ui::code_block::{CodeBlock, CodeBlockActions, CodeBlockContent, CodeBlockCopyButton, CodeBlockHeader, CodeBlockTitle};
use crate::ui::color_picker::{ColorPicker, ColorPickerContent, ColorPickerInput, ColorPickerSlider, ColorPickerSwatchPreview, ColorPickerTrigger, Channel, Format};
use crate::ui::copy_button::CopyButton;
use crate::ui::cult_illustrations::AssistantOrb;
use crate::ui::floating_panel::{FloatingPanel, FloatingPanelBody, FloatingPanelClose, FloatingPanelContent, FloatingPanelControl, FloatingPanelHeader, FloatingPanelTitle, FloatingPanelTrigger};
use crate::ui::globe_chart::{GlobeChart, GlobeGraticule, GlobeLand, GlobeSphere, GlobeTooltip};
use crate::ui::gradient_text::GradientText;
use crate::ui::iphone::Iphone;
use crate::ui::select::Select;
use crate::ui::popover::{Popover, PopoverContent, PopoverTitle, PopoverTrigger};
use crate::ui::progress::Progress;
use crate::ui::route_map_chart::{Route, RouteMapPlaces, RouteMapRoutes};
use crate::ui::slider::Slider;
use crate::ui::sliding_number::SlidingNumber;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use crate::ui::text_fx::reduced_motion;
use crate::ui::timer::{TimeUnit, Timer, TimerAction, TimerArea, TimerControl, TimerItem, TimerSeparator, TimerTrigger};
use leptos::prelude::*;
use std::time::Duration;

pub const GALLERY: Gallery = Gallery {
    slug: "presentation-variants",
    title: "Presentation Variants",
    summary: "Additional examples for the kit's existing component galleries.",
    examples: &[
        ("install-command-tabs", "Package Manager Tabs", "Commands", "Choose npm, pnpm, Yarn, or Bun and copy the selected installation command."),
        ("theme-palette-editor", "Theme Palette Editor", "Theme", "Edit a swatch, lock it, then cycle through palettes without changing the locked color."),
        ("floating-panel-tools", "Floating Tool Panels", "Workspace", "Open a note, palette, action list, or proof in a draggable panel."),
        ("popover-palette-actions", "Palette and Action Popovers", "Tools", "Choose a swatch, create an item, or preview a print from an anchored panel."),
        ("globe-labeled-routes", "Labeled Globe Routes", "Routes", "Turn a globe with labeled cities, selectable regions, and curved connections."),
        ("gradient-heading-variants", "Gradient Heading Presets", "Typography", "Compare three palettes, four sizes, and five weights on semantic headings."),
        ("rolling-value-callbacks", "Rolling Precision and Format", "Formatting", "Roll fixed-precision and currency values and see the completion callback fire after the digits settle."),
        ("rolling-number-spring", "Rolling Number Spring Controls", "Animation", "Tune the feel of the digit transition by changing mass, stiffness, and damping."),
        ("speech-bubble-cursor", "Speech Bubble Cursor", "Conversation", "Compare a message with a caret to a plain message."),
        ("text-motion-presets", "Text Motion Presets", "Animation", "Choose and replay eight distinct text entrance treatments."),
        ("timer-display-variants", "Timer Styles and Sizes", "Appearance", "Compare four visual treatments and three sizes with the same starting time."),
        ("timer-progress-stopwatch", "Stopwatch with Progress", "Controls", "Start, pause, resume, or reset a countdown and track its progress."),
        ("typewriter-with-prefix", "Typewriter with a Fixed Prefix", "Conversation", "Keep the opening words in place as the next phrase is typed."),
        ("phone-frame-previews", "Phone Frame Finishes", "Device", "Switch finishes and cycle through four activity cutout sizes."),
        ("prompt-composer-sending", "Prompt Composer Sending State", "Conversation", "Compose a prompt, attach a file, and follow simulated send feedback."),
    ],
    source: include_str!("cult_reference_variants.rs"),
    render,
};

fn render(slug: &str) -> AnyView {
    match slug {
        "install-command-tabs" => package_tabs().into_any(),
        "theme-palette-editor" => palette_editor().into_any(),
        "floating-panel-tools" => floating_tools().into_any(),
        "popover-palette-actions" => popover_tools().into_any(),
        "globe-labeled-routes" => globe_routes().into_any(),
        "gradient-heading-variants" => gradient_headings().into_any(),
        "rolling-value-callbacks" => rolling_values().into_any(),
        "rolling-number-spring" => rolling_spring().into_any(),
        "speech-bubble-cursor" => speech_cursor().into_any(),
        "text-motion-presets" => text_motion_presets().into_any(),
        "timer-display-variants" => timer_styles().into_any(),
        "timer-progress-stopwatch" => timer_progress().into_any(),
        "typewriter-with-prefix" => fixed_prefix().into_any(),
        "phone-frame-previews" => phone_finishes().into_any(),
        "prompt-composer-sending" => prompt_sending().into_any(),
        _ => ().into_any(),
    }
}

// <install-command-tabs>
fn package_tabs() -> impl IntoView {
    let managers = [("npm", "npm install lodash"), ("pnpm", "pnpm add lodash"), ("Yarn", "yarn add lodash"), ("Bun", "bun add lodash")];
    view! {
        <div class="w-full max-w-md">
            <Tabs default_value="npm">
                <TabsList attr:aria-label="Package manager">
                    {managers.map(|(label, _)| view! { <TabsTrigger value=label>{label}</TabsTrigger> }).into_iter().collect_view()}
                </TabsList>
                {managers.map(|(label, command)| view! {
                    <TabsContent value=label>
                        <CodeBlock>
                            <CodeBlockHeader>
                                <CodeBlockTitle>"Install Lodash"</CodeBlockTitle>
                                <CodeBlockActions><CodeBlockCopyButton value=command /></CodeBlockActions>
                            </CodeBlockHeader>
                            <CodeBlockContent code=command />
                        </CodeBlock>
                    </TabsContent>
                }).into_iter().collect_view()}
            </Tabs>
        </div>
    }
}
// </install-command-tabs>

// <theme-palette-editor>
fn palette_editor() -> impl IntoView {
    const NAMES: [&str; 3] = ["Accent", "Paper", "Ink"];
    const THEMES: [[&str; 3]; 3] = [
        ["#9d412c", "#f7ebd4", "#281e19"],
        ["#286457", "#e3f0e9", "#192b27"],
        ["#6050a0", "#eeeaf9", "#26233b"],
    ];
    let colors = THEMES[0].map(|color| RwSignal::new(color.to_owned()));
    let locked = RwSignal::new(None::<usize>);
    let index = RwSignal::new(0usize);
    let tokens = Signal::derive(move || colors.iter().enumerate()
        .map(|(id, color)| format!("--sample-{}: {};", NAMES[id].to_ascii_lowercase(), color.get()))
        .collect::<Vec<_>>().join("\n"));
    view! {
        <div class="grid w-full max-w-lg gap-3">
            <div class="grid gap-2 sm:grid-cols-3">
                {colors.into_iter().enumerate().map(|(id, color)| view! {
                    <div class="grid min-w-0 gap-1.5 rounded-lg border p-2.5">
                        <ColorPicker value=color format=Format::Hsla on_value_change=move |value| color.set(value)>
                            <ColorPickerTrigger variant=Variant::Outline>
                                <ColorPickerSwatchPreview />
                                {NAMES[id]}
                            </ColorPickerTrigger>
                            <ColorPickerContent>
                                <ColorPickerSlider channel=Channel::Hue />
                                <ColorPickerSlider channel=Channel::Saturation />
                                <ColorPickerSlider channel=Channel::Lightness />
                                <ColorPickerInput channel=Channel::Hex label="Exact color" />
                            </ColorPickerContent>
                        </ColorPicker>
                        <Button variant=Variant::Ghost size=Size::Sm attr:aria-pressed=move || (locked.get()==Some(id)).to_string()
                            on:click=move |_| locked.update(|selected| *selected = if *selected == Some(id) { None } else { Some(id) })>
                            {format!("Lock {}", NAMES[id].to_ascii_lowercase())}
                        </Button>
                    </div>
                }).collect_view()}
            </div>
            <section class="rounded-xl border p-4" style=move || format!("background:{};color:{}", colors[1].get(), colors[2].get())>
                <p class="font-semibold">"Sample publication"</p>
                <span class="mt-2 block h-1 w-14 rounded-full" style=move || format!("background:{}", colors[0].get())></span>
            </section>
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline on:click=move |_| {
                    let next = (index.get_untracked()+1)%THEMES.len();
                    index.set(next);
                    for (id, color) in colors.iter().enumerate() {
                        if locked.get_untracked() != Some(id) { color.set(THEMES[next][id].to_owned()); }
                    }
                }>"Next palette"</Button>
                <CopyButton content=tokens>"Copy CSS"</CopyButton>
                <Button variant=Variant::Ghost on:click=move |_| {
                    locked.set(None);
                    index.set(0);
                    for (color, initial) in colors.into_iter().zip(THEMES[0]) { color.set(initial.to_owned()); }
                }>"Reset palette"</Button>
            </div>
        </div>
    }
}
// </theme-palette-editor>

// <floating-panel-tools>
// Include demo: panel-tool-content
fn floating_tools() -> impl IntoView {
    let result = RwSignal::new(String::new());
    view! {
        <div class="grid w-full max-w-lg justify-items-center gap-4">
            <div class="flex flex-wrap justify-center gap-2">
                {["Add note", "Choose color", "Quick actions", "Preview proof"].into_iter().enumerate().map(|(kind, title)| view! {
                    <FloatingPanel default_size=(280.0, 220.0) min_size=(200.0, 150.0)>
                        <FloatingPanelTrigger>{title}</FloatingPanelTrigger>
                        <FloatingPanelContent>
                            <FloatingPanelHeader>
                                <FloatingPanelTitle>{title}</FloatingPanelTitle>
                                <FloatingPanelControl><FloatingPanelClose label="Close panel">"Close"</FloatingPanelClose></FloatingPanelControl>
                            </FloatingPanelHeader>
                            <FloatingPanelBody><ToolContent kind=kind result=result /></FloatingPanelBody>
                        </FloatingPanelContent>
                    </FloatingPanel>
                }).collect_view()}
            </div>
            <p role="status" class="text-sm text-muted-foreground">{result}</p>
        </div>
    }
}
// </floating-panel-tools>

// <popover-palette-actions>
// Include demo: panel-tool-content
fn popover_tools() -> impl IntoView {
    let result = RwSignal::new(String::new());
    view! {
        <div class="grid w-full max-w-lg justify-items-center gap-4">
            <div class="flex flex-wrap justify-center gap-2">
                {["Add feedback", "Choose color", "Quick actions", "Preview proof"].into_iter().enumerate().map(|(kind, title)| view! {
                    <Popover>
                        <PopoverTrigger>{title}</PopoverTrigger>
                        <PopoverContent>
                            <PopoverTitle>{title}</PopoverTitle>
                            <ToolContent kind=kind result=result />
                        </PopoverContent>
                    </Popover>
                }).collect_view()}
            </div>
            <p role="status" class="text-sm text-muted-foreground">{result}</p>
        </div>
    }
}
// </popover-palette-actions>

// <panel-tool-content>
#[component]
fn ToolContent(kind: usize, result: RwSignal<String>) -> impl IntoView {
    match kind {
        0 => {
            let note = RwSignal::new(String::new());
            view! {
                <form class="grid gap-2" on:submit=move |event| {
                    event.prevent_default();
                    let text = note.get_untracked();
                    if !text.trim().is_empty() { result.set(format!("Saved: {}", text.trim())); note.set(String::new()); }
                }>
                    <label class="grid gap-1 text-sm">"Note"
                        <textarea rows=2 required maxlength=120 class="rounded-control border bg-background p-2"
                            prop:value=move || note.get() on:input=move |event| note.set(event_target_value(&event))></textarea>
                    </label>
                    <Button size=Size::Sm attr:r#type="submit">"Save note"</Button>
                </form>
            }.into_any()
        }
        1 => view! {
            <div role="group" aria-label="Proof colors" class="flex flex-wrap gap-2">
                {["Ochre", "Spruce", "Lilac"].into_iter().map(|label| view! {
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| result.set(format!("Selected {label}"))>{label}</Button>
                }).collect_view()}
            </div>
        }.into_any(),
        2 => view! {
            <div class="grid gap-2">
                {["Create draft", "Duplicate proof", "Archive sample"].into_iter().map(|action| view! {
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| result.set(format!("Ran {action}"))>{action}</Button>
                }).collect_view()}
            </div>
        }.into_any(),
        _ => view! {
            <figure class="grid aspect-[2/1] place-content-center rounded-lg bg-[#d3bd95] px-4 text-center text-[#2e211a]">
                <p class="font-serif text-xl">"Proof No. 4"</p>
                <figcaption class="font-mono text-xs">"Uncoated paper"</figcaption>
            </figure>
        }.into_any(),
    }
}
// </panel-tool-content>

// <globe-labeled-routes>
fn globe_routes() -> impl IntoView {
    let rotation = RwSignal::new((8.0, 39.0));
    let places = vec![
        Row::named("Lisbon", &[("longitude", -9.15), ("latitude", 38.73)]),
        Row::named("Berlin", &[("longitude", 13.40), ("latitude", 52.52)]),
        Row::named("Cairo", &[("longitude", 31.24), ("latitude", 30.04)]),
        Row::named("Toronto", &[("longitude", -79.38), ("latitude", 43.65)]),
    ];
    let routes = vec![Route::new("Lisbon", "Berlin", 14.0), Route::new("Lisbon", "Cairo", 9.0), Route::new("Lisbon", "Toronto", 7.0)];
    view! {
        <div class="grid w-full max-w-md justify-items-center gap-3 rounded-xl border bg-card p-3">
            <div class="flex flex-wrap gap-2">
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| rotation.set((8.0, 39.0))>"Europe and Africa"</Button>
                <Button variant=Variant::Outline size=Size::Sm on:click=move |_| rotation.set((-46.0, 35.0))>"Atlantic"</Button>
            </div>
            <GlobeChart data=places rotation=rotation aria_label="Production routes" class="w-full max-w-72">
                <GlobeSphere /><GlobeGraticule /><GlobeLand />
                <RouteMapRoutes routes=routes />
                <RouteMapPlaces show_labels=true />
                <GlobeTooltip />
            </GlobeChart>
        </div>
    }
}
// </globe-labeled-routes>

// <gradient-heading-variants>
fn gradient_headings() -> impl IntoView {
    let palette = RwSignal::new(0usize);
    let weight = RwSignal::new(2usize);
    let sizes = ["text-2xl", "text-3xl", "text-4xl", "text-5xl"];
    let palettes = [
        ("Indigo", ["#6962d8", "#3d83bb"]),
        ("Rose", ["#ae4e82", "#bc5266"]),
        ("Light", ["#698074", "#617584"]),
    ];
    let weights = [("Thin", "font-thin"), ("Regular", "font-normal"), ("Semibold", "font-semibold"), ("Bold", "font-bold"), ("Black", "font-black")];
    view! {
        <div class="grid w-full max-w-md gap-4">
            <div class="flex flex-wrap gap-2">
                <Select label="Gradient palette" on_change=move |value: String| palette.set(value.parse().unwrap_or(0))>
                    {palettes.into_iter().enumerate().map(|(i, (name, _))| view! { <option value=i.to_string()>{name}</option> }).collect_view()}
                </Select>
                <Select label="Heading weight" value=Signal::derive(move || weight.get().to_string())
                    on_change=move |value: String| weight.set(value.parse().unwrap_or(0))>
                    {weights.into_iter().enumerate().map(|(i, (name, _))| view! { <option value=i.to_string()>{name}</option> }).collect_view()}
                </Select>
            </div>
            {move || {
                let colors = palettes[palette.get()].1.to_vec();
                let weight = weights[weight.get()].1;
                view! {
                    <div class="grid gap-2 rounded-xl border bg-card p-4">
                        {sizes.map(|size| view! {
                            <h2 class=format!("{size} {weight} tracking-tight")><GradientText text="Paper and ink" colors=colors.clone() animate=false /></h2>
                        }).into_iter().collect_view()}
                    </div>
                }
            }}
        </div>
    }
}
// </gradient-heading-variants>

// <rolling-value-callbacks>
fn rolling_values() -> impl IntoView {
    let cents = RwSignal::new(1457_i64);
    let goal = Signal::derive(move || cents.get() as f64 / 100.0);
    let completed = RwSignal::new(None::<i64>);
    let completions = RwSignal::new(0u32);
    view! {
        <div class="grid w-full max-w-md gap-3">
            <div class="grid grid-cols-2 gap-2">
                <div class="grid gap-1 rounded-xl border bg-card p-3">
                    <p class="text-sm text-muted-foreground">"Two decimal places"</p>
                    <SlidingNumber value=goal decimals=2 class="text-2xl" />
                </div>
                <div class="grid gap-1 rounded-xl border bg-card p-3">
                    <p class="text-sm text-muted-foreground">"Currency"</p>
                    <p class="flex text-2xl">"$"<SlidingNumber value=goal decimals=2 grouping=true
                        on_animation_complete=move |_| {
                            completed.set(Some(cents.get_untracked()));
                            completions.update(|count| *count += 1);
                        } /></p>
                </div>
            </div>
            <Button size=Size::Sm class="w-fit" on:click=move |_| {
                cents.update(|value| *value += 1346);
            }>"Increase amount"</Button>
            <p class="text-sm text-muted-foreground">"Completions: " {completions}</p>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{move || match completed.get() {
                Some(value) if value == cents.get() => format!("Settled at ${:.2}", value as f64 / 100.0),
                _ if cents.get() != 1457 => "Rolling…".to_owned(),
                _ => "Ready".to_owned(),
            }}</p>
        </div>
    }
}
// </rolling-value-callbacks>

// <rolling-number-spring>
fn rolling_spring() -> impl IntoView {
    let value = RwSignal::new(18.0);
    let mass = RwSignal::new(vec![1.0_f64]);
    let stiffness = RwSignal::new(vec![120.0_f64]);
    let damping = RwSignal::new(vec![14.0_f64]);
    let motion = move || {
        let omega = (stiffness.get()[0] / mass.get()[0]).sqrt();
        let decay = damping.get()[0] / (2.0 * mass.get()[0]);
        let end = (5.0 / decay).clamp(0.32, 1.6);
        let response = |t: f64| {
            let diff = omega * omega - decay * decay;
            let displacement = if diff > 0.0001 {
                let frequency = diff.sqrt();
                (-decay*t).exp() * ((frequency*t).cos() + decay/frequency * (frequency*t).sin())
            } else if diff < -0.0001 {
                let gap = (-diff).sqrt();
                let slow = -decay + gap;
                let fast = -decay - gap;
                (fast * (slow*t).exp() - slow * (fast*t).exp()) / (fast-slow)
            } else {
                (-decay*t).exp() * (1.0 + decay*t)
            };
            1.0 - displacement
        };
        let complete = response(end).max(0.01);
        let stops = (0..=24).map(|i| format!("{:.4}", response(end * (i as f64 / 24.0)) / complete))
            .collect::<Vec<_>>().join(", ");
        format!("--sliding-number-easing:linear({stops});--sliding-number-duration:{:.0}ms", end*1000.0)
    };
    view! {
        <div class="grid w-full max-w-sm gap-3 rounded-xl border bg-card p-4">
            <div style=motion><SlidingNumber value=value decimals=2 class="text-3xl" /></div>
            <Slider title="Mass" value=mass min=0.5 max=3.0 step=0.1 />
            <Slider title="Stiffness" value=stiffness min=50.0 max=250.0 step=5.0 />
            <Slider title="Damping" value=damping min=5.0 max=30.0 step=1.0 />
            <Button size=Size::Sm class="w-fit" on:click=move |_| value.update(|value| *value += 8.25)>"Roll digits"</Button>
        </div>
    }
}
// </rolling-number-spring>

// <speech-bubble-cursor>
fn speech_cursor() -> impl IntoView {
    view! {
        <div class="grid max-w-sm gap-3">
            <Bubble variant=BubbleVariant::Plain class="relative before:absolute before:-start-1 before:bottom-2 before:size-2 before:rotate-45 before:border-s before:border-b before:bg-card">
                "Review the latest proof."
                <span aria-hidden="true" class="ms-1 inline-block h-3 w-0.5 align-middle bg-current"></span>
            </Bubble>
            <Bubble variant=BubbleVariant::Plain class="relative before:absolute before:-start-1 before:bottom-2 before:size-2 before:rotate-45 before:border-s before:border-b before:bg-card">
                "The new cover is ready."
            </Bubble>
        </div>
    }
}
// </speech-bubble-cursor>

// <text-motion-presets>
fn text_motion_presets() -> impl IntoView {
    let mode = RwSignal::new("fade");
    let replay = RwSignal::new(0u32);
    let modes = [("roll", "Roll in"), ("whip", "Whip in"), ("fade", "Fade in"), ("pop", "Pop in"), ("fade-up", "Fade in up"), ("shift", "Shift in up"), ("whip-up", "Whip in up"), ("calm", "Calm in up")];
    let style = r#"
        @media (prefers-reduced-motion: no-preference) {
            [data-text-motion] { animation: text-motion-in 540ms cubic-bezier(.19,.72,.28,1) both; }
            [data-text-motion="roll"] { --text-motion-start: translateX(-1em) rotate(-18deg); }
            [data-text-motion="whip"] { --text-motion-start: translateX(1.3em) skewX(-24deg); }
            [data-text-motion="pop"] { --text-motion-start: scale(.65); }
            [data-text-motion="fade-up"] { --text-motion-start: translateY(.5em); }
            [data-text-motion="shift"] { --text-motion-start: translate(.35em, .8em); }
            [data-text-motion="whip-up"] { --text-motion-start: translateY(1em) skewY(-13deg); }
            [data-text-motion="calm"] { --text-motion-start: translateY(.2em); animation-duration: 950ms; }
        }
        @keyframes text-motion-in {
            from { opacity: 0; transform: var(--text-motion-start, none); }
            to { opacity: 1; transform: none; }
        }
    "#;
    view! {
        <div class="grid w-full max-w-md gap-3">
            <style>{style}</style>
            <div class="flex flex-wrap gap-2">
                <Select label="Text entrance" value=Signal::derive(move || mode.get().to_owned()) on_change=move |value: String| {
                    if let Some((id, _)) = modes.into_iter().find(|(id, _)| *id == value) { mode.set(id); }
                }>
                    {modes.map(|(id, label)| view! { <option value=id>{label}</option> }).into_iter().collect_view()}
                </Select>
                <Button variant=Variant::Outline on:click=move |_| replay.update(|value| *value = value.wrapping_add(1))>"Replay entrance"</Button>
            </div>
            <div class="grid min-h-28 place-items-center overflow-hidden rounded-xl border bg-card p-5">
                <For each=move || [(mode.get(), replay.get())] key=|item| *item children=|(mode, _)| view! {
                    <p data-text-motion=mode class="text-center font-serif text-3xl">"Notes from the studio"</p>
                } />
            </div>
        </div>
    }
}
// </text-motion-presets>

// <timer-display-variants>
fn timer_styles() -> impl IntoView {
    let variants = [
        ("Filled", "bg-primary text-primary-foreground", "text-2xl"),
        ("Outline", "border", "text-2xl"),
        ("Ghost", "bg-muted", "text-base"),
        ("Destructive", "border border-destructive/50 bg-destructive/10", "text-3xl"),
    ];
    view! {
        <div class="grid w-full max-w-lg grid-cols-2 gap-2">
            {variants.map(|(title, paint, size)| view! {
                <div class=format!("rounded-xl p-3 {paint}")>
                    <p class="mb-2 text-xs font-semibold">{title}</p>
                    <Timer start_ms=93000.0 countdown=true>
                        <TimerArea class=size><TimerItem unit=TimeUnit::Minutes /><TimerSeparator /><TimerItem unit=TimeUnit::Seconds /></TimerArea>
                    </Timer>
                </div>
            }).into_iter().collect_view()}
        </div>
    }
}
// </timer-display-variants>

// <timer-progress-stopwatch>
fn timer_progress() -> impl IntoView {
    let elapsed = RwSignal::new(0.0);
    let complete = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-sm gap-3 rounded-xl border bg-card p-4">
            <Timer start_ms=15000.0 countdown=true interval_ms=100
                on_tick=move |remaining| elapsed.set((15000.0 - remaining) / 150.0)
                on_complete=move |_| complete.set(true)>
                <TimerArea><TimerItem unit=TimeUnit::Minutes /><TimerSeparator /><TimerItem unit=TimeUnit::Seconds /></TimerArea>
                <TimerControl>
                    <TimerTrigger action=TimerAction::Start>"Start proof timer"</TimerTrigger>
                    <TimerTrigger action=TimerAction::Pause>"Pause"</TimerTrigger>
                    <TimerTrigger action=TimerAction::Resume>"Resume"</TimerTrigger>
                    <span on:click=move |_| { elapsed.set(0.0); complete.set(false); }>
                        <TimerTrigger action=TimerAction::Reset keep=true>"Reset"</TimerTrigger>
                    </span>
                </TimerControl>
            </Timer>
            <Progress value=elapsed aria_label="Proof timer progress" />
            <p role="status" class="text-sm text-muted-foreground">{move || complete.get().then_some("Proof timer complete")}</p>
        </div>
    }
}
// </timer-progress-stopwatch>

// <typewriter-with-prefix>
fn fixed_prefix() -> impl IntoView {
    let animate = !reduced_motion();
    view! {
        <div class="grid w-full max-w-xs gap-2">
            <Bubble>"Any news from the studio?"</Bubble>
            <Bubble variant=BubbleVariant::Outgoing class="self-end">
                "The proof is "
                {if animate { view! { <BackspaceText texts=vec!["ready", "in review", "on press"] /> }.into_any() }
                    else { "ready".into_any() }}
            </Bubble>
        </div>
    }
}
// </typewriter-with-prefix>

// <phone-frame-previews>
fn phone_finishes() -> impl IntoView {
    let frame = RwSignal::new(0usize);
    let island = RwSignal::new(0usize);
    let finishes = [
        ("Graphite", "#707878", "#26302e"),
        ("Brass", "#b38f62", "#5d4230"),
        ("Blue", "#6a8fbc", "#263e63"),
    ];
    let modes = [("Compact", "w-[29%] h-3"), ("Wide", "w-1/2 h-4"), ("Large", "w-2/3 h-7"), ("Full activity", "w-4/5 h-10")];
    view! {
        <div class="grid justify-items-center gap-3">
            <div style=move || format!("--phone-edge:{};--phone-body:{}", finishes[frame.get()].1, finishes[frame.get()].2)>
                <Iphone class="w-40 [&_[data-slot=iphone-frame]_.fill-border]:fill-(--phone-edge) [&_[data-slot=iphone-frame]_.fill-card]:fill-(--phone-body) [&_[data-slot=iphone-island]]:hidden">
                    <div class="relative grid h-full place-content-center bg-[#dce6df] px-2 text-center text-[#263a31]">
                        <div data-slot="phone-activity" class=move || format!("absolute start-1/2 top-2 grid -translate-x-1/2 place-items-center overflow-hidden rounded-full bg-[#18261e] text-[.55rem] text-white {}", modes[island.get()].1)>
                            {move || (island.get() > 1).then_some("Proof ready")}
                        </div>
                        <span class="font-serif text-lg">"Studio proofs"</span>
                    </div>
                </Iphone>
            </div>
            <div role="group" aria-label="Frame finish" class="flex flex-wrap justify-center gap-1">
                {finishes.map(|(name, _, _)| name).into_iter().enumerate().map(|(i, name)| view! {
                    <Button size=Size::Sm variant=Variant::Outline class="aria-pressed:border-primary aria-pressed:bg-muted"
                        attr:aria-pressed=move || (frame.get() == i).to_string() on:click=move |_| frame.set(i)>{name}</Button>
                }).collect_view()}
            </div>
            <Button size=Size::Sm variant=Variant::Outline on:click=move |_| island.update(|i| *i = (*i+1)%modes.len())>"Change activity size"</Button>
            <output class="text-sm text-muted-foreground">{move || modes[island.get()].0}</output>
        </div>
    }
}
// </phone-frame-previews>

// <prompt-composer-sending>
fn prompt_sending() -> impl IntoView {
    let text = RwSignal::new(String::new());
    let sending = RwSignal::new(false);
    let delivered = RwSignal::new(String::new());
    view! {
        <div class="grid w-full max-w-lg gap-2">
            <div class="flex items-center gap-2 text-sm">
                <AssistantOrb label="Studio assistant" class="size-7" active=sending />
                <span>"Studio assistant"</span>
            </div>
            <div class="rounded-[.65rem] bg-linear-to-r from-chart-1/70 via-chart-2/70 to-chart-3/70 p-px">
                <PromptInput label="Ask the studio assistant" text=text disabled=sending max_files=1
                    on_send=move |prompt: PromptSubmission| {
                        sending.set(true);
                        let summary = if prompt.files.is_empty() { prompt.text } else { format!("{} · {} attachment", prompt.text, prompt.files.len()) };
                        set_timeout(move || {
                            let _ = delivered.try_set(summary);
                            let _ = sending.try_set(false);
                        }, Duration::from_millis(1000));
                    } />
            </div>
            <p role="status" class="min-h-5 text-sm text-muted-foreground">{move || {
                if sending.get() { "Sending prompt…".to_owned() }
                else if delivered.with(String::is_empty) { String::new() }
                else { format!("Sent: {}", delivered.get()) }
            }}</p>
        </div>
    }
}
// </prompt-composer-sending>
