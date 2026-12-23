use crate::site::Doc;
use crate::ui::aspect_ratio::AspectRatio;
use leptos::prelude::*;

pub const DOC: Doc = Doc {
    slug: "aspect-ratio",
    group: "Layout",
    title: "Aspect Ratio",
    icon: crate::icons::NAV_ASPECT_RATIO,
    summary: "A box that holds a set shape, 16:9 or square, at any width, so images, video and maps load without moving the page.",
    intro: "Aspect Ratio keeps a box at one shape, its width divided by its height, at whatever width the layout gives it. Put an image, a video or an embedded map inside, and the page holds the right height before the media arrives, so the text under it doesn't jump when it loads. It only shapes the box. To let people pick the crop of a photo themselves, use an Image Cropper.",
    file: "src/ui/aspect_ratio.rs",
    source: include_str!("../ui/aspect_ratio.rs"),
    depends: &[],
    extra_files: &[("src/ui/class.rs", include_str!("../ui/class.rs"))],
    crates: &["cargo add leptos --features csr"],
    usage: r#"use crate::ui::aspect_ratio::AspectRatio;

view! {
    <AspectRatio ratio={16.0 / 9.0}>
        <img src="..." alt="..." class="absolute inset-0 size-full object-cover" />
    </AspectRatio>
}"#,
    a11y: "",
    keys: &[],
    demos: &[
        ("square", "Square", "`ratio` is 1 and the frame is capped at `max-w-[12rem]`, so it shows a 12rem square, and `object-cover` crops the picture to fill it. A square suits avatars, album art and product tiles in a grid, where every cell should line up whatever shape the uploads are. Leaving `ratio` out gives the same square, since 1 is the default."),
        ("portrait", "Portrait", "`ratio` is 9 / 16 in a frame capped at `max-w-[10rem]`, so the box is 10rem wide and about 17.8rem tall, and the picture is cropped to that shape. Use portrait for stories, phone screenshots and posters, which a landscape frame would cut down to a band across the middle."),
        ("rtl", "RTL", "A 16:9 figure with localized alt text and caption in Arabic or Hebrew. The image keeps its aspect ratio and orientation."),
    ],
    demo_source: include_str!("aspect_ratio.rs"),
    render,
    api: &[("AspectRatio", &[("ratio", "f64", "1.0", "Width divided by height, such as `16.0 / 9.0`."), ("class", "String", "\"\"", "Extra classes, such as a width.")])],
};

demos!(hero, square, portrait, rtl);

// <hero>
fn hero() -> impl IntoView {
    view! {
        <AspectRatio class="w-full max-w-sm rounded-[10px] bg-muted" ratio={16.0 / 9.0}>
            <img
                alt="Gray gradient"
                class="absolute inset-0 size-full rounded-[10px] object-cover grayscale dark:brightness-20"
                height="900"
                width="1600"
                src="https://avatar.vercel.sh/shadcn1"
            />
        </AspectRatio>
    }
}
// </hero>

// <square>
fn square() -> impl IntoView {
    view! {
        <AspectRatio class="w-full max-w-[12rem] rounded-[10px] bg-muted" ratio=1.0>
            <img
                alt="Gray gradient"
                class="absolute inset-0 size-full rounded-[10px] object-cover grayscale dark:brightness-20"
                height="800"
                width="800"
                src="https://avatar.vercel.sh/shadcn1"
            />
        </AspectRatio>
    }
}
// </square>

// <portrait>
fn portrait() -> impl IntoView {
    view! {
        <AspectRatio class="w-full max-w-[10rem] rounded-[10px] bg-muted" ratio={9.0 / 16.0}>
            <img
                alt="Gray gradient"
                class="absolute inset-0 size-full rounded-[10px] object-cover grayscale dark:brightness-20"
                height="1600"
                width="900"
                src="https://avatar.vercel.sh/shadcn1"
            />
        </AspectRatio>
    }
}
// </portrait>

// <rtl>
fn rtl() -> impl IntoView {
    use crate::examples::rtl_locale::RtlLanguage;
    let lang = RtlLanguage::current();
    view! {
        <figure class="w-full max-w-sm" dir="rtl">
            <AspectRatio class="rounded-[10px] bg-muted" ratio={16.0 / 9.0}>
                <img
                    alt=lang.text("تدرج رمادي", "תמונה בגוני אפור")
                    class="absolute inset-0 size-full rounded-[10px] object-cover grayscale dark:brightness-20"
                    height="900"
                    width="1600"
                    src="https://avatar.vercel.sh/shadcn1"
                />
            </AspectRatio>
            <figcaption class="mt-2 text-center text-sm text-muted-foreground">{lang.text("صورة بنسبة 16:9", "תמונה ביחס 16:9")}</figcaption>
        </figure>
    }
}
// </rtl>
