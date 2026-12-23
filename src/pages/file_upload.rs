use crate::site::Doc;
use crate::ui::field::*;
use crate::ui::file_upload::*;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "file-upload",
    group: "Inputs",
    title: "File Upload",
    icon: crate::icons::NAV_UPLOAD,
    summary: "A drop zone and browse button that collect files, check their type, size and count, and list them before upload.",
    intro: "A file upload is a drop zone and a browse button that collect files in the browser and list them, each with its own remove button. It sends nothing by itself: your code uploads the accepted files from `on_change`, or a form submits them through the hidden file input named by `name`, dropped files included. Reach for it for an avatar, a receipt or a batch of documents on a form.",
    file: "src/ui/file_upload.rs",
    source: include_str!("../ui/file_upload.rs"),
    depends: &["button"],
    extra_files: &[("src/ui/icon.rs", include_str!("../ui/icon.rs"))],
    crates: &["cargo add leptos --features csr", crate::site::FULL_WEB],
    usage: r#"use crate::ui::file_upload::FileUpload;

view! {
    <FileUpload
        accept="image/*,.pdf"
        max_files=5
        max_size=10.0 * 1024.0 * 1024.0
        description="PNG, JPG or PDF, up to 10 MB."
        button="Browse files"
        on_change=move |files: Vec<web_sys::File>| upload(files)
    />
}"#,
    a11y: "The drop zone takes dropped and pasted files. With no `button`, the zone itself is a button in the tab order that opens the file dialog on Enter or Space; with one, that button is the tab stop. The hidden file input is hidden from screen readers; give it an `id` and point a label at it so pressing the label opens the dialog. Each remove button is named after its file, such as Remove report.pdf. Files added, rejected or removed are announced through a polite live region.",
    keys: &[
        ("Enter / Space", "On the zone or the browse button, opens the file dialog."),
        ("Ctrl + V", "With the zone focused, adds pasted files."),
        ("Tab", "Moves to the browse button and each remove button."),
    ],
    demos: &[
        ("accepted_types", "Accepted file types", "`accept` is `image/png,image/jpeg`, so the dialog offers PNG and JPEG files, and a dropped file of any other type is rejected and never reaches the list. The helper line names the formats, because a rejected file disappears without a message unless you show `on_reject`'s reasons."),
        ("clear_trigger", "Clear trigger", "`clearable` adds a trash button in the top corner that empties the list, hidden while there is nothing to clear. `max_files` is 5 here, so a batch can build up."),
        ("custom_preview", "Custom preview", "Up to 8 images show as a four-column grid of thumbnails, each with a round remove button on its corner, through `preview` set to `FilePreview::Grid`. Build a photo picker on this."),
        ("custom_spacing", "Custom spacing", "`class` goes on the drop zone, so a padding class such as `p-4` replaces its inset."),
        ("directory_upload", "Directory upload", "`directory` opens a folder dialog and hands over every file inside. `max_files` counts those files, so it is 100 here."),
        ("dropzone", "Dropzone", "The dashed box is the whole control: an icon and a title, with no separate button, because a click on the box or Enter on it opens the file dialog."),
        ("media_capture", "Media capture", "`capture` set to `environment` asks a phone to open its back camera instead of the file picker, for a photo of a receipt or a document. Desktop browsers ignore it and show the usual dialog."),
        ("multiple_files", "Multiple files", "`max_files` set to 10 lets the dialog pick several files at once, and drops add to the list until it's full."),
        ("rejected_files", "Rejected files", "Images up to 1 MB only. `on_reject` hands over each refused file with its reason, and the demo lists them under the zone, so people know why a file didn't appear."),
        ("trigger", "Trigger", "`dropzone=false` leaves only the browse button and the list, for a compact row in a settings form."),
        ("with_field", "With field", "Inside a Field, with a label above and a hint below. The label points at the hidden input's `id`, so pressing it opens the dialog too."),
    ],
    demo_source: include_str!("file_upload.rs"),
    render,
    api: &[(
        "FileUpload",
        &[
            ("accept", "Option<String>", "None", "MIME types, wildcards and extensions, such as `image/*,.pdf`."),
            ("max_files", "usize", "1", "How many files it holds."),
            ("max_size", "Option<f64>", "None", "The largest file accepted, in bytes."),
            ("on_change", "Option<Callback<Vec<File>>>", "None", "Runs with every accepted file after each change."),
            ("on_reject", "Option<Callback<Vec<(String, String)>>>", "None", "Runs with each refused file's name and reason."),
            ("name", "Option<String>", "None", "Posts the files with a form."),
            ("directory", "bool", "false", "Pick a whole folder."),
            ("capture", "Option<String>", "None", "`environment` or `user` opens a phone's camera."),
            ("dropzone", "bool", "true", "Show the drop zone; off, only the browse button."),
            ("title", "String", "\"Upload files\"", "The zone's title."),
            ("description", "Option<String>", "None", "A helper line under the title."),
            ("button", "Option<String>", "None", "A labeled browse button; without it the zone is the button."),
            ("clearable", "bool", "false", "A button that removes every file."),
            ("preview", "FilePreview", "List", "`List` rows or a `Grid` of thumbnails."),
            ("id", "Option<String>", "None", "The hidden input's id, for a label."),
            ("disabled", "MaybeProp<bool>", "false", "No picking or dropping."),
            ("class", "String", "\"\"", "Extra classes for the drop zone."),
        ],
    )],
};

