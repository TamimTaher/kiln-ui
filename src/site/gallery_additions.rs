//! Shared example sources mounted in Kiln's existing galleries.

use super::gallery::{Example, Gallery};

pub(super) static SOURCES: &[Gallery] = &[
    crate::examples::assistant_indicators::GALLERY,
    crate::examples::cult_effects::GALLERY,
    crate::examples::cult_illustrations::GALLERY,
    crate::examples::cult_media::GALLERY,
    crate::examples::cult_motion::GALLERY,
    crate::examples::cult_reference_variants::GALLERY,
    crate::examples::cult_surfaces::GALLERY,
    crate::examples::cult_workflows::GALLERY,
    crate::examples::interactive_finishes::GALLERY,
    crate::examples::reveal_effects::GALLERY,
    crate::examples::voice_indicators::GALLERY,
];

const BY_GALLERY: &[(&str, &[&str])] = &[
    ("ai-elements", &[
        "cult-prompt-library",
        "cult-ai-instructions",
        "cult-agent-suggest-card-stack",
        "cult-ai-blob-warp",
        "cult-ai-orb-palettes",
        "prompt-composer-sending",
        "cult-prompt-library-copy",
        "thinking-orb-states",
        "ai-voice-glow",
        "ai-voice-ring",
        "image-generation-reveal",
    ]),
    ("avatar", &["cult-collab-avatar", "cult-collab-avatar-sizes", "bot-avatar-states"]),
    ("background-effects", &[
        "cult-bg-animated-fractal-grid",
        "cult-canvas-fractal-grid",
        "cult-bg-image-texture",
        "cult-texture-overlay",
        "cult-stripe-bg-guides",
        "cult-grid-beam",
        "cult-edge-blur",
        "cult-distorted-glass",
        "cult-fluted-glass",
        "cult-shader-lens-blur",
        "cult-dither-image",
        "cult-fractal-grid-playground",
        "cult-texture-opacity",
        "cult-grid-beam-presets",
        "cult-edge-blur-placement",
        "cult-fluted-glass-controls",
        "cult-lens-shape-presets",
        "cult-dither-image-playground",
        "distortion-wave-transition",
        "motion-entrance-presets",
        "auto-height-panel",
        "interactive-card-motion",
        "pointer-burst-effects",
        "spring-handle",
        "page-motion",
        "theme-wipe",
        "shine-sweep",
        "particle-celebration",
    ]),
    ("badge", &[
        "cult-halo-badge",
        "cult-neumorph-eyebrow",
        "cult-halo-badge-variants",
        "cult-neumorph-eyebrow-intents",
        "metal-finish-badges",
    ]),
    ("bubble", &["speech-bubble-cursor"]),
    ("button", &[
        "cult-halo-button",
        "cult-border-beam-button",
        "cult-bg-animate-button",
        "cult-cosmic-button",
        "cult-metal-button",
        "cult-neumorph-button",
        "cult-organic-button",
        "cult-texture-button",
        "cult-halo-button-surfaces",
        "cult-border-beam-button-styles",
        "cult-border-beam-button-motion",
        "cult-gradient-button-palettes",
        "cult-gradient-button-rounding",
        "cult-metal-button-styles",
        "cult-metal-button-motion",
        "cult-neumorph-button-intents",
        "cult-neumorph-button-states",
        "cult-organic-button-variants",
        "cult-texture-button-sizes",
        "cult-texture-button-variants",
    ]),
    ("button-group", &["cult-gradient-button-group", "cult-collab-toolbar", "cult-collab-toolbar-groups", "gooey-action-toolbar"]),
    ("card", &[
        "cult-halo-card",
        "cult-border-beam-card",
        "cult-texture-card",
        "cult-cutout-card",
        "cult-folded-card",
        "cult-minimal-card",
        "cult-organic-card",
        "cult-organic-card-small",
        "cult-shadow-card",
        "cult-shift-card",
        "cult-halo-card-layouts",
        "cult-border-beam-card-colors",
        "cult-texture-card-form",
        "cult-shadow-card-pixels",
    ]),
    ("carousel", &[
        "cult-feature-carousel",
        "cult-loading-carousel",
        "cult-logo-carousel",
        "cult-three-d-carousel",
        "cult-loading-carousel-wide",
        "cult-loading-carousel-gradient",
        "cult-loading-carousel-fast",
        "cult-loading-carousel-shuffled",
        "cult-loading-carousel-square",
    ]),
    ("code-block", &["install-command-tabs"]),
    ("collapsible", &[
        "cult-expandable",
        "cult-expandable-meeting",
        "cult-expandable-product",
        "cult-expandable-weather",
    ]),
    ("color-picker", &["theme-palette-editor"]),
    ("device-previews", &[
        "cult-apple-pro-display-xdr",
        "cult-apple-watch-ultra",
        "cult-apple-keyboard",
        "cult-mac-screen",
        "cult-mock-browser-window",
        "cult-terminal-animation",
        "phone-frame-previews",
        "cult-browser-window-styles",
        "cult-terminal-animation-tabs",
        "cult-wrist-display-compass",
    ]),
    ("dialog", &[
        "cult-expandable-screen",
        "cult-intro-disclosure",
        "cult-wizard-expandable",
        "cult-intro-disclosure-storage",
        "cult-wizard-expandable-validation",
        "cult-expandable-screen-waitlist",
    ]),
    ("drawer", &[
        "cult-family-drawer",
        "cult-family-drawer-minimal",
        "cult-family-drawer-composable",
        "cult-family-drawer-upload",
        "cult-family-drawer-confirmation",
    ]),
    ("dropdown-menu", &["cult-family-button", "cult-family-button-music"]),
    ("feature-sections", &[
        "cult-hero-color-panels",
        "cult-hero-dithering",
        "cult-hero-heatmap",
        "cult-hero-liquid-metal",
        "cult-hero-static-radial-gradient",
        "cult-marketing-feature-code",
        "cult-marketing-hero-analytics",
        "cult-feature-sticky-section",
    ]),
    ("field", &["cult-halo-field", "cult-halo-field-textarea"]),
    ("file-upload", &["cult-halo-dropzone"]),
    ("floating-panel", &["floating-panel-tools"]),
    ("globe-chart", &["globe-labeled-routes"]),
    ("illustrations", &[
        "motion-grid-frames",
        "cult-gateway-endpoint-illustration",
        "cult-gateway-route-illustration",
        "cult-gateway-svg-illustration",
        "cult-illustration-card-grid",
        "cult-illustration-cursor",
        "cult-illustration-comment-bubble",
        "cult-illustration-fluid-rendering",
        "cult-illustration-globe-vercel",
        "cult-illustration-graph",
        "cult-circuit-board",
        "cult-fluid-ai-workloads",
        "cult-security-checkpoint",
        "cult-merging-bubbles",
        "cult-svg-shapes",
        "cult-svg-shapes-animated",
        "cult-svg-bands",
        "cult-squiggle-arrow",
        "cult-file-icons",
        "cult-merging-bubbles-sizes",
    ]),
    ("input", &["cult-halo-input", "cult-border-beam-input", "cult-halo-input-states"]),
    ("input-group", &["cult-halo-search", "cult-border-beam-input-group"]),
    ("item", &["cult-sortable-list", "cult-sortable-list-workflow"]),
    ("line-chart", &["cult-analytics-chart", "cult-analytics-chart-metrics"]),
    ("message", &["cult-tweet-grid"]),
    ("onboarding", &["cult-onboarding", "cult-onboarding-personalization"]),
    ("polls-and-voting", &[
        "cult-choice-poll",
        "cult-feature-poll",
        "cult-feature-voting",
        "cult-vote-tally",
        "cult-poll-widget",
        "cult-choice-poll-submit",
        "cult-choice-poll-multiple",
        "cult-feature-poll-basic",
        "cult-feature-poll-results",
        "cult-vote-tally-standard",
    ]),
    ("popover", &[
        "cult-popover-form",
        "cult-morph-surface",
        "cult-toolbar-expandable",
        "popover-palette-actions",
        "cult-toolbar-expandable-deployment",
        "cult-toolbar-expandable-download",
        "cult-popover-form-newsletter",
        "cult-popover-form-theme",
        "cult-popover-form-contact",
        "cult-morph-surface-options",
    ]),
    ("progress", &["cult-halo-progress", "cult-dynamic-island", "cult-dynamic-island-sizes", "scroll-progress-motion"]),
    ("select", &["cult-halo-select", "cult-halo-select-states"]),
    ("sheet", &["cult-side-panel", "cult-side-panel-player"]),
    ("sonner", &[
        "cult-halo-notification",
        "cult-halo-toast",
        "cult-halo-notification-states",
        "cult-halo-toast-rims",
    ]),
    ("switch", &["cult-halo-switch", "cult-halo-switch-sizes"]),
    ("tabs", &[
        "cult-halo-tabs",
        "cult-direction-aware-tabs",
        "cult-tabs-illustration-vercel",
        "cult-halo-tabs-indicator",
    ]),
    ("text-effects", &[
        "cult-pixel-heading-character",
        "cult-pixel-heading-word",
        "cult-pixel-paragraph-words",
        "cult-pixel-paragraph-words-inverse",
        "cult-lightboard",
        "cult-text-gif",
        "gradient-heading-variants",
        "rolling-value-callbacks",
        "text-motion-presets",
        "typewriter-with-prefix",
        "cult-pixel-character-modes",
        "cult-pixel-word-modes",
        "cult-pixel-paragraph-editor",
        "cult-lightboard-sketchpad",
        "cult-lightboard-styles",
        "cult-text-gif-formatting",
        "rolling-number-spring",
    ]),
    ("timer", &["timer-display-variants", "timer-progress-stopwatch"]),
    ("toggle-group", &["cult-halo-segmented", "cult-halo-toggle-group", "cult-halo-toggle-group-indicator"]),
    ("video-player", &[
        "cult-bg-media",
        "cult-hover-video-player",
        "cult-youtube-video-player",
        "cult-bg-media-image",
        "cult-hover-video-controls",
        "cult-youtube-video-url",
    ]),
];

