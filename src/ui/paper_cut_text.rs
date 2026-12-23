//! Letters cut from a stack of colored paper. Each sheet under the top one
//! is a hard-edged text shadow in its color, offset by its place in the
//! stack times one length; a last soft shadow sets the stack on the page.
//! That length is a registered CSS property, so a transition can grow it
//! on hover and fan the sheets apart. With reduced motion it doesn't.

use leptos::prelude::*;

const STYLE: &str = "@property --paper-cut-text-depth{syntax:'<length>';inherits:true;initial-value:0px}\
[data-slot=paper-cut-text]{display:inline-block;color:var(--paper-cut-text-front,var(--background));--paper-cut-text-depth:var(--paper-cut-text-rest);text-shadow:var(--paper-cut-text-sheets);transition:--paper-cut-text-depth 350ms cubic-bezier(.3,1.4,.5,1);padding:0 .15em .2em 0}\
[data-slot=paper-cut-text]:hover{--paper-cut-text-depth:calc(var(--paper-cut-text-rest) * 2)}\
@media (prefers-reduced-motion:reduce){[data-slot=paper-cut-text]{transition:none}[data-slot=paper-cut-text]:hover{--paper-cut-text-depth:var(--paper-cut-text-rest)}}\
@media (forced-colors:active){[data-slot=paper-cut-text]{color:CanvasText;text-shadow:none}}";

const WARM: [&str; 4] = ["oklch(0.88 0.09 70)", "oklch(0.76 0.14 50)", "oklch(0.62 0.17 30)", "oklch(0.46 0.14 20)"];

/// The text-shadow that draws the stack: one hard shadow per sheet, each a
/// step further down and across, then a soft one under the last.
pub fn sheets(colors: &[&str]) -> String {
    let step = |sheet: usize| format!("calc(var(--paper-cut-text-depth) * {}) calc(var(--paper-cut-text-depth) * {sheet})", format!("{:.1}", sheet as f64 * 0.6));
    let mut shadows: Vec<String> = colors.iter().enumerate().map(|(index, color)| format!("{} 0 {color}", step(index + 1))).collect();
    shadows.push(format!("{} .12em rgb(0 0 0 / .35)", step(colors.len() + 1)));
    shadows.join(",")
}

#[component]
pub fn PaperCutText(
    /// The text.
    #[prop(into)]
    text: String,
    /// The sheets under the top one, nearest first; any CSS colors. Four warm tones by default.
    #[prop(optional)]
    colors: Vec<&'static str>,
    /// The top sheet's color. The theme's background by default.
    #[prop(optional, into)]
    front: Option<String>,
    /// How far each sheet slips from the one above, in ems.
    #[prop(default = 0.03)]
    depth: f64,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let colors = if colors.is_empty() { WARM.to_vec() } else { colors };
    let vars = format!(
        "--paper-cut-text-rest:{depth}em;--paper-cut-text-sheets:{}{}",
        sheets(&colors),
        front.map(|c| format!(";--paper-cut-text-front:{c}")).unwrap_or_default(),
    );
    view! {
        <span class=class data-slot="paper-cut-text" style=vars>
            <style>{STYLE}</style>
            {text}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::sheets;

    #[test]
    fn each_sheet_is_a_step_further() {
        let shadow = sheets(&["red", "blue"]);
        let layers: Vec<&str> = shadow.split(',').collect();
        assert_eq!(layers.len(), 3);
        assert_eq!(layers[0], "calc(var(--paper-cut-text-depth) * 0.6) calc(var(--paper-cut-text-depth) * 1) 0 red");
        assert!(layers[1].ends_with("* 2) 0 blue"));
        assert!(layers[2].contains("* 3) .12em"));
    }
}
