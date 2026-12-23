//! Device frames and opt-in media previews.

use super::button::{Button, Variant};
use super::dialog::{Dialog, DialogContent, DialogDescription, DialogTitle, DialogTrigger};
use leptos::html;
use leptos::prelude::*;
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum DeviceStyle {
    #[default]
    Desktop,
    Terminal,
    Wrist,
    Browser,
}

#[derive(Clone, Copy, Default)]
pub enum BrowserHeader {
    #[default] Full,
    Safari,
    Minimal,
    Hidden,
}

/// Decorative device chrome around caller-provided app content.
#[component]
pub fn DeviceFrame(
    #[prop(into)] label: String,
    #[prop(optional)] style: DeviceStyle,
    #[prop(optional, into)] address: Option<String>,
    #[prop(optional)] browser_header: BrowserHeader,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let chrome = match style {
        DeviceStyle::Desktop => "w-full max-w-xl gap-0",
        DeviceStyle::Terminal => "w-full max-w-sm gap-0",
        DeviceStyle::Wrist => "w-52 max-w-full gap-0",
        DeviceStyle::Browser => "w-full max-w-xl gap-0",
    };
    let frame = match style {
        DeviceStyle::Desktop => "rounded-2xl border-4 border-[#2d3d3b] bg-[#162625]",
        DeviceStyle::Terminal => "rounded-2xl border-[12px] border-[#c8b58b] bg-[#242723] p-2.5",
        DeviceStyle::Wrist => "rounded-[2.4rem] border-[7px] border-[#506362] bg-[#142725] p-1.5",
        DeviceStyle::Browser => "overflow-hidden rounded-xl border bg-card",
    };
    view! {
        <figure data-slot="device-frame" aria-label=label class=format!("mx-auto grid min-w-0 {chrome} {class}")>
            <div class=frame>
                {(style == DeviceStyle::Browser && !matches!(browser_header, BrowserHeader::Hidden)).then(|| view! {
                    <div class=if matches!(browser_header, BrowserHeader::Safari) { "relative flex min-w-0 items-center gap-2 border-b bg-muted p-2 text-xs" }
                        else { "flex min-w-0 items-center gap-2 border-b p-2 text-xs" }>
                        {(!matches!(browser_header, BrowserHeader::Minimal)).then(|| view! {
                            <div aria-hidden="true" class="flex shrink-0 gap-1">
                                <span class="size-1.5 rounded-full bg-[#d08f5f]"></span>
                                <span class="size-1.5 rounded-full bg-[#cdb768]"></span>
                                <span class="size-1.5 rounded-full bg-[#85ab87]"></span>
                            </div>
                        })}
                        {address.map(|address| view! {
                            <span class=if matches!(browser_header, BrowserHeader::Safari) { "mx-auto max-w-48 min-w-0 flex-1 truncate rounded-md border bg-background px-2 py-1 text-center font-mono text-muted-foreground" }
                                else { "min-w-0 flex-1 truncate rounded-md border bg-background px-2 py-1 font-mono text-muted-foreground" } dir="ltr">{address}</span>
                        })}
                    </div>
                })}
                <div data-slot="device-display" class=match style {
                    DeviceStyle::Wrist => "overflow-hidden rounded-[1.8rem]",
                    DeviceStyle::Terminal => "overflow-hidden rounded-[1.25rem]",
                    DeviceStyle::Desktop => "overflow-hidden rounded-xl",
                    DeviceStyle::Browser => "overflow-hidden",
                }>{children()}</div>
            </div>
            {(style == DeviceStyle::Desktop).then(|| view! {
                <div aria-hidden="true" class="mx-auto grid w-20 place-items-center">
                    <div class="h-7 w-9 bg-[#435652]"></div><div class="h-1.5 w-full rounded-full bg-[#435652]"></div>
                </div>
            })}
        </figure>
    }
}

#[derive(Clone, Copy, Default)]
pub enum MediaTone {
    #[default] Dark,
    Light,
}

