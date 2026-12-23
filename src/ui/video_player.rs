//! A native video under a control bar you build from parts: play, seek,
//! time, captions and volume, with keyboard shortcuts. The browser still
//! decodes, buffers and draws the captions.

use super::button::{Button, Size, Variant};
use super::class::merge;
use leptos::ev;
use leptos::html::Video;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;

/// What the controls show, read off the video on each of its events.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Media {
    captioned: bool,
    captions: bool,
    current_time: f64,
    duration: f64,
    muted: bool,
    paused: bool,
    volume: f64,
}

const INITIAL: Media = Media { captioned: false, captions: false, current_time: 0.0, duration: 0.0, muted: false, paused: true, volume: 1.0 };

/// The video's captions and subtitles tracks.
fn caption_tracks(video: &web_sys::HtmlVideoElement) -> Vec<JsValue> {
    let Ok(list) = Reflect::get(video, &"textTracks".into()) else { return vec![] };
    let len = Reflect::get(&list, &"length".into()).ok().and_then(|v| v.as_f64()).unwrap_or(0.0) as u32;
    (0..len)
        .filter_map(|i| Reflect::get(&list, &i.into()).ok())
        .filter(|t| Reflect::get(t, &"kind".into()).ok().and_then(|k| k.as_string()).is_some_and(|k| k == "captions" || k == "subtitles"))
        .collect()
}

fn showing(track: &JsValue) -> bool {
    Reflect::get(track, &"mode".into()).ok().and_then(|m| m.as_string()).as_deref() == Some("showing")
}

fn read(video: &web_sys::HtmlVideoElement) -> Media {
    let tracks = caption_tracks(video);
    Media {
        captioned: !tracks.is_empty(),
        captions: tracks.iter().any(showing),
        current_time: video.current_time(),
        duration: if video.duration().is_finite() { video.duration() } else { 0.0 },
        muted: video.muted(),
        paused: video.paused(),
        volume: video.volume(),
    }
}

