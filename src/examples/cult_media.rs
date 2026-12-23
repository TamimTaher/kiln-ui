//! Device, media, and quotation examples.

use crate::site::Gallery;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::cult_media::{BrowserHeader, ClipPreview, DeviceFrame, DeviceStyle, ImageBackdrop, MediaTone, SocialQuote, SocialQuoteGrid, VideoEmbed};
use crate::ui::select::Select;
use crate::ui::tabs::{Tabs, TabsContent, TabsList, TabsTrigger};
use leptos::prelude::*;

pub const GALLERY: Gallery = Gallery {
    slug: "cult-media",
    title: "Cult UI Media",
    summary: "Device frames, video controls, and editorial quotations.",
    examples: &[
        ("cult-apple-pro-display-xdr", "Desktop display", "Device", "Frame an artwork in a desktop display."),
        ("cult-apple-watch-ultra", "Wrist display", "Device", "Change the workout view on a wrist display."),
        ("cult-apple-keyboard", "Keyboard display", "Device", "Show the selected key and its purpose."),
        ("cult-mac-screen", "Retro desktop", "Device", "View a proof on a warm-toned CRT."),
        ("cult-mock-browser-window", "Browser window", "Device", "Frame a reading list inside a browser window."),
        ("cult-terminal-animation", "Terminal animation", "Device", "Replay a short build transcript."),
        ("cult-bg-media", "Background video", "Video", "Play a background clip behind a title."),
        ("cult-hover-video-player", "Hover video player", "Video", "Start a muted clip on hover or with the play control."),
        ("cult-youtube-video-player", "YouTube dialog", "Video", "Load an external video only after opening the player."),
        ("cult-tweet-grid", "Social quote grid", "Social", "Present attributed excerpts in a responsive grid."),
        ("cult-browser-window-styles", "Browser frame variants", "Device", "Switch between Chromium, Safari, and minimal frames, with optional sidebars."),
        ("cult-terminal-animation-tabs", "Terminal command tabs", "Device", "Replay install, build, and deploy transcripts with typed delay and output status."),
        ("cult-wrist-display-compass", "Wrist display compass", "Device", "Switch between activity complications and turn a compass with the crown controls."),
        ("cult-bg-media-image", "Background image overlays", "Video", "Compare light and dark overlays with a static image backdrop."),
        ("cult-hover-video-controls", "Hover video controls and crop", "Video", "Switch between browser controls, playback overlay, and a square crop."),
        ("cult-youtube-video-url", "YouTube thumbnail and URL formats", "Video", "Open privacy-enhanced embeds from an ID, a watch URL, and a short URL."),
    ],
    source: include_str!("cult_media.rs"),
    render,
};

fn render(id: &str) -> AnyView {
    match id {
        "cult-apple-pro-display-xdr" => desktop().into_any(),
        "cult-apple-watch-ultra" => wrist().into_any(),
        "cult-apple-keyboard" => keyboard().into_any(),
        "cult-mac-screen" => desktop_crt().into_any(),
        "cult-mock-browser-window" => browser().into_any(),
        "cult-terminal-animation" => terminal().into_any(),
        "cult-bg-media" => background().into_any(),
        "cult-hover-video-player" => hover().into_any(),
        "cult-youtube-video-player" => youtube().into_any(),
        "cult-tweet-grid" => social().into_any(),
        "cult-browser-window-styles" => browser_styles().into_any(),
        "cult-terminal-animation-tabs" => terminal_tabs().into_any(),
        "cult-wrist-display-compass" => wrist_compass().into_any(),
        "cult-bg-media-image" => background_image().into_any(),
        "cult-hover-video-controls" => hover_controls().into_any(),
        "cult-youtube-video-url" => youtube_urls().into_any(),
        _ => ().into_any(),
    }
}

// <cult-demo-clip>
const CLIP: &str = "https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4";
// </cult-demo-clip>

