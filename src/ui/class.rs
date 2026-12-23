/// Tailwind utilities that set one property, keyed by their prefix. Longer
/// prefixes first, so `max-w-` isn't read as `w-`.
const GROUPS: &[&str] = &[
    "max-w-", "min-w-", "max-h-", "min-h-", "gap-x-", "gap-y-", "gap-", "px-", "py-", "ps-", "pe-", "pt-", "pb-",
    "pl-", "pr-", "p-", "mx-", "my-", "ms-", "me-", "mt-", "mb-", "ml-", "mr-", "m-", "size-", "w-", "h-", "rounded-", "bg-",
    "leading-", "aspect-", "basis-",
];

/// Display utilities, one group between them.
const DISPLAY: &[&str] = &["block", "inline", "inline-block", "flex", "inline-flex", "grid", "inline-grid", "contents", "hidden"];

/// The property group a class sets, with its variants: `sm:max-w-sm` and
/// `sm:max-w-md` share one, `max-w-sm` has another.
fn group(token: &str) -> Option<String> {
    let (variants, base) = token.rsplit_once(':').map_or(("", token), |(v, b)| (v, b));
    // `-ms-4` and `ms-1` set the same margin.
    let base = base.strip_prefix('-').unwrap_or(base);
    let name = if DISPLAY.contains(&base) {
        "display"
    } else if matches!(base, "text-start" | "text-end" | "text-left" | "text-right" | "text-center" | "text-justify") {
        "text-align"
    } else {
        GROUPS.iter().copied().find(|prefix| base.starts_with(prefix))?
    };
    Some(format!("{variants}:{name}"))
}

/// `base` then `extra`, dropping each base class that `extra` sets again,
/// so `w-fit` passed to a component replaces its own `w-full` instead of
/// fighting it. Only the groups above are merged, each within its variants.
// ponytail: a small subset of tailwind-merge. Add a group here when two
// classes of a new kind meet.
pub fn merge(base: &str, extra: &str) -> String {
    let taken: Vec<String> = extra.split_whitespace().filter_map(group).collect();
    base.split_whitespace()
        .filter(|token| group(token).is_none_or(|g| !taken.contains(&g)))
        .chain(extra.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::merge;

    #[test]
    fn extra_classes_replace_their_group() {
        assert_eq!(merge("grid w-full gap-2", "w-fit"), "grid gap-2 w-fit");
        assert_eq!(merge("flex w-full flex-col gap-6", "w-fit gap-3"), "flex flex-col w-fit gap-3");
        assert_eq!(merge("w-full", "max-w-sm"), "w-full max-w-sm");
        assert_eq!(merge("p-3", "sm:p-4"), "p-3 sm:p-4");
        assert_eq!(merge("w-full sm:max-w-sm", "sm:max-w-lg"), "w-full sm:max-w-lg");
        assert_eq!(merge("grid w-full gap-2", "flex w-fit flex-row"), "gap-2 flex w-fit flex-row");
        assert_eq!(merge("size-2.5 bg-foreground dark:bg-muted", "size-4 bg-amber-500"), "dark:bg-muted size-4 bg-amber-500");
        assert_eq!(merge("flex -ms-4", "-ms-1"), "flex -ms-1");
        assert_eq!(merge("basis-full ps-4", "basis-1/2 ps-1 lg:basis-1/3"), "basis-1/2 ps-1 lg:basis-1/3");
    }
}
