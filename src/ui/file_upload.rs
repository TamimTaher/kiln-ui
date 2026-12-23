use super::button::{Button, Size, Variant};
use super::icon::Icon;
use leptos::html::Input;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

const UPLOAD: &str = "M12 15V4M7.5 8.5L12 4l4.5 4.5M4 15v4a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-4";
const FILE: &str = "M14 3H7a1 1 0 0 0-1 1v16a1 1 0 0 0 1 1h10a1 1 0 0 0 1-1V7zM14 3v4h4";
const X: &str = "M6 6l12 12M18 6L6 18";
const TRASH: &str = "M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13M10 11v6M14 11v6";

/// How accepted files are shown.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum FilePreview {
    /// One row per file: icon, name, size and a remove button.
    #[default]
    List,
    /// A grid of image thumbnails with a remove button on each corner.
    Grid,
}

/// A file the picker accepted, with a preview URL for images.
#[derive(Clone)]
struct Picked {
    file: web_sys::File,
    preview: Option<String>,
}

/// "2.4 MB", "830 KB", "12 B".
fn readable_size(bytes: f64) -> String {
    if bytes >= 1024.0 * 1024.0 {
        format!("{:.1} MB", bytes / 1024.0 / 1024.0)
    } else if bytes >= 1024.0 {
        format!("{:.0} KB", bytes / 1024.0)
    } else {
        format!("{bytes} B")
    }
}

/// Whether a file matches an `accept` list such as `image/*,.pdf`.
fn accepted(accept: &str, name: &str, mime: &str) -> bool {
    let name = name.to_ascii_lowercase();
    accept.split(',').map(str::trim).filter(|rule| !rule.is_empty()).any(|rule| {
        let rule = rule.to_ascii_lowercase();
        if rule.starts_with('.') {
            name.ends_with(&rule)
        } else if let Some(kind) = rule.strip_suffix("/*") {
            mime.starts_with(&format!("{kind}/"))
        } else {
            mime == rule
        }
    })
}

