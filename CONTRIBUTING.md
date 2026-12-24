# Contributing to Kiln UI

Bug reports, fixes and new components are welcome. For a large change, open an
issue first so we can agree on the approach.

Report security problems privately. See [SECURITY.md](SECURITY.md).

## Set up

Follow [Run the showcase locally](README.md#run-the-showcase-locally).

## Make a change

- Put reusable code in `src/ui` and its documentation page in `src/pages`.
- List a new component's page in `DOCS` in `src/site.rs`.
- Include every file, crate and prerequisite in the page's installation steps.
- Put longer examples in `src/examples` and page sections in `src/blocks`.
- Use the design tokens in `tokens.css` rather than fixed colors.
- Check keyboard use, visible focus, reduced motion, and light and dark themes.

## Only add work you may share

Everything here is published for others to copy, so its source matters.

- Submit your own work, or work whose license allows redistribution and
  modification under terms compatible with Apache-2.0.
- Don't copy, port or closely recreate paid or restricted components, blocks,
  templates or designs. Rewriting one in Rust doesn't remove its license.
- If you adapt open source work, say so in the pull request. Link the source and
  its license, and add the required notice to
  [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
- Do the same for icons, fonts, images, video and data.
- If a tool or AI assistant helped, you're still responsible for checking where
  the result came from.

## Check your work

```sh
cargo test --locked
python scripts/check_installs.py your-component
trunk build --release --locked
```

Run `python scripts/check_installs.py` with no names if you changed a shared
module. The showcase is one large crate, and its test build can need more than
8 GB of memory, so run one check at a time.

## Open a pull request

Keep each pull request to one topic. Describe what changed, how you tested it,
and where any adapted work came from. Add a screenshot or short recording for
visual changes.

Unless you say otherwise, contributions you submit are licensed under
[Apache-2.0](LICENSE), as section 5 of the license describes.