// <cult-apple-pro-display-xdr>
fn desktop() -> impl IntoView {
    let open = RwSignal::new(0usize);
    let modes = [
        ("Artwork", "Contours", "PRINT STUDY 06", "bg-[#d5ded5] text-[#1e3833]"),
        ("Proof", "Field proofs", "QUEUED 03/08", "bg-[#e9daba] text-[#493526]"),
        ("Archive", "March editions", "LIBRARY", "bg-[#cbdbe5] text-[#25374a]"),
    ];
    view! {
        <DeviceFrame label="Desktop display">
            <div class=move || format!("relative grid aspect-video min-h-36 place-items-center p-5 pb-12 {}", modes[open.get()].3)>
                <div class="border-2 border-current p-3 text-center" aria-live="polite">
                    <p class="text-xs font-medium tracking-[.2em]">{move || modes[open.get()].2}</p>
                    <p class="font-serif text-2xl italic">{move || modes[open.get()].1}</p>
                </div>
                <div role="group" aria-label="Screen mode" class="absolute inset-x-0 bottom-1 mx-auto flex w-fit max-w-full flex-wrap gap-1 rounded-lg bg-black/70 p-1">
                    {modes.iter().enumerate().map(|(index, &(name, ..))| view! {
                        <Button size=Size::Xs variant=Variant::Secondary attr:aria-pressed=move || (open.get() == index).to_string()
                            on:click=move |_| open.set(index)>{name}</Button>
                    }).collect_view()}
                </div>
            </div>
        </DeviceFrame>
    }
}
// </cult-apple-pro-display-xdr>

// <cult-apple-watch-ultra>
fn wrist() -> impl IntoView {
    let distance = RwSignal::new(false);
    view! {
        <DeviceFrame label="Fitness watch" style=DeviceStyle::Wrist>
            <div class="grid aspect-square place-content-center gap-2 bg-[#172925] p-4 text-center text-[#f4f5df]">
                <p class="text-xs text-[#c4dc8c]">"Morning ride"</p>
                <output class="font-mono text-2xl">{move || if distance.get() { "8.2 km" } else { "28:32" }}</output>
                <button type="button" class="rounded-full border border-current px-2 py-1 text-xs" on:click=move |_| distance.update(|value| *value = !*value)>
                    {move || if distance.get() { "Show time" } else { "Show distance" }}
                </button>
            </div>
        </DeviceFrame>
    }
}
// </cult-apple-watch-ultra>

// <cult-apple-keyboard>
fn keyboard() -> impl IntoView {
    let input = RwSignal::new(None::<&'static str>);
    let rows: &[&[&str]] = &[
        &["Mute", "Previous", "Play", "Next"],
        &["Esc", "1", "2", "3", "4", "5"],
        &["Tab", "Q", "W", "E", "R", "T"],
        &["Shift", "A", "S", "D", "F"],
        &["Ctrl", "Alt", "Space", "Enter"],
    ];
    view! {
        <div class="grid max-w-full gap-2">
            <div role="group" aria-label="Keyboard layout" class="grid gap-1 rounded-xl border bg-muted p-2">
                {rows.iter().map(|row| view! {
                    <div class="flex gap-1">
                        {row.iter().copied().map(|key| view! {
                            <button type="button" class="min-w-7 rounded border bg-background px-1 py-1.5 font-mono text-[.65rem] aria-pressed:bg-primary aria-pressed:text-primary-foreground sm:min-w-9"
                                aria-pressed=move || (input.get() == Some(key)).to_string()
                                on:click=move |_| input.set(Some(key))>{key}</button>
                        }).collect_view()}
                    </div>
                }).collect_view()}
            </div>
            <output class="text-sm text-muted-foreground">{move || match input.get() {
                Some("Mute") => "Media shortcut · Toggle sound".into(),
                Some("Previous") => "Media shortcut · Previous track".into(),
                Some("Play") => "Media shortcut · Play or pause".into(),
                Some("Next") => "Media shortcut · Next track".into(),
                Some(key) => format!("Selected key: {key}"),
                None => "Select a key".into(),
            }}</output>
        </div>
    }
}
// </cult-apple-keyboard>

// <cult-mac-screen>
fn desktop_crt() -> impl IntoView {
    view! {
        <DeviceFrame label="Vintage desktop display" style=DeviceStyle::Terminal>
            <div class="grid aspect-[4/3] place-items-center bg-[#222c20] p-4 text-center text-[#e6eac4]">
                <div class="grid gap-2 text-sm">
                    <p class="font-mono text-xs">"PAPER STUDIO // 1994"</p>
                    <p class="font-serif text-2xl">"Proof ready"</p>
                </div>
            </div>
        </DeviceFrame>
    }
}
// </cult-mac-screen>

// <cult-mock-browser-window>
fn browser() -> impl IntoView {
    view! {
        <DeviceFrame label="Reading list preview" style=DeviceStyle::Browser address="library.example/reading">
            <div class="grid gap-3 p-5">
                <p class="font-semibold">"Reading list"</p>
                <ul class="grid gap-1.5 text-sm text-muted-foreground">
                    <li class="border-t pt-1.5">"A note on uncoated stock"</li>
                    <li class="border-t pt-1.5">"Spot color in small editions"</li>
                </ul>
            </div>
        </DeviceFrame>
    }
}
// </cult-mock-browser-window>

// <cult-terminal-animation>
fn terminal() -> impl IntoView {
    let run = RwSignal::new(0u32);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <DeviceFrame label="Build terminal" style=DeviceStyle::Terminal>
                <For each=move || [run.get()] key=|run| *run children=|_| view! {
                    <div class="cult-terminal grid min-h-32 content-center gap-1 bg-[#222c20] p-4 font-mono text-xs leading-6 text-[#e6eac4]">
                        <p>"$ cargo build --release"</p>
                        <p>"Compiling paper-studio"</p>
                        <p>"Finished release build"</p>
                    </div>
                } />
            </DeviceFrame>
            <Button size=Size::Sm variant=Variant::Outline on:click=move |_| run.update(|run| *run = run.wrapping_add(1))>"Replay build"</Button>
        </div>
    }
}
// </cult-terminal-animation>

