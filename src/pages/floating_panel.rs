use crate::icons::*;
use crate::site::Doc;
use crate::ui::button::{Button, Size, Variant};
use crate::ui::field::*;
use crate::ui::floating_panel::*;
use crate::ui::icon::Icon;
use crate::ui::number_input::NumberInput;
use crate::ui::select::Select;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "floating-panel",
    group: "Overlays",
    title: "Floating Panel",
    icon: crate::icons::NAV_FLOATING_PANEL,
    summary: "A window people can drag, resize, minimize and maximize while the page under it stays usable.",
    intro: "A floating panel is a small window over the page that people drag by its header, resize from any edge or corner, and minimize or maximize from its title bar. The page under it keeps working, which suits an inspector, a font or color palette, or notes kept open beside the work. When a task should stop everything else until it's done, use a Dialog instead.",
    file: "src/ui/floating_panel.rs",
    source: include_str!("../ui/floating_panel.rs"),
    depends: &["button"],
    extra_files: &[
        ("src/ui/icon.rs", include_str!("../ui/icon.rs")),
    ],
    crates: &["cargo add leptos --features csr", crate::site::UI_WEB],
    usage: r#"use crate::ui::floating_panel::*;

view! {
    <FloatingPanel default_size=(360.0, 240.0)>
        <FloatingPanelTrigger>"Open"</FloatingPanelTrigger>
        <FloatingPanelContent>
            <FloatingPanelHeader>
                <FloatingPanelTitle>"Settings"</FloatingPanelTitle>
                <FloatingPanelControl>
                    <FloatingPanelMinimize />
                    <FloatingPanelMaximize />
                    <FloatingPanelRestore />
                    <FloatingPanelClose label="Close"><Icon d=X /></FloatingPanelClose>
                </FloatingPanelControl>
            </FloatingPanelHeader>
            <FloatingPanelBody>"…"</FloatingPanelBody>
        </FloatingPanelContent>
    </FloatingPanel>
}"#,
    a11y: "The panel is a `role=\"dialog\"` named by FloatingPanelTitle. Opening it moves focus to the panel itself, and closing it hands focus back to the trigger. It isn't modal, so focus isn't trapped and the rest of the page keeps working. Dragging and resizing need a pointer, but the arrow keys move the panel while it has focus. The minimize, maximize and restore buttons come with labels, and the close button reads Close Window unless you give it a label of your own.",
    keys: &[
        ("Tab", "Moves focus to the next focusable element. Focus isn't trapped inside the panel."),
        ("Shift + Tab", "Moves focus to the previous focusable element."),
        ("Enter / Space", "On the trigger, opens or closes the panel. On a header button, minimizes, maximizes, restores or closes it."),
        ("Arrow keys", "When the panel itself has focus, move it by one pixel, or ten with Shift."),
        ("Esc", "Closes the panel when `close_on_escape` is set on FloatingPanel. During a drag or a resize, puts the panel back as it was when it started."),
    ],
    demos: &[
        ("controlled_position", "Controlled position", "The panel's position lives in a signal, filled when the panel opens and again as you drag the header. The body prints x and y, and four arrow buttons inside the panel move it 20 pixels at a time. Control the position when something else on the page moves the panel, or when you save where people left it."),
        ("controlled_size", "Controlled size", "`size` lives in a signal, starting at 360 by 200, and dragging an edge writes the new size back. Shrink and Grow at the top of the panel change it by 50 by 40, and the readout follows. `min_size` stops a drag at 240 by 160 but doesn't clamp a size you set, so the Shrink handler clamps to the same floor."),
        ("custom_spacing", "Custom spacing", "The font settings panel from the top of the page, with its padding changed in one place. FloatingPanelContent sets `--space`, which the header, body and footer all read, and this one uses `--spacing(3)` on a phone and `--spacing(6)` from the sm breakpoint up. Change that variable instead of padding each part, so the three keep the same inset."),
        ("inside_container", "Inside a container", "A layers panel for a page editor that stays inside the dashed canvas around it. `allow_overflow` is false and `boundary` is the canvas element, so the panel opens centered in it, a drag stops at its edges, and Maximize fills the canvas rather than the window. Reach for it when a tool belongs to one region of the page."),
    ],
    demo_source: include_str!("floating_panel.rs"),
    render,
    api: &[
        (
            "FloatingPanel",
            &[
                ("open", "Option<RwSignal<bool>>", "None", "Whether it is open, when you keep that."),
                ("position", "Option<RwSignal<Option<(f64, f64)>>>", "None", "Its top left corner, when you keep that; `None` opens it centered."),
                ("size", "Option<RwSignal<(f64, f64)>>", "None", "Its width and height, when you keep that."),
                ("default_size", "(f64, f64)", "(320, 240)", "The size it opens at when you don't keep it."),
                ("min_size", "(f64, f64)", "(160, 80)", "The smallest a drag on an edge makes it."),
                ("resizable", "bool", "true", "Edges resize it, and it can be minimized and maximized."),
                ("draggable", "bool", "true", "The header moves it."),
                ("close_on_escape", "bool", "false", "Escape closes it."),
                ("allow_overflow", "bool", "true", "Off, a drag stops at the edges of its bounds."),
                ("boundary", "Option<NodeRef<Div>>", "None", "The element it stays in and fills when maximized, instead of the window."),
            ],
        ),
        ("FloatingPanelTrigger", &[("variant", "Variant", "Outline", "The button's look."), ("class", "String", "\"\"", "Extra classes.")]),
        ("FloatingPanelContent", &[("class", "String", "\"\"", "Extra classes; `[--space:--spacing(6)]` sets the padding of every part.")]),
        (
            "FloatingPanelClose",
            &[
                ("label", "String", "\"Close Window\"", "Its name for screen readers."),
                ("variant", "Variant", "Default", "The button's look."),
                ("size", "Size", "IconXs", "The button's size."),
            ],
        ),
        ("FloatingPanelHeader / Title / Control / Body / Footer", &[("class", "String", "\"\"", "Extra classes.")]),
    ],
};