pub(super) fn slugs(gallery: &str) -> &'static [&'static str] {
    BY_GALLERY.iter().find(|(key, _)| *key == gallery).map_or(&[], |(_, examples)| *examples)
}

pub(super) fn find(slug: &str) -> Option<(Gallery, Example)> {
    SOURCES.iter().find_map(|&source| {
        source.examples.iter().find(|example| example.0 == slug).copied().map(|example| (source, example))
    })
}

pub(super) type SourceFile = (&'static str, &'static str);

pub(super) fn component_files(snippet: &str) -> &'static [SourceFile] {
    const ASSISTANTS: &[SourceFile] = &[("src/ui/assistant_indicators.rs", include_str!("../ui/assistant_indicators.rs"))];
    const EFFECTS: &[SourceFile] = &[
        ("src/ui/cult_effects.rs", include_str!("../ui/cult_effects.rs")),
        ("src/ui/cult_effects.css", include_str!("../ui/cult_effects.css")),
    ];
    const GLASS: &[SourceFile] = &[
        ("src/ui/glass_effects.rs", include_str!("../ui/glass_effects.rs")),
        ("src/ui/background_canvas.rs", include_str!("../ui/background_canvas.rs")),
        ("src/ui/class.rs", include_str!("../ui/class.rs")),
    ];
    const GOOEY: &[SourceFile] = &[
        ("src/ui/gooey_toolbar.rs", include_str!("../ui/gooey_toolbar.rs")),
        ("src/ui/gooey_toolbar.css", include_str!("../ui/gooey_toolbar.css")),
    ];
    const ILLUSTRATIONS: &[SourceFile] = &[
        ("src/ui/cult_illustrations.rs", include_str!("../ui/cult_illustrations.rs")),
        ("src/ui/cult_illustrations.css", include_str!("../ui/cult_illustrations.css")),
    ];
    const MEDIA: &[SourceFile] = &[
        ("src/ui/cult_media.rs", include_str!("../ui/cult_media.rs")),
        ("src/ui/cult_media.css", include_str!("../ui/cult_media.css")),
    ];
    const MOTION: &[SourceFile] = &[
        ("src/ui/cult_motion.rs", include_str!("../ui/cult_motion.rs")),
        ("src/ui/cult_motion.css", include_str!("../ui/cult_motion.css")),
    ];
    const REVEALS: &[SourceFile] = &[("src/ui/reveal_effects.rs", include_str!("../ui/reveal_effects.rs"))];
    const SURFACES: &[SourceFile] = &[
        ("src/ui/cult_surfaces.rs", include_str!("../ui/cult_surfaces.rs")),
        ("src/ui/cult_surfaces.css", include_str!("../ui/cult_surfaces.css")),
    ];
    const WORKFLOWS: &[SourceFile] = &[
        ("src/ui/cult_workflows.rs", include_str!("../ui/cult_workflows.rs")),
        ("src/ui/select.rs", include_str!("../ui/select.rs")),
        ("src/ui/select.css", include_str!("../ui/select.css")),
    ];
    const VOICE: &[SourceFile] = &[
        ("src/ui/voice_indicators.rs", include_str!("../ui/voice_indicators.rs")),
        ("src/ui/voice_indicators.css", include_str!("../ui/voice_indicators.css")),
    ];
    [
        ("assistant_indicators", ASSISTANTS), ("glass_effects", GLASS), ("gooey_toolbar", GOOEY),
        ("cult_effects", EFFECTS), ("cult_illustrations", ILLUSTRATIONS), ("cult_media", MEDIA),
        ("cult_motion", MOTION), ("cult_surfaces", SURFACES), ("cult_workflows", WORKFLOWS),
        ("reveal_effects", REVEALS), ("voice_indicators", VOICE),
    ].into_iter().find_map(|(module, files)| {
        let import = format!("use crate::ui::{module}::");
        snippet.lines().any(|line| line.starts_with(&import)).then_some(files)
    }).unwrap_or_default()
}

#[cfg(test)]
pub(super) fn destinations() -> impl Iterator<Item = &'static str> {
    BY_GALLERY.iter().map(|&(gallery, _)| gallery)
}
