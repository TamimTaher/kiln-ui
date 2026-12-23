use crate::site::Doc;
use crate::ui::button::Variant;
use crate::ui::video_player::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "video-player",
    group: "Media",
    title: "Video Player",
    icon: crate::icons::NAV_VIDEO_PLAYER,
    summary: "A native video under a control bar you build from parts: play, seek, time, captions and volume, with keyboard shortcuts.",
    intro: "Video Player puts a native video element above a control bar you build from parts, drawn with your theme's buttons and ranges. The browser still does the decoding, buffering and captions, and the player adds keyboard shortcuts on top. Reach for it for product demos and course videos, where the browser's own controls look out of place. A muted background loop needs no controls at all, only a plain video element set to autoplay and loop.",
    file: "src/ui/video_player.rs",
    source: include_str!("../ui/video_player.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::video_player::*;

view! {
    <VideoPlayer class="max-w-2xl">
        <VideoPlayerContent poster="/intro.webp" src="/intro.mp4" />
        <VideoPlayerControlBar>
            <VideoPlayerPlayButton />
            <VideoPlayerTimeRange />
            <VideoPlayerTimeDisplay show_duration=true />
            <VideoPlayerMuteButton />
            <VideoPlayerVolumeRange />
        </VideoPlayerControlBar>
    </VideoPlayer>
}"#,
    a11y: "The control bar is a group named Video controls. Each button is named for what a press does now (Play or Pause, Mute or Unmute, Back 10 seconds), and the captions button reports `aria-pressed` and is marked `aria-disabled` while the video has no captions track. The seek and volume bars are native range inputs that read out as 1:04 of 3:12 and 40%. The video takes focus too, and a click on it plays or pauses. The names are English strings in `src/ui/video_player.rs`, and captions and a transcript for the speech are yours to supply. The shortcuts work while focus is anywhere inside the player. Keys pressed with Ctrl, Alt or Cmd are left to the browser.",
    keys: &[
        ("Space", "Plays or pauses the video while the video itself has focus. On a focused button, Space presses that button instead, and on a focused range it leaves playback alone."),
        ("K", "Plays or pauses the video."),
        ("ArrowLeft", "Seeks back 5 seconds. On a focused range, moves that range instead."),
        ("ArrowRight", "Seeks forward 5 seconds. On a focused range, moves that range instead."),
        ("J", "Seeks back 10 seconds."),
        ("L", "Seeks forward 10 seconds."),
        ("ArrowUp", "Raises the volume by 5 percent. On a focused range, moves that range instead."),
        ("ArrowDown", "Lowers the volume by 5 percent. On a focused range, moves that range instead."),
        ("M", "Mutes or unmutes. Unmuting a video whose volume is at zero sets it to half."),
        ("C", "Turns the first captions or subtitles track on or off."),
        ("Home", "Goes to the start of the video. On a focused range, moves that range to its minimum."),
        ("End", "Goes to the end of the video. On a focused range, moves that range to its maximum."),
    ],
    demos: &[
        ("seek", "Seek", "Skip buttons on both sides of play jump 15 seconds, set with `seek_offset` (10 when you leave it out), and the clock counts down with `remaining`. The video starts two minutes in and loads nothing until it's played, so the clock reads --:-- and the skip buttons do nothing until then. Pick this for lectures and long walkthroughs where people jump around."),
        ("captions", "Captions", "A short clip from MDN with an English captions track marked default, so the words show from the start, and a captions button that turns them off and on again. The clip and its captions come from another origin, so the video sets `cross_origin` to anonymous and the server sends CORS headers. Use this layout for any video with speech in it."),
        ("overlay", "Overlay", "The control bar floats over the bottom of the picture on a translucent, blurred background, and shows only while the pointer is over the player, focus is inside it or the video is paused. The paused case reads `data-state` on VideoPlayer, which is playing or paused. Pick this when the video is the page's centerpiece and a bar below it would cost height."),
        ("minimal", "Minimal", "A square clip that starts muted and loops, with only a play button in the secondary variant and a seek bar. Each part works on its own inside VideoPlayer, so the bar holds only what this clip needs. Choose it for short product loops in a grid or a card, where captions and volume would be clutter."),
    ],
    demo_source: include_str!("video_player.rs"),
    render,
    api: &[
        ("VideoPlayer", &[("class", "String", "\"\"", "Extra classes, such as a width.")]),
        (
            "VideoPlayerContent",
            &[
                ("src", "String", "—", "The video's URL."),
                ("poster", "Option<String>", "None", "The image shown before it plays."),
                ("preload", "VideoPreload", "Metadata", "None waits for a press, Metadata loads its length, Auto may load it all."),
                ("loop", "bool", "false", "Plays it again from the start when it ends."),
                ("muted", "bool", "false", "Starts it without sound."),
                ("cross_origin", "Option<String>", "None", "anonymous to load captions from another origin."),
                ("children", "Option<Children>", "None", "`<track>` elements for captions."),
            ],
        ),
        ("VideoPlayerPlayButton", &[("variant", "Variant", "Ghost", "Any Button variant.")]),
        ("VideoPlayerSeekBackwardButton / VideoPlayerSeekForwardButton", &[("seek_offset", "f64", "10", "How far a press seeks, in seconds.")]),
        ("VideoPlayerTimeDisplay", &[("remaining", "bool", "false", "Counts down the time left."), ("show_duration", "bool", "false", "Shows the duration after the time.")]),
        ("VideoPlayerTimeRange, VideoPlayerVolumeRange, VideoPlayerControlBar", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, seek, captions, overlay, minimal);

const MUX: &str = "https://stream.mux.com/VZtzUzGRv02OhRnZCxcNg49OilvolTqdnFLEqBsTwaxU/high.mp4";

// <hero>
fn hero() -> impl IntoView {
    view! {
        <VideoPlayer class="max-w-2xl">
            <VideoPlayerContent poster="https://image.mux.com/VZtzUzGRv02OhRnZCxcNg49OilvolTqdnFLEqBsTwaxU/thumbnail.webp?time=60" preload=VideoPreload::None src=MUX />
            <VideoPlayerControlBar>
                <VideoPlayerPlayButton />
                <VideoPlayerTimeRange />
                <VideoPlayerTimeDisplay show_duration=true />
                <VideoPlayerMuteButton />
                <VideoPlayerVolumeRange />
            </VideoPlayerControlBar>
        </VideoPlayer>
    }
}
// </hero>

// <seek>
fn seek() -> impl IntoView {
    view! {
        <VideoPlayer class="max-w-2xl">
            <VideoPlayerContent poster="https://image.mux.com/VZtzUzGRv02OhRnZCxcNg49OilvolTqdnFLEqBsTwaxU/thumbnail.webp?time=120" preload=VideoPreload::None src=format!("{MUX}#t=120") />
            <VideoPlayerControlBar>
                <VideoPlayerSeekBackwardButton seek_offset=15.0 />
                <VideoPlayerPlayButton />
                <VideoPlayerSeekForwardButton seek_offset=15.0 />
                <VideoPlayerTimeRange />
                <VideoPlayerTimeDisplay remaining=true />
                <VideoPlayerMuteButton />
                <VideoPlayerVolumeRange class="w-20" />
            </VideoPlayerControlBar>
        </VideoPlayer>
    }
}
// </seek>

// <captions>
fn captions() -> impl IntoView {
    view! {
        <VideoPlayer class="max-w-lg">
            <VideoPlayerContent cross_origin="anonymous" preload=VideoPreload::Auto src="https://interactive-examples.mdn.mozilla.net/media/cc0-videos/friday.mp4">
                <track default kind="captions" label="English" src="https://interactive-examples.mdn.mozilla.net/media/examples/friday.vtt" />
            </VideoPlayerContent>
            <VideoPlayerControlBar>
                <VideoPlayerPlayButton />
                <VideoPlayerTimeRange />
                <VideoPlayerTimeDisplay show_duration=true />
                <VideoPlayerCaptionsButton />
                <VideoPlayerMuteButton />
            </VideoPlayerControlBar>
        </VideoPlayer>
    }
}
// </captions>

// <overlay>
fn overlay() -> impl IntoView {
    view! {
        <VideoPlayer class="max-w-2xl">
            <VideoPlayerContent poster="https://image.mux.com/VZtzUzGRv02OhRnZCxcNg49OilvolTqdnFLEqBsTwaxU/thumbnail.webp?time=200" preload=VideoPreload::None src=format!("{MUX}#t=200") />
            <VideoPlayerControlBar class="absolute inset-x-2 bottom-2 rounded-[10px] border bg-background/80 opacity-0 backdrop-blur-md transition-opacity duration-200 group-focus-within/video-player:opacity-100 group-hover/video-player:opacity-100 group-data-[state=paused]/video-player:opacity-100 motion-reduce:transition-none">
                <VideoPlayerPlayButton />
                <VideoPlayerTimeDisplay />
                <VideoPlayerTimeRange />
                <VideoPlayerMuteButton />
            </VideoPlayerControlBar>
        </VideoPlayer>
    }
}
// </overlay>

// <minimal>
fn minimal() -> impl IntoView {
    view! {
        <VideoPlayer class="max-w-sm rounded-[18px]">
            <VideoPlayerContent class="aspect-square object-cover" r#loop=true muted=true preload=VideoPreload::Auto src="https://interactive-examples.mdn.mozilla.net/media/cc0-videos/flower.mp4" />
            <VideoPlayerControlBar class="gap-2 px-2">
                <VideoPlayerPlayButton variant=Variant::Secondary />
                <VideoPlayerTimeRange />
            </VideoPlayerControlBar>
        </VideoPlayer>
    }
}
// </minimal>