/// `m:ss`, or `h:mm:ss` once the video runs an hour.
fn format_time(seconds: f64, long: bool) -> String {
    let whole = seconds.max(0.0).floor() as u64;
    let (h, m, s) = (whole / 3600, whole / 60 % 60, whole % 60);
    if long { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

#[derive(Clone, Copy)]
struct Ctx {
    media: RwSignal<Media>,
    video: NodeRef<Video>,
}

impl Ctx {
    fn sync(&self) {
        if let Some(v) = self.video.get_untracked() {
            self.media.set(read(&v));
        }
    }

    fn toggle_paused(&self) {
        let Some(v) = self.video.get_untracked() else { return };
        if v.paused() || v.ended() {
            let _ = v.play();
        } else {
            let _ = v.pause();
        }
    }

    fn seek_to(&self, seconds: f64) {
        let Some(v) = self.video.get_untracked() else { return };
        if v.duration().is_finite() {
            v.set_current_time(seconds.clamp(0.0, v.duration()));
        }
    }

    fn seek_by(&self, seconds: f64) {
        let now = self.video.get_untracked().map_or(0.0, |v| v.current_time());
        self.seek_to(now + seconds);
    }

    fn set_volume(&self, volume: f64) {
        let Some(v) = self.video.get_untracked() else { return };
        v.set_volume(volume.clamp(0.0, 1.0));
        v.set_muted(v.volume() == 0.0);
    }

    fn toggle_muted(&self) {
        let Some(v) = self.video.get_untracked() else { return };
        v.set_muted(!v.muted());
        if !v.muted() && v.volume() == 0.0 {
            v.set_volume(0.5);
        }
    }

    fn toggle_captions(&self) {
        let Some(v) = self.video.get_untracked() else { return };
        let tracks = caption_tracks(&v);
        let on = tracks.iter().any(showing);
        for (i, t) in tracks.iter().enumerate() {
            let _ = Reflect::set(t, &"mode".into(), &(if !on && i == 0 { "showing" } else { "hidden" }).into());
        }
        self.sync();
    }
}

/// The player. With focus anywhere inside, Space and K play and pause, the
/// arrows seek 5 seconds and change the volume, J and L seek 10, M mutes,
/// C turns captions on and off, Home and End jump to the ends.
#[component]
pub fn VideoPlayer(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    let ctx = Ctx { media: RwSignal::new(INITIAL), video: NodeRef::new() };
    provide_context(ctx);
    let key = move |ev: ev::KeyboardEvent| {
        if ev.default_prevented() || ev.alt_key() || ev.ctrl_key() || ev.meta_key() {
            return;
        }
        let tag = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).map(|t| t.tag_name()).unwrap_or_default();
        // A focused button keeps Space, and a focused range keeps the arrows, Home and End.
        let range = tag == "INPUT";
        let own = range || tag == "BUTTON";
        let key = ev.key();
        let key = if key.chars().count() == 1 { key.to_lowercase() } else { key };
        let m = ctx.media.get_untracked();
        match key.as_str() {
            " " if !own => ctx.toggle_paused(),
            "k" => ctx.toggle_paused(),
            "ArrowLeft" if !range => ctx.seek_by(-5.0),
            "ArrowRight" if !range => ctx.seek_by(5.0),
            "j" => ctx.seek_by(-10.0),
            "l" => ctx.seek_by(10.0),
            "ArrowUp" if !range => ctx.set_volume(m.volume + 0.05),
            "ArrowDown" if !range => ctx.set_volume(m.volume - 0.05),
            "m" => ctx.toggle_muted(),
            "c" => ctx.toggle_captions(),
            "Home" if !range => ctx.seek_to(0.0),
            "End" if !range => ctx.seek_to(m.duration),
            _ => return,
        }
        ev.prevent_default();
    };
    view! {
        <div
            class=merge("group/video-player relative flex w-full flex-col overflow-hidden rounded-[14px] border bg-background text-foreground", &class)
            data-slot="video-player"
            data-state=move || if ctx.media.get().paused { "paused" } else { "playing" }
            on:keydown=key
        >
            {children()}
        </div>
    }
}

/// How much a video loads before it plays.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub enum VideoPreload {
    /// Waits for a press.
    None,
    /// Loads its length.
    #[default]
    Metadata,
    /// May load it all.
    Auto,
}

/// The `<video>`: give it `src` and `poster`, and `<track>` children for
/// captions. A click plays or pauses it. It plays inline on phones.
#[component]
pub fn VideoPlayerContent(
    #[prop(into)] src: String,
    #[prop(optional, into)] poster: Option<String>,
    #[prop(optional)] preload: VideoPreload,
    #[prop(optional)] r#loop: bool,
    #[prop(optional)] muted: bool,
    /// `anonymous` to load captions from another origin that allows it.
    #[prop(optional, into)]
    cross_origin: Option<String>,
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    Effect::new(move |_| {
        if let Some(v) = ctx.video.get() {
            let _ = v.set_attribute("playsinline", "");
            ctx.sync();
        }
    });
    let sync = move |_: web_sys::Event| ctx.sync();
    view! {
        <video
            node_ref=ctx.video
            class=merge("block aspect-video w-full bg-muted object-contain outline-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring", &class)
            crossorigin=cross_origin
            data-slot="video-player-content"
            loop=r#loop
            muted=muted
            poster=poster
            preload=match preload {
                VideoPreload::None => "none",
                VideoPreload::Metadata => "metadata",
                VideoPreload::Auto => "auto",
            }
            src=src
            tabindex="0"
            on:click=move |_| ctx.toggle_paused()
            on:durationchange=sync
            on:emptied=sync
            on:ended=sync
            on:loadedmetadata=sync
            on:pause=sync
            on:play=sync
            on:seeked=sync
            on:timeupdate=sync
            on:volumechange=sync
        >
            {children.map(|c| c())}
        </video>
    }
}

/// The row of controls, a group named Video controls. It stays left to
/// right in right-to-left text: media controls follow the tape.
#[component]
pub fn VideoPlayerControlBar(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div aria-label="Video controls" class=merge("flex min-w-0 items-center gap-0.5 border-t bg-background p-1.5", &class) data-slot="video-player-control-bar" dir="ltr" role="group">
            {children()}
        </div>
    }
}

