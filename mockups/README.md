# Mockups

Design-team mockups live here, at the repo root. They are reference material,
not application assets.

## Why not `assets/views`?

`assets/views` is Tera's template directory. Tailwind also scans it through
`@source "../views"` in `assets/tailwind/input.css`. A mockup dropped there
would be scanned for classes and could be served as a page. `mockups/` is
neither scanned nor served.

## What to put here

- Exported images (PNG, JPG, PDF)
- Exported HTML prototypes
- A short intake note for each feature

Editable design sources (`*.fig`, `*.sketch`, `*.psd`, `*.ai`) and archives
(`*.zip`) are ignored by `.gitignore` because they are large and change often.
Commit the exported image or PDF and the intake note instead.

## Naming

Use `<feature>-<screen>-<state>.<ext>`, for example:

```text
shots-board-default.png
shots-board-empty.png
shots-board-error.png
```

## Intake note

Copy [`_intake-template.md`](_intake-template.md) to
`<feature>-<screen>.md` and fill it in before implementing. The note is where
the mockup's intent is recorded; the mockup itself is not a source of token
values.

## During implementation

1. Read [`DESIGN.md`](../DESIGN.md).
2. Inventory colors, type sizes, radii, shadows, icons, and controls.
3. Map colors by role to the existing tokens in
   [`assets/tailwind/input.css`](../assets/tailwind/input.css).
4. Rebuild the page from the canonical snippets in
   [`assets/views/design/kitchen_sink.html`](../assets/views/design/kitchen_sink.html).
5. Add any genuinely new repeated pattern to the kitchen sink first.
6. Run the checks:

   ```sh
   ./bin/build-css
   cargo test --test styling
   cargo test
   ./bin/test-e2e
   ```