/// A drop zone and browse button that collect files, check their type, size
/// and count, and list them. It uploads nothing itself: read the accepted
/// files from `on_change`, or let a form submit them through `name`.
#[component]
pub fn FileUpload(
    /// Accepted types: MIME types, wildcards and extensions, such as
    /// `"image/png,image/jpeg"` or `"image/*,.pdf"`. Anything when left out.
    #[prop(optional, into)]
    accept: Option<String>,
    /// How many files it holds.
    #[prop(default = 1)]
    max_files: usize,
    /// The largest file accepted, in bytes.
    #[prop(optional)]
    max_size: Option<f64>,
    /// Runs with every accepted file after each change.
    #[prop(optional, into)]
    on_change: Option<Callback<Vec<web_sys::File>>>,
    /// Runs with each refused file's name and the reason.
    #[prop(optional, into)]
    on_reject: Option<Callback<Vec<(String, String)>>>,
    /// Posts the files with a form under this name.
    #[prop(optional, into)]
    name: Option<String>,
    /// Pick a whole folder instead of files.
    #[prop(optional)]
    directory: bool,
    /// Ask a phone to open its camera: `"environment"` (back) or `"user"`.
    #[prop(optional, into)]
    capture: Option<String>,
    /// Show the dashed drop zone. Off, only the browse button shows.
    #[prop(default = true)]
    dropzone: bool,
    #[prop(into, default = "Upload files".to_string())]
    title: String,
    #[prop(optional, into)] description: Option<String>,
    /// A labeled browse button in the zone. Without one, the zone itself is
    /// the button.
    #[prop(optional, into)]
    button: Option<String>,
    /// A button that removes every file, shown while there are any.
    #[prop(optional)]
    clearable: bool,
    #[prop(optional)] preview: FilePreview,
    /// The hidden input's id, so a `<label for>` opens the picker.
    #[prop(optional, into)]
    id: Option<String>,
    #[prop(optional, into)] disabled: MaybeProp<bool>,
    /// Extra classes for the drop zone, such as padding.
    #[prop(optional, into)]
    class: String,
) -> impl IntoView {
    let files = RwSignal::new(Vec::<Picked>::new());
    let dragging = RwSignal::new(0i32);
    let announcement = RwSignal::new(String::new());
    let input = NodeRef::<Input>::new();
    let disabled = move || disabled.get().unwrap_or(false);
    let accept_rule = StoredValue::new(accept.clone());

    // Attributes the view macro doesn't know.
    Effect::new(move |_| {
        if let Some(element) = input.get() {
            if directory {
                let _ = element.set_attribute("webkitdirectory", "");
            }
            if let Some(capture) = &capture {
                let _ = element.set_attribute("capture", capture);
            }
        }
    });

    // Copies the list into the hidden input, so a form posts dropped files too.
    let sync_input = move || {
        let Some(element) = input.get_untracked() else { return };
        let Ok(transfer) = web_sys::DataTransfer::new() else { return };
        files.with_untracked(|files| {
            for picked in files {
                let _ = transfer.items().add_with_file(&picked.file);
            }
        });
        element.set_files(transfer.files().as_ref());
    };
    let changed = move |message: String| {
        sync_input();
        announcement.set(message);
        if let Some(on_change) = on_change {
            on_change.run(files.with_untracked(|files| files.iter().map(|p| p.file.clone()).collect()));
        }
    };
    let add = move |list: web_sys::FileList| {
        let mut rejected = Vec::new();
        let mut added = Vec::new();
        for index in 0..list.length() {
            let Some(file) = list.get(index) else { continue };
            let (file_name, mime) = (file.name(), file.type_());
            let repeat = files.with_untracked(|files| {
                files.iter().any(|p| p.file.name() == file_name && p.file.size() == file.size())
            });
            let reason = if repeat {
                None
            } else if accept_rule.with_value(|rule| rule.as_deref().is_some_and(|rule| !accepted(rule, &file_name, &mime))) {
                Some("file type not accepted")
            } else if max_size.is_some_and(|max| file.size() > max) {
                Some("file too large")
            } else if files.with_untracked(Vec::len) >= max_files {
                Some("too many files")
            } else {
                None
            };
            if let Some(reason) = reason {
                rejected.push((file_name, reason.to_string()));
                continue;
            }
            if repeat {
                continue;
            }
            let preview = mime
                .starts_with("image/")
                .then(|| web_sys::Url::create_object_url_with_blob(&file).ok())
                .flatten();
            added.push(file_name);
            files.update(|files| files.push(Picked { file, preview }));
        }
        if !rejected.is_empty() {
            if let Some(on_reject) = on_reject {
                on_reject.run(rejected.clone());
            }
        }
        let mut message = Vec::new();
        if !added.is_empty() {
            message.push(format!("Added {}", added.join(", ")));
        }
        if !rejected.is_empty() {
            message.push(format!("Rejected {}", rejected.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", ")));
        }
        changed(message.join(". "));
    };
    let release = |picked: &Picked| {
        if let Some(url) = &picked.preview {
            let _ = web_sys::Url::revoke_object_url(url);
        }
    };
    let remove = move |index: usize| {
        let mut gone = None;
        files.update(|files| {
            if index < files.len() {
                gone = Some(files.remove(index));
            }
        });
        if let Some(picked) = gone {
            release(&picked);
            changed(format!("Removed {}", picked.file.name()));
        }
    };
    let clear = move |_| {
        files.with_untracked(|files| files.iter().for_each(release));
        files.set(Vec::new());
        changed("Removed all files".to_string());
    };
    on_cleanup(move || {
        let _ = files.try_with_untracked(|files| files.iter().for_each(release));
    });

    let open_picker = move || {
        if !disabled() {
            if let Some(element) = input.get_untracked() {
                element.click();
            }
        }
    };
    let on_drop = move |ev: leptos::ev::DragEvent| {
        ev.prevent_default();
        dragging.set(0);
        if disabled() {
            return;
        }
        if let Some(list) = ev.data_transfer().and_then(|transfer| transfer.files()) {
            add(list);
        }
    };
    let on_paste = move |ev: leptos::ev::ClipboardEvent| {
        if let Some(list) = ev.clipboard_data().and_then(|data| data.files()) {
            if list.length() > 0 {
                ev.prevent_default();
                add(list);
            }
        }
    };
    let zone_is_button = button.is_none();
    let multiple = max_files > 1 || directory;

    let list = move || {
        let rows = files.get().into_iter().enumerate();
        match preview {
            FilePreview::List => rows
                .map(|(index, picked)| {
                    let file_name = picked.file.name();
                    view! {
                        <li class="flex items-center gap-3 rounded-control border border-border p-2 dark:border-input">
                            {match picked.preview.clone() {
                                Some(url) => view! { <img src=url alt="" class="size-9 shrink-0 rounded-md object-cover" /> }.into_any(),
                                None => view! {
                                    <span class="grid size-9 shrink-0 place-items-center rounded-md bg-muted text-muted-foreground [&_svg]:size-4">
                                        <Icon d=FILE />
                                    </span>
                                }
                                    .into_any(),
                            }}
                            <div class="min-w-0 flex-1">
                                <p class="truncate text-sm font-medium">{file_name.clone()}</p>
                                <p class="text-xs text-muted-foreground">{readable_size(picked.file.size())}</p>
                            </div>
                            <Button
                                variant=Variant::Ghost
                                size=Size::IconSm
                                attr:aria-label=format!("Remove {file_name}")
                                on:click=move |_| remove(index)
                            >
                                <Icon d=X />
                            </Button>
                        </li>
                    }
                })
                .collect_view()
                .into_any(),
            FilePreview::Grid => rows
                .map(|(index, picked)| {
                    let file_name = picked.file.name();
                    view! {
                        <li class="relative aspect-square">
                            <img
                                src=picked.preview.clone().unwrap_or_default()
                                alt=file_name.clone()
                                class="size-full rounded-lg border border-border object-cover"
                            />
                            <button
                                type="button"
                                aria-label=format!("Remove {file_name}")
                                class="absolute -end-1.5 -top-1.5 grid size-5 cursor-pointer place-items-center rounded-full border border-border bg-background text-muted-foreground shadow-xs hover:text-foreground [&_svg]:size-3"
                                on:click=move |_| remove(index)
                            >
                                <Icon d=X />
                            </button>
                        </li>
                    }
                })
                .collect_view()
                .into_any(),
        }
    };

    let browse = button.clone().map(|label| {
        view! {
            <Button
                variant=Variant::Outline
                size=Size::Sm
                disabled=Signal::derive(disabled)
                on:click=move |ev: leptos::ev::MouseEvent| {
                    ev.stop_propagation();
                    open_picker();
                }
            >
                <Icon d=UPLOAD />
                {label}
            </Button>
        }
    });

    view! {
        <div data-slot="file-upload" class="flex w-full flex-col gap-3">
            <input
                node_ref=input
                id=id
                r#type="file"
                class="sr-only"
                tabindex="-1"
                aria-hidden="true"
                name=name
                accept=accept
                multiple=multiple
                disabled=disabled
                on:change=move |ev| {
                    if let Some(list) = ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                        .and_then(|element| element.files())
                    {
                        // Copy first: syncing replaces the input's own list.
                        let copy = web_sys::DataTransfer::new().ok().map(|transfer| {
                            for index in 0..list.length() {
                                if let Some(file) = list.get(index) {
                                    let _ = transfer.items().add_with_file(&file);
                                }
                            }
                            transfer.files()
                        });
                        if let Some(copy) = copy.flatten() {
                            add(copy);
                        }
                    }
                }
            />
            {if dropzone {
                view! {
                    <div
                        data-slot="file-upload-dropzone"
                        role=zone_is_button.then_some("button")
                        tabindex=move || (zone_is_button && !disabled()).then_some("0")
                        aria-disabled=move || disabled().then_some("true")
                        class=move || {
                            format!(
                                "relative flex flex-col items-center justify-center gap-2 rounded-xl border-2 border-dashed px-6 py-8 text-center outline-none transition-colors focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 {} {} {class}",
                                if dragging.get() > 0 { "border-primary/60 bg-primary/5" } else { "border-input" },
                                if disabled() { "cursor-not-allowed opacity-50" } else if zone_is_button { "cursor-pointer hover:bg-muted/40" } else { "" },
                            )
                        }
                        on:click=move |_| {
                            if zone_is_button {
                                open_picker();
                            }
                        }
                        on:keydown=move |ev| {
                            if zone_is_button && matches!(ev.key().as_str(), "Enter" | " ") {
                                ev.prevent_default();
                                open_picker();
                            }
                        }
                        // A counter, because entering a child element fires
                        // `dragleave` on the parent.
                        on:dragenter=move |ev| {
                            ev.prevent_default();
                            dragging.update(|n| *n += 1);
                        }
                        on:dragleave=move |_| dragging.update(|n| *n = (*n - 1).max(0))
                        on:dragover=|ev| ev.prevent_default()
                        on:drop=on_drop
                        on:paste=on_paste
                    >
                        <span class="grid size-10 place-items-center rounded-full border border-border bg-muted text-muted-foreground [&_svg]:size-5">
                            <Icon d=UPLOAD />
                        </span>
                        <p class="text-sm font-medium">{title.clone()}</p>
                        {description.clone().map(|text| view! { <p class="text-xs text-muted-foreground">{text}</p> })}
                        {browse}
                        <Show when=move || clearable && !files.with(Vec::is_empty)>
                            <div class="absolute end-2 top-2">
                                <Button
                                    variant=Variant::Ghost
                                    size=Size::IconSm
                                    attr:aria-label="Remove all files"
                                    on:click=move |ev: leptos::ev::MouseEvent| {
                                        ev.stop_propagation();
                                        clear(ev);
                                    }
                                >
                                    <Icon d=TRASH />
                                </Button>
                            </div>
                        </Show>
                    </div>
                }
                    .into_any()
            } else {
                view! { <div class="flex">{browse}</div> }.into_any()
            }}
            <ul
                data-slot="file-upload-list"
                class=match preview {
                    FilePreview::List => "flex flex-col gap-2 empty:hidden",
                    FilePreview::Grid => "grid grid-cols-4 gap-3 empty:hidden",
                }
            >
                {list}
            </ul>
            <span class="sr-only" aria-live="polite">
                {move || announcement.get()}
            </span>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_rules() {
        assert!(accepted("image/png,image/jpeg", "a.png", "image/png"));
        assert!(!accepted("image/png,image/jpeg", "a.gif", "image/gif"));
        assert!(accepted("image/*", "a.webp", "image/webp"));
        assert!(accepted(".pdf", "Report.PDF", "application/pdf"));
        assert!(!accepted("image/*,.pdf", "a.txt", "text/plain"));
        assert_eq!(readable_size(2.5 * 1024.0 * 1024.0), "2.5 MB");
        assert_eq!(readable_size(830.0 * 1024.0), "830 KB");
    }
}