fn media_overlay(tone: MediaTone) -> &'static str {
    match tone {
        MediaTone::Dark => "bg-linear-to-r from-black/80 to-black/30 text-white",
        MediaTone::Light => "bg-linear-to-r from-white/95 to-white/45 text-[#202520]",
    }
}

/// A static image hero using the same readable overlay as the video background.
#[component]
pub fn ImageBackdrop(
    #[prop(into)] src: String,
    #[prop(into)] alt: String,
    #[prop(optional)] tone: MediaTone,
    children: Children,
) -> impl IntoView {
    view! {
        <figure data-slot="image-backdrop" class="relative w-full max-w-xl overflow-hidden rounded-xl border bg-[#203530]">
            <img src=src alt=alt class="aspect-video w-full object-cover" loading="lazy" />
            <div class=format!("absolute inset-0 grid content-center p-5 {}", media_overlay(tone))>{children()}</div>
        </figure>
    }
}

/// A muted clip with an explicit play/pause control and optional hover playback.
#[component]
pub fn ClipPreview(
    #[prop(into)] src: String,
    #[prop(into)] label: String,
    #[prop(optional, into)] poster: Option<String>,
    #[prop(optional)] hover_play: bool,
    #[prop(optional)] native_controls: bool,
    #[prop(optional)] crop: bool,
    #[prop(optional)] tone: MediaTone,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let video = NodeRef::<html::Video>::new();
    let playing = RwSignal::new(false);
    let auto = StoredValue::new(false);
    let failed = RwSignal::new(false);
    let toggle = move |_| {
        let Some(video) = video.get_untracked() else { return };
        auto.set_value(false);
        failed.set(false);
        if video.paused() {
            play_muted(&video);
        } else {
            let _ = video.pause();
        }
    };
    view! {
        <figure data-slot="clip-preview" class="relative w-full max-w-xl overflow-hidden rounded-xl border bg-[#203530]"
            on:pointerenter=move |event: leptos::ev::PointerEvent| {
                if !hover_play || event.pointer_type() != "mouse" { return; }
                let allow = window().match_media("(hover: hover) and (prefers-reduced-motion: no-preference)").ok().flatten()
                    .is_some_and(|media| media.matches());
                if let Some(video) = video.get_untracked().filter(|_| allow) {
                    if video.paused() {
                        auto.set_value(true);
                        play_muted(&video);
                    }
                }
            }
            on:pointerleave=move |_| {
                if auto.get_value() {
                    auto.set_value(false);
                    if let Some(video) = video.get_untracked() { let _ = video.pause(); }
                }
            }>
            <video node_ref=video src=src poster=poster muted controls=native_controls playsinline preload="none" aria-label=label
                class=if crop { "aspect-square w-full object-cover" } else { "aspect-video w-full object-cover" }
                on:play=move |_| playing.set(true)
                on:pause=move |_| playing.set(false) on:ended=move |_| playing.set(false)
                on:error=move |_| { playing.set(false); failed.set(true); }></video>
            {children.map(|children| view! {
                <div class=format!("pointer-events-none absolute inset-0 grid content-center p-5 {}", media_overlay(tone))>
                    {children()}
                </div>
            })}
            <figcaption class=if native_controls { "border-t bg-card p-2" } else { "absolute inset-e-2 bottom-2 flex items-end gap-2" }>
                <Show when=move || failed.get()><span role="status" class="rounded bg-black/80 p-1.5 text-xs text-white">"Video unavailable"</span></Show>
                {(!native_controls).then(|| view! {
                    <Button on:click=toggle variant=Variant::Secondary
                        class="text-xs">{move || if playing.get() { "Pause clip" } else { "Play clip" }}</Button>
                })}
            </figcaption>
        </figure>
    }
}

fn play_muted(video: &web_sys::HtmlVideoElement) {
    video.set_muted(true);
    if let Ok(pending) = video.play() {
        spawn_local(async move {
            // Pausing or removing the video may abort a pending play request.
            // Media errors are reported by the element's error event.
            let _ = JsFuture::from(pending).await;
        });
    }
}