fn glyph(d: &'static str, fill: bool) -> impl IntoView {
    view! { <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" class=if fill { "fill-current" } else { "" }><path d=d /></svg> }
}

/// Plays or pauses, named for what a press does now.
#[component]
pub fn VideoPlayerPlayButton(#[prop(default = Variant::Ghost)] variant: Variant) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let paused = move || ctx.media.get().paused;
    view! {
        <Button attr:aria-label=move || if paused() { "Play" } else { "Pause" } attr:data-slot="video-player-play-button" class="shrink-0" on:click=move |_| ctx.toggle_paused() size=Size::IconSm variant=variant>
            {move || if paused() {
                glyph("M5 5a2 2 0 0 1 3.008-1.728l11.997 6.998a2 2 0 0 1 .003 3.458l-12 7A2 2 0 0 1 5 19z", true).into_any()
            } else {
                glyph("M15 4h2a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1h-2a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM7 4h2a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z", true).into_any()
            }}
        </Button>
    }
}

/// Seeks back by `seek_offset` seconds.
#[component]
pub fn VideoPlayerSeekBackwardButton(#[prop(default = 10.0)] seek_offset: f64) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <Button attr:aria-label=format!("Back {seek_offset} seconds") class="shrink-0" on:click=move |_| ctx.seek_by(-seek_offset) size=Size::IconSm variant=Variant::Ghost>
            {glyph("M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8M3 3v5h5", false)}
        </Button>
    }
}

/// Seeks forward by `seek_offset` seconds.
#[component]
pub fn VideoPlayerSeekForwardButton(#[prop(default = 10.0)] seek_offset: f64) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    view! {
        <Button attr:aria-label=format!("Forward {seek_offset} seconds") class="shrink-0" on:click=move |_| ctx.seek_by(seek_offset) size=Size::IconSm variant=Variant::Ghost>
            {glyph("M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8M21 3v5h-5", false)}
        </Button>
    }
}

/// A track with its fill and thumb, under a transparent native range input
/// that takes the pointer and the keys.
fn range(class: String, slot: &'static str, fill: Signal<f64>, input: AnyView) -> impl IntoView {
    view! {
        <div
            class=merge("group/range relative flex h-7 min-w-0 items-center px-1.5 has-disabled:opacity-50", &class)
            data-slot=slot
            dir="ltr"
            style=move || format!("--video-player-range-fill:{}%", fill.get())
        >
            <span class="relative h-1 w-full rounded-full bg-input">
                <span class="absolute inset-y-0 start-0 w-(--video-player-range-fill) rounded-full bg-primary"></span>
                <span class="pointer-events-none absolute start-[calc(var(--video-player-range-fill)-0.375rem)] top-1/2 size-3 -translate-y-1/2 rounded-full border border-primary bg-background shadow-sm group-has-focus-visible/range:ring-[3px] group-has-focus-visible/range:ring-ring/50"></span>
            </span>
            {input}
        </div>
    }
}

const RANGE_INPUT: &str = "absolute inset-0 size-full cursor-pointer appearance-none opacity-0 disabled:cursor-default";

/// The seek bar, read out as 1:04 of 3:12.
#[component]
pub fn VideoPlayerTimeRange(#[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let m = move || ctx.media.get();
    let fill = Signal::derive(move || { let m = m(); if m.duration > 0.0 { m.current_time / m.duration * 100.0 } else { 0.0 } });
    let input = view! {
        <input
            aria-label="Seek"
            aria-valuetext=move || { let m = m(); let long = m.duration >= 3600.0; format!("{} of {}", format_time(m.current_time, long), format_time(m.duration, long)) }
            class=RANGE_INPUT
            disabled=move || m().duration == 0.0
            max=move || { let d = m().duration; if d == 0.0 { 1.0 } else { d } }
            min="0"
            on:input=move |ev| ctx.seek_to(event_target_value(&ev).parse().unwrap_or(0.0))
            prop:value=move || m().current_time
            step="any"
            type="range"
        />
    }
    .into_any();
    range(format!("flex-1 {class}"), "video-player-time-range", fill, input)
}

