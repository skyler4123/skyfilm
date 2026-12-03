# Skyfilm design system: from mockup to markup

> A mockup is a picture of intent, not a source of values. Every color it shows
> is translated to a semantic token; every control is rebuilt from the canonical
> snippets. When the mockup's palette and the token palette disagree, the tokens
> win.

This is the policy for translating design-team mockups into Skyfilm's UI. The
tokens live in [`assets/tailwind/input.css`](assets/tailwind/input.css), the
canonical examples live at `/design`
([`assets/views/design/kitchen_sink.html`](assets/views/design/kitchen_sink.html)),
and the guard lives in [`tests/styling.rs`](tests/styling.rs).

## Contents

1. [The token map](#1-the-token-map--the-only-colors-allowed)
2. [The ten hard rules](#2-the-ten-hard-rules)
3. [Mockup to markup, in order](#3-mockup--markup-in-order)
4. [Canonical snippets](#4-canonical-snippets)
5. [Adding a token](#5-adding-a-token)
6. [What may stay raw](#6-what-may-stay-raw)
7. [Before you call a mockup done](#7-before-you-call-a-mockup-done)
8. [Anti-patterns](#8-anti-patterns)
9. [Skyfilm specifics](#9-skyfilm-specifics)

## 1. The token map — the only colors allowed

| Utility | Use it for |
|---|---|
| `bg-background` | Page background |
| `bg-card` | Panels, cards, sidebars, inputs, dropdowns, modals |
| `bg-muted` | Hover fills, table headers, chips, subdued blocks |
| `border-line` / `divide-line` | Every border and divider |
| `bg-overlay` | Modal scrim / image scrim |
| `text-foreground` | Primary text |
| `text-muted-foreground` | Labels, secondary text, placeholders, icons |
| `text-overlay-foreground` | Text on top of `bg-overlay` |
| `bg-foreground` + `text-background` | Inverse surface: tooltips, neutral toast, dark FAB |
| `bg-primary` / `text-primary` / `border-primary` / `ring-primary` | Brand: actions, links, focus, active |
| `text-primary-foreground` | Text on solid brand |
| `success` / `warning` / `danger` / `info` | Status: done, pending, failed, in-progress |
| `*-foreground` | Text on the matching solid status |

Rebranding is changing `--primary` and `--primary-foreground` in both `:root`
and `.dark`. Nothing else.

## 2. The ten hard rules

1. **No raw palette classes.** `bg-white`, `text-slate-500`,
   `border-slate-200`, `text-white`, `bg-blue-600` — all banned. They bypass the
   theme and break a rebrand.
2. **No `dark:` on a color.** The CSS variable switches itself. `dark:` is only
   for non-color concerns (`dark:hidden`, `dark:flex`, icon swap).
3. **Transparency via the opacity modifier.** `bg-primary/10`,
   `border-danger/30`, `text-muted-foreground/70`. Never add a second token for
   a lighter shade.
4. **Every logical group needs a border or a distinct background.** A card,
   section, dropdown, table, or title+value pair gets `border border-line` or
   `bg-card`/`bg-muted`. No invisible groups.
5. **`cursor-pointer` on every clickable element** — buttons, links, icons,
   checkboxes, selects.
6. **Mobile first.** Base styles for mobile, then `md:` / `lg:`. Never
   desktop-first.
7. **Classes on one line.** Long class strings stay on a single line; put each
   HTML attribute on its own line when there are many.
8. **One type system.** Inter for body, Plus Jakarta Sans for headings
   (`font-display`, already applied to `h1`–`h6`). Don't import the mockup's
   font.
9. **One accent color.** A mockup with three accent colors has one primary and
   two statuses. Map the rest to `success`/`warning`/`danger`/`info`.
10. **No arbitrary colors.** `bg-[#0f172a]`, `text-[rgb(...)]`,
    `border-[oklch(...)]` are banned. Arbitrary sizes (`w-[240px]`,
    `text-[10px]`) are allowed sparingly; arbitrary colors are not.

## 3. Mockup → markup, in order

1. **Intake.** Put the mockup in `/mockups` at the repo root, never under
   `assets/views` (Tailwind would scan it and Tera could serve it). Record the
   page's actor, one primary action, and its empty/loading/error states.
2. **Inventory.** List every color, type size, radius, shadow, icon, and
   control. Cluster duplicates.
3. **Map colors by role, not hex.**

   | Mockup | Skyfilm token |
   |---|---|
   | Page gray | `bg-background` |
   | White panel | `bg-card` |
   | Subtle fill | `bg-muted` |
   | Border | `border-line` |
   | Heading | `text-foreground` |
   | Label | `text-muted-foreground` |
   | CTA | `bg-primary text-primary-foreground` |
   | Delete | `danger` |
   | Success | `success` |
   | Info | `info` |

4. **Collapse the grays.** Six mockup grays become background, card, muted,
   line, foreground, muted-foreground. That is the point of the system.
5. **Pick a pattern.** Reuse a canonical snippet from `/design` (below). If the
   mockup introduces a genuinely new repeated pattern, add it to the kitchen
   sink first, then use it.
6. **Build semantic HTML first** (`main`, `section`, `table`, `label`), then
   utilities. Markup lives in Tera; avoid classes in Rust. If the page body is
   highly dynamic, follow [`SHELL_FIRST.md`](SHELL_FIRST.md): Tera owns the
   shell, JSON owns the page.
7. **Wire real data.** No hardcoded mockup numbers. Empty, loading, and error
   states are part of the page; keep the sign-in state for the future auth mode
   (`LocalUser` does not produce 401s today).
8. **Dark check.** If you need `dark:` for a color, a token is missing or a raw
   color slipped in. Fix the token, not the template.
9. **Responsive check at 360 / 768 / 1280.** Tables become cards or scroll;
   filters stack.
10. **Run the guard and add an e2e test** for the primary action and the empty
    state.

## 4. Canonical snippets

Copy these from `/design`; don't invent a second button, input, or card. Every
clickable gets `cursor-pointer`. Every keyboard-focusable control gets a visible
focus ring. Buttons use `focus-visible`; inputs and selects use `focus`.

### Primary button

```html
class="inline-flex items-center justify-center gap-2 px-4 py-2 bg-primary hover:bg-primary/90 text-primary-foreground rounded-lg font-medium text-sm cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
```

### Secondary button

```html
class="inline-flex items-center justify-center gap-2 px-4 py-2 bg-card border border-line text-foreground hover:bg-muted rounded-lg font-medium text-sm cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
```

### Danger / destructive

```html
class="inline-flex items-center justify-center gap-2 px-4 py-2 bg-danger/10 text-danger hover:bg-danger/20 border border-danger/20 rounded-lg font-medium text-sm cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger"
```

Disabled buttons add `disabled:opacity-50 disabled:cursor-not-allowed` and the
`disabled` attribute.

### Text link

```html
class="text-primary hover:text-primary/80 underline-offset-4 hover:underline cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
```

### Text input / textarea

```html
class="w-full px-3 py-2 border border-line rounded-lg bg-card text-sm text-foreground focus:ring-2 focus:ring-primary outline-none placeholder:text-muted-foreground"
```

Add `min-h-24` for a textarea. For an invalid field, swap `border-line` for
`border-danger`, use `focus:ring-danger`, and add `aria-invalid="true"` plus an
error message.

### Select

```html
class="pl-3 pr-10 py-2 text-sm border border-line rounded-lg bg-card text-foreground cursor-pointer focus:ring-2 focus:ring-primary outline-none"
```

### Field label

```html
class="text-sm font-medium text-foreground"
```

Dense metadata label: `text-[10px] font-bold text-muted-foreground uppercase`.

### Help and error text

```html
class="text-xs text-muted-foreground"
class="text-xs text-danger"
```

### Checkbox

```html
<label class="inline-flex items-center gap-2 text-sm text-foreground cursor-pointer">
  <input type="checkbox" class="size-4 accent-primary cursor-pointer">
  <span>Include shot</span>
</label>
```

### Card

```html
class="bg-card border border-line rounded-xl p-4"
```

### Stat card

```html
<div class="p-4 bg-card border border-line rounded-xl">
  <p class="text-[10px] uppercase text-muted-foreground">Label</p>
  <p class="text-2xl font-black text-foreground">Value</p>
</div>
```

### Status badge

```html
class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium bg-success/10 text-success border border-success/20"
```

Swap `success` for `warning` / `danger` / `info`. Neutral is
`bg-muted text-muted-foreground border border-line`. The dot is
`w-1.5 h-1.5 rounded-full bg-success`.

### Table

```html
<div class="overflow-x-auto border border-line rounded-xl bg-card">
  <table class="w-full border-collapse table-auto">
    <thead class="text-sm text-muted-foreground bg-muted border-b border-line">
      <tr><th class="py-4 px-6 font-medium whitespace-nowrap text-left">…</th></tr>
    </thead>
    <tbody class="divide-y divide-line">
      <tr class="hover:bg-muted transition-colors">
        <td class="py-4 px-6 text-sm text-foreground text-left">…</td>
      </tr>
    </tbody>
  </table>
</div>
```

At 360px, either scroll the table (the wrapper above) or render the same rows
as cards. Never shrink text to make a desktop table fit.

### Pagination footer

```html
<div class="flex flex-col gap-3 border-t border-line px-6 py-3 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between">
  <span>Total: 42 · Page 1 / 3</span>
  <div class="flex gap-2">
    <button type="button" disabled class="…secondary button… disabled:cursor-not-allowed disabled:opacity-50">Previous</button>
    <button type="button" class="…secondary button…">Next</button>
  </div>
</div>
```

The footer lives inside the table card. Disable the edge buttons instead of
hiding them.

### Empty state

```html
<div class="flex flex-col items-center justify-center py-8 text-center text-muted-foreground">
  <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-8 mb-1" aria-hidden="true">
    <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 13.5h3.86a2.25 2.25 0 0 1 2.012 1.244l.256.512a2.25 2.25 0 0 0 2.013 1.244h3.218a2.25 2.25 0 0 0 2.013-1.244l.256-.512a2.25 2.25 0 0 1 2.013-1.244h3.859m-19.5.338V18a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18v-4.162c0-.224-.034-.447-.1-.661L19.24 5.338a2.25 2.25 0 0 0-2.15-1.588H6.911a2.25 2.25 0 0 0-2.15 1.588L2.35 13.177a2.25 2.25 0 0 0-.1.661Z" />
  </svg>
  <p class="text-xs">No records yet</p>
</div>
```

Skyfilm uses inline Heroicons, so keep the element and classes; swap the SVG
path. No icon font.

### Sign-in required state

Use the empty-state layout with a primary action that links to the sign-in
page. This is what a Shell-First page renders when its protected JSON endpoint
returns 401. In the current local stage app routes use `LocalUser`, so this
state is dormant; keep it for the future auth mode.

```html
<div class="flex flex-col items-center justify-center rounded-xl border border-line bg-card px-6 py-12 text-center">
  <h2 class="text-lg font-bold text-foreground">Sign in to see projects</h2>
  <p class="mt-1 max-w-md text-sm text-muted-foreground">This page loads its records from a protected JSON endpoint.</p>
  <a href="/login?return_to=/projects" class="…primary button…">Sign in</a>
</div>
```

### Loading state

```html
<div class="space-y-3" role="status" aria-label="Loading">
  <div class="h-4 w-1/3 rounded bg-muted animate-pulse"></div>
  <div class="h-3 w-full rounded bg-muted animate-pulse"></div>
  <div class="h-3 w-5/6 rounded bg-muted animate-pulse"></div>
</div>
```

### Modal shell

```html
<dialog class="w-full max-w-lg rounded-xl border border-line bg-card p-0 text-foreground backdrop:bg-overlay">
  <div class="p-6 border-b border-line">…</div>
  <div class="p-6 space-y-4">…</div>
  <div class="p-6 border-t border-line flex justify-end gap-3">…</div>
</dialog>
```

Use a native `<dialog>` and `showModal()`; the backdrop is
`backdrop:bg-overlay`. A static shell uses
`bg-card border border-line rounded-xl`. Scrim: `bg-overlay`; text on the
scrim: `text-overlay-foreground`. The native dialog provides the focus trap.

### Inverse surface

```html
<div class="inline-flex items-center gap-2 rounded-lg bg-foreground px-3 py-2 text-sm text-background shadow-lg">
  …
</div>
```

### Icon

```html
<svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-5" aria-hidden="true">
  <path stroke-linecap="round" stroke-linejoin="round" d="…" />
</svg>
```

Use `currentColor` and `size-*`. Icon-only buttons still need an accessible
name via `aria-label` and the secondary-button classes.

Radius/scale convention: cards and modals `rounded-xl`, controls and badges
`rounded-lg` / `rounded-full`, shadows `shadow-sm` / `shadow-lg` (no
palette-colored shadows).

## 5. Adding a token

Only when a meaning is missing and it appears in 2+ places. Add it in three
places, then to the kitchen sink:

```css
:root        { --accent: oklch(…); }
.dark        { --accent: oklch(…); }
@theme inline { --color-accent: var(--accent); }
```

Never add a token that duplicates an existing one, and never add one per mockup
shade.

## 6. What may stay raw

- Third-party stylesheets and vendored CSS.
- Brand art (logo/icon SVG fills) — not class-based.
- Chart series: read the live variables
  (`getComputedStyle(document.documentElement).getPropertyValue("--primary")`),
  never a hardcoded hex.
- Data-driven colors (workflow steps): store the semantic class pair
  (`text-primary` + `bg-primary/10`) in the data, not a hex.
- Print styles may override tokens (for example, a printed call sheet resets
  paper to black and white).

Everything else is a violation.

## 7. Before you call a mockup done

- Mockup lives in `/mockups`, not `assets/views`
- Colors mapped to tokens; no new token unless the meaning was missing
- No raw palette, no arbitrary color, no `dark:` on a semantic color
- Uses the canonical snippets; no bespoke button/input/card
- Every group has `border border-line` or a distinct background
- `cursor-pointer` on every clickable
- Mobile-first; 360 / 768 / 1280 checked
- Empty, loading, and error states built
- Real data; no mockup numbers
- Light and dark checked without adding `dark:` colors
- Kitchen sink updated if a new pattern was introduced
- Guard passes, CSS builds, e2e passes

## 8. Anti-patterns

- Copying the mockup's `tailwind.config.js`, plugins, or custom CSS classes.
- Copying `bg-white` / `text-slate-500` / `border-slate-200` verbatim.
- Keeping the mockup's `dark:bg-slate-900` pairs.
- Keeping `bg-[#0f172a]` or `text-[rgb(...)]`.
- Six grays and three accent colors.
- Inline `style="color:#…"` — the guard catches literal forms, but review still
  matters because named colors and other escapes are invisible to it.
- Hardcoded mockup numbers presented as real data.
- Raw JSON, internal IDs, or storage keys in a user-facing form.
- A second button, input, or card because the mockup "looked slightly
  different."
- Invisible groups: a section with no border and no distinct background.
- Desktop-first responsive classes.
- Importing the mockup's font or icon font.

## 9. Skyfilm specifics

### Guard

[`tests/styling.rs`](tests/styling.rs) scans:

- `assets/views/**/*.html`
- `assets/static/javascript/**/*.js`
- `src/**/*.rs`

It reports raw palette classes, arbitrary colors, `dark:` color overrides, and
literal inline-style colors. It does not scan `assets/static/vendor/**`,
`assets/static/css/output.css`, `target/**`, or `mockups/**`.

### Verify

```sh
./bin/build-css
cargo test --test styling
cargo test
./bin/test-e2e
```

`./bin/test-e2e` is the browser suite; run `./bin/setup-e2e` once per checkout if
Chrome for Testing is not installed.

### Kitchen sink

The kitchen sink is [`assets/views/design/kitchen_sink.html`](assets/views/design/kitchen_sink.html)
at `/design`. It is a snippet catalog, not a CSS component file. New pages copy
from it; new patterns are added there first.

### Dark mode

Keep Skyfilm's dark mode as-is: the `skyfilm-theme` storage key, the pre-paint
script in `assets/views/layouts/application.html`, and the system fallback in
`darkmode_controller.js`. Do not unify it with another project's storage format.

### Fonts and icons

Inter is the body font; Plus Jakarta Sans is the display font and is applied to
`h1`–`h6` by `input.css`. Icons are inline Heroicons using `currentColor`; do
not add an icon font or import the mockup's icon set.