// <cult-bg-media>
// Include demo: cult-demo-clip
fn background() -> impl IntoView {
    view! {
        <ClipPreview src=CLIP label="Time-lapse of a flower opening">
            <p class="text-xs font-medium tracking-widest">"FIELD NOTES"</p>
            <p class="font-serif text-2xl sm:text-4xl">"In bloom"</p>
        </ClipPreview>
    }
}
// </cult-bg-media>

// <cult-hover-video-player>
// Include demo: cult-demo-clip
fn hover() -> impl IntoView {
    view! { <ClipPreview src=CLIP label="Time-lapse of a flower opening" hover_play=true /> }
}
// </cult-hover-video-player>

// <cult-youtube-video-player>
fn youtube() -> impl IntoView {
    view! { <VideoEmbed title="Big Buck Bunny" video_id="aqz-KE-bpKQ" /> }
}
// </cult-youtube-video-player>

// <cult-tweet-grid>
fn social() -> impl IntoView {
    view! { <SocialQuoteGrid quotes=vec![
        SocialQuote { speaker: "Ira Saye", affiliation: "Illustrator", quote: "The warm paper leaves just enough room for the blue to carry the image.", permalink: None },
        SocialQuote { speaker: "Noor Patel", affiliation: "Press operator", quote: "A second proof showed where to open the shadows without flattening the ink.", permalink: None },
    ] /> }
}
// </cult-tweet-grid>

// <cult-browser-window-styles>
fn browser_styles() -> impl IntoView {
    let chrome = RwSignal::new(0usize);
    let aside = RwSignal::new(1usize);
    let size = RwSignal::new(1usize);
    let dark = RwSignal::new(false);
    let headers = [BrowserHeader::Full, BrowserHeader::Safari, BrowserHeader::Minimal, BrowserHeader::Hidden];
    let widths = ["max-w-xs", "max-w-md", "max-w-lg", "max-w-xl"];
    view! {
        <div class="grid w-full min-w-0 max-w-xl gap-3">
            {move || view! {
                <DeviceFrame label="Studio dashboard preview" style=DeviceStyle::Browser address="press.example/editions"
                    browser_header=headers[chrome.get()] class=widths[size.get()]>
                    <div class=if dark.get() { "grid min-h-36 bg-[#1b252b] text-[#e1f0ee]" } else { "grid min-h-36 bg-[#e5ede9] text-[#233831]" }
                        style:grid-template-columns=match aside.get() { 1 => "minmax(3.5rem, 1fr) minmax(0, 3fr)", 2 => "minmax(0, 3fr) minmax(3.5rem, 1fr)", _ => "1fr" }>
                        {move || (aside.get() != 0).then(|| view! {
                            <aside class="border-current/20 p-2 text-xs max-sm:p-1" class:order-last=move || aside.get() == 2>
                                <h3 class="mb-2 font-semibold">"Studio"</h3>
                                <ul class="grid gap-1"><li>"Editions"</li><li>"Proofs"</li><li>"Archive"</li></ul>
                            </aside>
                        })}
                        <section class="border-s border-current/10 p-3">
                            <h3 class="text-sm font-semibold">"Recent editions"</h3>
                            <div class="mt-2 grid gap-2 text-xs">
                                <p class="rounded border border-current/30 p-2">"Paper studies · In print"</p>
                                <p class="rounded border border-current/30 p-2">"Field notes · Draft"</p>
                            </div>
                        </section>
                    </div>
                </DeviceFrame>
            }}
            <div class="grid gap-2 sm:grid-cols-3">
                {[("Browser header", chrome, ["Chromium","Safari","Minimal","Hidden"].as_slice()),
                  ("Sidebar", aside, ["None","Left","Right"].as_slice()),
                  ("Frame size", size, ["Small","Medium","Large","Extra large"].as_slice())].into_iter().map(|(name, signal, options)| view! {
                    <div class="grid gap-1 text-sm">
                        <span>{name}</span>
                        <Select label=name class="w-full min-w-0 bg-background" value=Signal::derive(move || signal.get().to_string())
                            on_change=move |value: String| signal.set(value.parse::<usize>().unwrap_or(0).min(options.len()-1))>
                            {options.iter().enumerate().map(|(i, label)| view! { <option value=i.to_string()>{*label}</option> }).collect_view()}
                        </Select>
                    </div>
                }).collect_view()}
            </div>
            <label class="flex items-center gap-2 text-sm">
                <input type="checkbox" prop:checked=dark on:change=move |_| dark.update(|on| *on = !*on) /> "Dark preview"
            </label>
        </div>
    }
}
// </cult-browser-window-styles>

