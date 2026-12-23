//! A label that is its own progress bar: its letters fill with color from
//! the start as far as the value has got, and the percentage beside it
//! counts in step. Both read one registered CSS property that moves on a
//! transition: the fill is a gradient clipped to the text, the number a
//! CSS counter. With reduced motion they jump to each new value.

use leptos::prelude::*;

const STYLE: &str = "@property --progress-text-value{syntax:'<integer>';inherits:true;initial-value:0}\
[data-slot=progress-text]{display:inline-flex;align-items:baseline;gap:.4em;counter-reset:progress-text var(--progress-text-value);transition:--progress-text-value var(--progress-text-duration,600ms) ease-out}\
[data-slot=progress-text-label]{background:linear-gradient(to right,var(--progress-text-fill,var(--foreground)) calc(var(--progress-text-value) * 1%),var(--progress-text-track,color-mix(in oklab,var(--foreground) 25%,transparent)) 0);-webkit-background-clip:text;background-clip:text;color:transparent}\
[data-slot=progress-text-label]:dir(rtl){background:linear-gradient(to left,var(--progress-text-fill,var(--foreground)) calc(var(--progress-text-value) * 1%),var(--progress-text-track,color-mix(in oklab,var(--foreground) 25%,transparent)) 0);-webkit-background-clip:text;background-clip:text}\
[data-slot=progress-text-number]{font-variant-numeric:tabular-nums}\
[data-slot=progress-text-number]::after{content:counter(progress-text) '%'}\
@media (prefers-reduced-motion:reduce){[data-slot=progress-text]{transition:none}}\
@media (forced-colors:active){[data-slot=progress-text-label]{background:none;color:CanvasText}}";

#[component]
pub fn ProgressText(
    /// The label that fills.
    #[prop(into)]
    text: String,
    /// How far along, from 0 to 100.
    #[prop(into)]
    value: Signal<f64>,
    /// Whether the percentage shows after the label.
    #[prop(default = true)]
    show_value: bool,
    /// The color of the part that's done. The theme's foreground by default.
    #[prop(optional, into)]
    fill_color: Option<String>,
    /// The color of the part still to do. The foreground at a quarter strength by default.
    #[prop(optional, into)]
    track_color: Option<String>,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let percent = move || value.get().clamp(0.0, 100.0).round() as u32;
    let colors = format!(
        "{}{}",
        fill_color.map(|c| format!(";--progress-text-fill:{c}")).unwrap_or_default(),
        track_color.map(|c| format!(";--progress-text-track:{c}")).unwrap_or_default(),
    );
    let label = text.clone();
    view! {
        <span
            aria-label=label
            aria-valuemax="100"
            aria-valuemin="0"
            aria-valuenow=move || percent().to_string()
            class=class
            data-slot="progress-text"
            role="progressbar"
            style=move || format!("--progress-text-value:{}{colors}", percent())
        >
            <style>{STYLE}</style>
            <span aria-hidden="true" data-slot="progress-text-label">{text}</span>
            {show_value.then(|| view! { <span aria-hidden="true" data-slot="progress-text-number"></span> })}
        </span>
    }
}