/// The time, counting up, or down with `remaining`, and the duration after it with `show_duration`.
#[component]
pub fn VideoPlayerTimeDisplay(#[prop(optional)] remaining: bool, #[prop(optional)] show_duration: bool, #[prop(optional, into)] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let label = move || {
        let m = ctx.media.get();
        let long = m.duration >= 3600.0;
        // Before the metadata loads, the length is unknown.
        let left = if m.duration > 0.0 { format!("-{}", format_time(m.duration - m.current_time, long)) } else { "--:--".into() };
        let time = if remaining { left } else { format_time(m.current_time, long) };
        let total = if m.duration > 0.0 { format_time(m.duration, long) } else { "--:--".into() };
        if show_duration { format!("{time} / {total}") } else { time }
    };
    view! { <span class=merge("shrink-0 px-1.5 text-xs font-medium tabular-nums text-muted-foreground", &class) data-slot="video-player-time-display" dir="ltr">{label}</span> }
}

/// Mutes or unmutes; its icon follows the volume.
#[component]
pub fn VideoPlayerMuteButton() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let silent = move || { let m = ctx.media.get(); m.muted || m.volume == 0.0 };
    view! {
        <Button attr:aria-label=move || if silent() { "Unmute" } else { "Mute" } attr:data-slot="video-player-mute-button" class="shrink-0" on:click=move |_| ctx.toggle_muted() size=Size::IconSm variant=Variant::Ghost>
            {move || {
                let d = if silent() {
                    "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM22 9L16 15M16 9L22 15"
                } else if ctx.media.get().volume < 0.5 {
                    "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM16 9a5 5 0 0 1 0 6"
                } else {
                    "M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298zM16 9a5 5 0 0 1 0 6M19.364 18.364a9 9 0 0 0 0-12.728"
                };
                glyph(d, false)
            }}
        </Button>
    }
}

/// The volume, read out as 40%.
#[component]
pub fn VideoPlayerVolumeRange(#[prop(into, default = "w-24".to_string())] class: String) -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let level = move || { let m = ctx.media.get(); if m.muted { 0.0 } else { m.volume } };
    let input = view! {
        <input
            aria-label="Volume"
            aria-valuetext=move || format!("{}%", (level() * 100.0).round())
            class=RANGE_INPUT
            max="1"
            min="0"
            on:input=move |ev| ctx.set_volume(event_target_value(&ev).parse().unwrap_or(0.0))
            prop:value=level
            step="0.05"
            type="range"
        />
    }
    .into_any();
    range(format!("shrink-0 {class}"), "video-player-volume-range", Signal::derive(move || level() * 100.0), input)
}

/// Turns the first captions or subtitles track on and off. It does nothing,
/// and says so, when the video has none.
#[component]
pub fn VideoPlayerCaptionsButton() -> impl IntoView {
    let ctx = expect_context::<Ctx>();
    let m = move || ctx.media.get();
    view! {
        <Button
            attr:aria-disabled=move || (!m().captioned).then_some("true")
            attr:aria-label="Captions"
            attr:aria-pressed=move || m().captions.to_string()
            attr:data-slot="video-player-captions-button"
            class="shrink-0"
            on:click=move |_| if m().captioned { ctx.toggle_captions() }
            size=Size::IconSm
            variant=Variant::Ghost
        >
            {move || if m().captions {
                glyph("M5 5h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2zM7 15h4M15 15h2M7 11h2M13 11h4", false).into_any()
            } else {
                glyph("M10.5 5H19a2 2 0 0 1 2 2v8.5M17 11h-.5M19 19H5a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2M2 2l20 20M7 11h4M7 15h2.5", false).into_any()
            }}
        </Button>
    }
}

#[cfg(test)]
mod tests {
    use super::format_time;

    #[test]
    fn times_read_like_a_clock() {
        assert_eq!(format_time(64.9, false), "1:04");
        assert_eq!(format_time(3725.0, true), "1:02:05");
        assert_eq!(format_time(-3.0, false), "0:00");
    }
}
