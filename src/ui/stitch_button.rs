//! A Button with a line of stitches sewn just inside its edge, like a
//! label on denim. On hover and keyboard focus the stitches run around
//! the edge. The thread is an SVG rectangle with a dashed stroke, and
//! running is a keyframe animation that slides the dashes by one stitch,
//! over and over. With reduced motion the stitches stay put.

use super::button::{Button, Size, Variant};
use leptos::prelude::*;

/// One stitch and its gap are 7 units long: sliding by that much loops without a jump.
const STYLE: &str = "@keyframes stitch-button{to{stroke-dashoffset:-7}}";

#[component]
pub fn StitchButton(
    /// The thread's color, any CSS color. The label's color by default.
    #[prop(optional, into)]
    stitch_color: Option<String>,
    #[prop(optional)] variant: Variant,
    #[prop(optional)] size: Size,
    /// Fully rounded ends, the stitches too.
    #[prop(optional)]
    pill: bool,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <Button attr:style=stitch_color.map(|c| format!("--stitch-button-color:{c}")) class=class disabled=disabled pill=pill size=size variant=variant>
            <style>{STYLE}</style>
            // 3px inside the edge on every side.
            <svg
                aria-hidden="true"
                class="pointer-events-none absolute inset-[3px] size-[calc(100%-6px)] overflow-visible"
                data-slot="stitch-button-thread"
                fill="none"
            >
                <rect
                    class="group-hover/button:animate-[stitch-button_500ms_linear_infinite] group-focus-visible/button:animate-[stitch-button_500ms_linear_infinite] motion-reduce:animate-none"
                    height="100%"
                    // A corner radius past half the height rounds the ends fully.
                    rx=if pill { "999" } else { "5" }
                    stroke="var(--stitch-button-color,currentColor)"
                    stroke-dasharray="4 3"
                    stroke-linecap="round"
                    stroke-opacity="0.75"
                    stroke-width="1"
                    width="100%"
                />
            </svg>
            {children()}
        </Button>
    }
}