demos!(hero, controlled_position, controlled_size, custom_spacing, inside_container);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <FloatingPanel default_size=(360.0, 300.0)>
            <FloatingPanelTrigger>"Open"</FloatingPanelTrigger>
            <FloatingPanelContent>
                <FloatingPanelHeader>
                    <Icon d=SETTINGS_2 />
                    <FloatingPanelTitle>"Settings"</FloatingPanelTitle>
                    <FloatingPanelControl>
                        <FloatingPanelMinimize />
                        <FloatingPanelMaximize />
                        <FloatingPanelRestore />
                        <FloatingPanelClose label="Close"><Icon d=X /></FloatingPanelClose>
                    </FloatingPanelControl>
                </FloatingPanelHeader>
                <FloatingPanelBody>
                    <Field>
                        <FieldLabel html_for="floating-panel-font">"Font family"</FieldLabel>
                        <Select label="Font family" id="floating-panel-font" class="w-full">
                            {["Inter", "Roboto", "Helvetica", "Geist"].map(|font| view! { <option value=font>{font}</option> })}
                        </Select>
                    </Field>
                    <Field>
                        <FieldLabel html_for="floating-panel-size">"Font size"</FieldLabel>
                        <NumberInput id="floating-panel-size" default_value=16.0 />
                    </Field>
                </FloatingPanelBody>
                <FloatingPanelFooter>
                    <Button variant=Variant::Outline>"Save"</Button>
                </FloatingPanelFooter>
            </FloatingPanelContent>
        </FloatingPanel>
    }
}
// </hero>

// <controlled_position>
fn controlled_position() -> impl IntoView {
    let position = RwSignal::new(None::<(f64, f64)>);
    let nudge = move |dx: f64, dy: f64| position.update(|p| *p = p.map(|(x, y)| (x + dx, y + dy)));
    let shown = move |pick: fn((f64, f64)) -> f64| position.get().map_or("—".to_string(), |p| pick(p).round().to_string());
    view! {
        <FloatingPanel position=position>
            <FloatingPanelTrigger>"Open"</FloatingPanelTrigger>
            <FloatingPanelContent>
                <FloatingPanelHeader>
                    <Icon d=SETTINGS_2 />
                    <FloatingPanelTitle>"Settings"</FloatingPanelTitle>
                    <FloatingPanelControl>
                        <FloatingPanelMinimize />
                        <FloatingPanelMaximize />
                        <FloatingPanelRestore />
                        <FloatingPanelClose label="Close" size=Size::IconSm><Icon d=X /></FloatingPanelClose>
                    </FloatingPanelControl>
                </FloatingPanelHeader>
                <FloatingPanelBody class="text-center text-sm text-muted-foreground">
                    <p>{move || format!("Position: ({}, {}).", shown(|p| p.0), shown(|p| p.1))}</p>
                    <p>"Use the buttons to move the panel."</p>
                    <div class="flex flex-col items-center gap-1">
                        <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Move up" on:click=move |_| nudge(0.0, -20.0)>
                            <Icon d=CHEVRON_UP />
                        </Button>
                        <div class="flex gap-1">
                            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Move left" on:click=move |_| nudge(-20.0, 0.0)>
                                <Icon d=CHEVRON_LEFT />
                            </Button>
                            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Move down" on:click=move |_| nudge(0.0, 20.0)>
                                <Icon d=CHEVRON_DOWN />
                            </Button>
                            <Button variant=Variant::Outline size=Size::Icon attr:aria-label="Move right" on:click=move |_| nudge(20.0, 0.0)>
                                <Icon d=CHEVRON_RIGHT />
                            </Button>
                        </div>
                    </div>
                </FloatingPanelBody>
            </FloatingPanelContent>
        </FloatingPanel>
    }
}
// </controlled_position>