/// Load a valid YouTube video ID only after the visitor opens the video dialog.
#[component]
pub fn VideoEmbed(
    #[prop(into)] title: String,
    #[prop(into)] video_id: String,
    #[prop(optional, into)] thumbnail: Option<String>,
    #[prop(optional)] portrait: bool,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let id = parse_youtube_id(&video_id);
    let valid = id.is_some();
    let src = StoredValue::new(format!("https://www.youtube-nocookie.com/embed/{}?autoplay=1", id.unwrap_or_default()));
    let open = RwSignal::new(false);
    let label = StoredValue::new(title.clone());
    view! {
        <div class=format!("grid w-full max-w-md gap-2 {class}") data-slot="video-embed">
            {thumbnail.map(|url| view! {
                <img src=url alt="" loading="lazy" class="aspect-video w-full rounded-xl border object-cover" />
            })}
            {if valid {
                view! {
                    <Dialog open=open>
                        <DialogTrigger>{format!("Play {title}")}</DialogTrigger>
                        <DialogContent class="sm:max-w-2xl" show_close_button=true>
                            <DialogTitle>{title.clone()}</DialogTitle>
                            <DialogDescription>"Video hosted by YouTube."</DialogDescription>
                            <Show when=move || open.get()>
                                <iframe src=src.get_value() title=label.get_value() allow="autoplay; encrypted-media; picture-in-picture"
                                    allowfullscreen referrerpolicy="strict-origin-when-cross-origin"
                                    class=if portrait { "mx-auto aspect-square max-h-[65dvh] w-auto max-w-full rounded-lg border-0" }
                                        else { "aspect-video w-full rounded-lg border-0" }></iframe>
                            </Show>
                        </DialogContent>
                    </Dialog>
                }.into_any()
            } else { view! { <p class="text-sm text-muted-foreground">"Video unavailable"</p> }.into_any() }}
        </div>
    }
}

fn parse_youtube_id(input: &str) -> Option<String> {
    let valid = |id: &str| id.len() == 11 && id.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'));
    let input = input.trim();
    if valid(input) { return Some(input.to_owned()); }
    let url = web_sys::Url::new(input).ok()?;
    if url.protocol() != "https:" { return None; }
    let path = url.pathname();
    let id = match url.hostname().as_str() {
        "youtu.be" => path.trim_start_matches('/').to_owned(),
        "youtube.com" | "www.youtube.com" | "m.youtube.com" if path == "/watch" =>
            url.search().trim_start_matches('?').split('&').find_map(|pair| pair.strip_prefix("v="))?.to_owned(),
        "youtube.com" | "www.youtube.com" | "www.youtube-nocookie.com" =>
            path.strip_prefix("/embed/").or_else(|| path.strip_prefix("/shorts/"))?.to_owned(),
        _ => return None,
    };
    valid(&id).then_some(id)
}

#[derive(Clone, Copy)]
pub struct SocialQuote {
    pub speaker: &'static str,
    pub affiliation: &'static str,
    pub quote: &'static str,
    pub permalink: Option<&'static str>,
}

/// A grid of attributed excerpts with optional links to their original posts.
#[component]
pub fn SocialQuoteGrid(quotes: Vec<SocialQuote>) -> impl IntoView {
    view! {
        <div data-slot="social-quote-grid" class="w-full min-w-0 @container">
            <ul class="grid gap-3 @lg:grid-cols-2">
                {quotes.into_iter().map(|quote| view! {
                    <li class="min-w-0 rounded-xl border bg-card p-4">
                        <figure class="grid gap-3">
                            <blockquote class="text-sm leading-relaxed">{quote.quote}</blockquote>
                            <figcaption class="flex flex-wrap items-baseline gap-2 text-sm">
                                <span class="font-semibold">{quote.speaker}</span>
                                <span class="text-xs text-muted-foreground">{quote.affiliation}</span>
                                {quote.permalink.map(|url| view! {
                                    <a href=url class="text-xs underline underline-offset-4">{format!("Post by {}", quote.speaker)}</a>
                                })}
                            </figcaption>
                        </figure>
                    </li>
                }).collect_view()}
            </ul>
        </div>
    }
}