// <cult-terminal-animation-tabs>
fn terminal_tabs() -> impl IntoView {
    let command = RwSignal::new("Install".to_string());
    let replay = RwSignal::new(0u32);
    let scripts = [
        ("Install", "$ cargo fetch --locked", "Downloading pinned packages", "Dependencies ready"),
        ("Build", "$ cargo build --release", "Compiling studio assets", "Release build ready"),
        ("Deploy", "$ studio-preview publish", "Validating proof artifacts", "Preview published"),
    ];
    view! {
        <div class="grid w-full max-w-md gap-3">
            <DeviceFrame label="Command terminal" style=DeviceStyle::Terminal>
                <Tabs value=command>
                    <TabsList attr:aria-label="Terminal command" class="m-2">
                        {scripts.iter().map(|&(name, ..)| view! { <TabsTrigger value=name>{name}</TabsTrigger> }).collect_view()}
                    </TabsList>
                    {scripts.into_iter().map(|(name, command_line, detail, status)| view! {
                        <TabsContent value=name>
                            {move || (command.get() == name).then(|| {
                                replay.track();
                                view! {
                                    <div class="cult-terminal grid min-h-28 content-center gap-1 bg-[#222c20] p-4 font-mono text-xs leading-5 text-[#e6eac4]">
                                        <p>{command_line}</p><p>{detail}</p><p class="font-bold text-[#b9e697]">{status}</p>
                                    </div>
                                }
                            })}
                        </TabsContent>
                    }).collect_view()}
                </Tabs>
            </DeviceFrame>
            <Button size=Size::Sm variant=Variant::Outline class="motion-reduce:hidden" on:click=move |_| replay.update(|r| *r = r.wrapping_add(1))>"Replay transcript"</Button>
        </div>
    }
}
// </cult-terminal-animation-tabs>