// <controlled_size>
fn controlled_size() -> impl IntoView {
    let size = RwSignal::new((360.0, 200.0));
    // Shrink clamps to the same floor as `min_size`.
    let resize = move |by: f64| size.update(|s| *s = ((s.0 + 50.0 * by).max(240.0), (s.1 + 40.0 * by).max(160.0)));
    view! {
        <FloatingPanel size=size min_size=(240.0, 160.0)>
            <FloatingPanelTrigger>"Open"</FloatingPanelTrigger>
            <FloatingPanelContent>
                <FloatingPanelHeader>
                    <FloatingPanelTitle>"Resizable panel"</FloatingPanelTitle>
                    <FloatingPanelControl>
                        <FloatingPanelClose label="Close"><Icon d=X /></FloatingPanelClose>
                    </FloatingPanelControl>
                </FloatingPanelHeader>
                <FloatingPanelBody class="text-sm">
                    <div class="flex gap-2">
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| resize(-1.0)>"Shrink"</Button>
                        <Button variant=Variant::Outline size=Size::Sm on:click=move |_| resize(1.0)>"Grow"</Button>
                    </div>
                    <p class="text-muted-foreground">
                        {move || {
                            let (w, h) = size.get();
                            format!("Size: {} × {}", w.round(), h.round())
                        }}
                    </p>
                </FloatingPanelBody>
            </FloatingPanelContent>
        </FloatingPanel>
    }
}
// </controlled_size>

// <custom_spacing>
fn custom_spacing() -> impl IntoView {
    view! {
        <FloatingPanel default_size=(360.0, 300.0)>
            <FloatingPanelTrigger>"Open"</FloatingPanelTrigger>
            <FloatingPanelContent class="[--space:--spacing(3)]! sm:[--space:--spacing(6)]!">
                <FloatingPanelHeader>
                    <Icon d=SETTINGS_2 />
                    <FloatingPanelTitle>"Settings"</FloatingPanelTitle>
                    <FloatingPanelControl>
                        <FloatingPanelMinimize />
                        <FloatingPanelMaximize />
                        <FloatingPanelRestore />
                        <FloatingPanelClose label="Close"><Icon d=X /></FloatingPanelClose>
                    </FloatingPanelControl>
                </FloatingPanelHeader>
                <FloatingPanelBody>
                    <Field>
                        <FieldLabel html_for="floating-panel-spacing-font">"Font family"</FieldLabel>
                        <Select label="Font family" id="floating-panel-spacing-font" class="w-full">
                            {["Inter", "Roboto", "Helvetica", "Geist"].map(|font| view! { <option value=font>{font}</option> })}
                        </Select>
                    </Field>
                    <Field>
                        <FieldLabel html_for="floating-panel-spacing-size">"Font size"</FieldLabel>
                        <NumberInput id="floating-panel-spacing-size" default_value=16.0 />
                    </Field>
                </FloatingPanelBody>
                <FloatingPanelFooter>
                    <Button variant=Variant::Outline>"Save"</Button>
                </FloatingPanelFooter>
            </FloatingPanelContent>
        </FloatingPanel>
    }
}
// </custom_spacing>

// <inside_container>
fn inside_container() -> impl IntoView {
    let canvas = NodeRef::<leptos::html::Div>::new();
    view! {
        <div node_ref=canvas class="flex h-80 w-full max-w-xl items-start justify-center rounded-[10px] border border-dashed border-border p-4">
            <FloatingPanel allow_overflow=false default_size=(240.0, 200.0) boundary=canvas>
                <FloatingPanelTrigger>"Open layers"</FloatingPanelTrigger>
                <FloatingPanelContent>
                    <FloatingPanelHeader>
                        <Icon d=LAYERS />
                        <FloatingPanelTitle>"Layers"</FloatingPanelTitle>
                        <FloatingPanelControl>
                            <FloatingPanelMinimize />
                            <FloatingPanelMaximize />
                            <FloatingPanelRestore />
                            <FloatingPanelClose label="Close"><Icon d=X /></FloatingPanelClose>
                        </FloatingPanelControl>
                    </FloatingPanelHeader>
                    <FloatingPanelBody>
                        <ul class="flex flex-col gap-2 text-sm">
                            {["Header", "Hero image", "Pricing table", "Footer"].map(|layer| view! { <li>{layer}</li> })}
                        </ul>
                    </FloatingPanelBody>
                </FloatingPanelContent>
            </FloatingPanel>
        </div>
    }
}
// </inside_container>