demos!(
    hero, accepted_types, clear_trigger, custom_preview, custom_spacing, directory_upload,
    dropzone, media_capture, multiple_files, rejected_files, trigger, with_field,
);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload
                max_files=5
                description="Drag and drop or click to browse. PNG, JPG, PDF up to 10MB."
                button="Browse files"
            />
        </div>
    }
}
// </hero>

// <accepted_types>
fn accepted_types() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload
                accept="image/png,image/jpeg"
                max_files=5
                title="Upload images"
                description="PNG and JPEG only."
                button="Browse images"
            />
        </div>
    }
}
// </accepted_types>

// <clear_trigger>
fn clear_trigger() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload max_files=5 clearable=true description="Up to 5 files." button="Browse files" />
        </div>
    }
}
// </clear_trigger>

// <custom_preview>
fn custom_preview() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload
                accept="image/*"
                max_files=8
                preview=FilePreview::Grid
                title="Add photos"
                description="Up to 8 images."
            />
        </div>
    }
}
// </custom_preview>

// <custom_spacing>
fn custom_spacing() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload class="p-4" description="A tighter zone." />
        </div>
    }
}
// </custom_spacing>

// <directory_upload>
fn directory_upload() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload directory=true max_files=100 dropzone=false button="Select folder" />
        </div>
    }
}
// </directory_upload>

// <dropzone>
fn dropzone() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload max_files=5 title="Drop files here or click to browse" />
        </div>
    }
}
// </dropzone>

// <media_capture>
fn media_capture() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload
                accept="image/*"
                capture="environment"
                title="Take a photo of the receipt"
                button="Open camera"
            />
        </div>
    }
}
// </media_capture>

// <multiple_files>
fn multiple_files() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload max_files=10 description="Up to 10 files." button="Browse files" />
        </div>
    }
}
// </multiple_files>

// <rejected_files>
fn rejected_files() -> impl IntoView {
    let (rejected, set_rejected) = signal(Vec::<(String, String)>::new());
    view! {
        <div class="grid w-full max-w-sm gap-3">
            <FileUpload
                accept="image/*"
                max_files=3
                max_size=1024.0 * 1024.0
                description="Images up to 1 MB, 3 at most."
                button="Browse images"
                on_reject=move |files| set_rejected.set(files)
            />
            <ul class="text-sm text-destructive">
                {move || {
                    rejected
                        .get()
                        .into_iter()
                        .map(|(name, reason)| view! { <li>{format!("{name}: {reason}")}</li> })
                        .collect_view()
                }}
            </ul>
        </div>
    }
}
// </rejected_files>

// <trigger>
fn trigger() -> impl IntoView {
    view! {
        <div class="w-full max-w-sm">
            <FileUpload dropzone=false max_files=3 button="Attach files" />
        </div>
    }
}
// </trigger>

// <with_field>
fn with_field() -> impl IntoView {
    view! {
        <Field class="max-w-sm">
            <FieldLabel html_for="file-upload-avatar">"Avatar"</FieldLabel>
            <FileUpload id="file-upload-avatar" accept="image/*" title="Upload a picture" />
            <FieldDescription>"A square image works best."</FieldDescription>
        </Field>
    }
}
// </with_field>