// <cult-wrist-display-compass>
fn wrist_compass() -> impl IntoView {
    let reading = RwSignal::new(0usize);
    let angle = RwSignal::new(0i32);
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <DeviceFrame label="Field watch" style=DeviceStyle::Wrist>
                <div class="grid aspect-square place-content-center justify-items-center gap-1 bg-[#172925] p-4 text-center text-[#f4f5df]">
                    <Show when=move || reading.get() == 0 fallback=move || view! {
                        <p class="text-xs text-[#c4dc8c]">{move || if reading.get() == 1 { "Elevation" } else { "Heart rate" }}</p>
                        <output class="font-mono text-2xl">{move || if reading.get() == 1 { "322 m" } else { "110 BPM" }}</output>
                    }>
                        <p class="text-xs text-[#c4dc8c]">"Compass"</p>
                        <div class="grid size-20 place-items-center rounded-full border-2 border-[#c4dc8c] bg-[#233b2f]" aria-hidden="true">
                            <svg class="size-10 origin-center motion-safe:transition-transform" viewBox="0 0 40 40"
                                style:transform=move || format!("rotate({}deg)", angle.get())>
                                <path d="M20 4 29 31 20 25 11 31Z" fill="#f1ab8a"></path>
                            </svg>
                        </div>
                        <output class="font-mono">{move || format!("{}°",angle.get().rem_euclid(360))}</output>
                    </Show>
                </div>
            </DeviceFrame>
            <div role="group" aria-label="Watch complications" class="flex flex-wrap justify-center gap-2">
                {["Compass", "Elevation", "Heart rate"].into_iter().enumerate().map(|(i, name)| view! {
                    <Button variant=Variant::Outline size=Size::Sm attr:aria-pressed=move || (reading.get() == i).to_string()
                        class="aria-pressed:bg-primary aria-pressed:text-primary-foreground"
                        on:click=move |_| reading.set(i)>{name}</Button>
                }).collect_view()}
            </div>
            <Show when=move || reading.get() == 0>
                <div role="group" aria-label="Compass crown" class="flex flex-wrap justify-center gap-2">
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| angle.update(|a| *a = a.wrapping_sub(15))>"Turn left"</Button>
                    <Button variant=Variant::Outline size=Size::Sm on:click=move |_| angle.update(|a| *a = a.wrapping_add(15))>"Turn right"</Button>
                </div>
            </Show>
        </div>
    }
}
// </cult-wrist-display-compass>

// <cult-background-image-src>
const BACKDROP: &str = "https://images.unsplash.com/photo-1506905925346-21bda4d32df4?w=800&h=450&fit=crop";
// </cult-background-image-src>

// <cult-bg-media-image>
// Include demo: cult-background-image-src
fn background_image() -> impl IntoView {
    let light = RwSignal::new(true);
    view! {
        <div class="grid w-full max-w-xl gap-3">
            {move || view! {
                <ImageBackdrop src=BACKDROP alt="A layered mountain landscape"
                    tone=if light.get() { MediaTone::Light } else { MediaTone::Dark }>
                    <p class="text-xs font-medium tracking-widest">"FIELD NOTES"</p>
                    <h3 class="font-serif text-2xl sm:text-4xl">"High country"</h3>
                </ImageBackdrop>
            }}
            <label class="flex gap-2 text-sm">
                <input type="checkbox" prop:checked=light on:change=move |_| light.update(|on| *on = !*on) /> "Light overlay"
            </label>
        </div>
    }
}
// </cult-bg-media-image>

// <cult-hover-video-controls>
// Include demo: cult-demo-clip
// Include demo: cult-background-image-src
fn hover_controls() -> impl IntoView {
    let native = RwSignal::new(true);
    let crop = RwSignal::new(false);
    let caption = RwSignal::new(false);
    view! {
        <div class="grid w-full max-w-md gap-3">
            {move || {
                let show_overlay = caption.get();
                view! {
                    <ClipPreview src=CLIP label="Time-lapse of a flower opening" poster=BACKDROP hover_play=true
                        native_controls=native.get() crop=crop.get()>
                        {show_overlay.then(|| view! { <span class="font-serif text-xl">"Flower opening"</span> })}
                    </ClipPreview>
                }
            }}
            <div class="flex flex-wrap gap-3 text-sm">
                <label><input type="checkbox" prop:checked=native on:change=move |_| native.update(|on| *on = !*on) /> " Browser controls"</label>
                <label><input type="checkbox" prop:checked=crop on:change=move |_| crop.update(|on| *on = !*on) /> " Square crop"</label>
                <label><input type="checkbox" prop:checked=caption on:change=move |_| caption.update(|on| *on = !*on) /> " Caption overlay"</label>
            </div>
        </div>
    }
}
// </cult-hover-video-controls>

// <cult-youtube-video-url>
// Include demo: cult-background-image-src
fn youtube_urls() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-2xl gap-3 @container">
            <div class="grid gap-3 @md:grid-cols-2">
                <VideoEmbed title="Bunny demo from watch URL" video_id="https://www.youtube.com/watch?v=aqz-KE-bpKQ"
                    thumbnail=BACKDROP />
                <VideoEmbed title="Bunny demo from short URL" video_id="https://youtu.be/aqz-KE-bpKQ?t=25"
                    thumbnail=BACKDROP portrait=true class="self-start" />
            </div>
            <VideoEmbed title="Bunny demo from video ID" video_id="aqz-KE-bpKQ" />
        </div>
    }
}
// </cult-youtube-video-url>

