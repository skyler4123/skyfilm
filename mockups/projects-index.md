# Projects index

Source: “Projects Index — Skyfilm” Stitch export supplied with the Projects
page task.

## Intent

Give the local director a visual overview of every project before opening it:
cover, status, logline, format, scene/shot progress, and last edit. The mockup
is a studio rail plus a responsive card grid with status tabs, search, and sort.

## Actor and primary action

- Actor: the local creator/director.
- Primary action: **New Project**.
- Secondary action per card: **Edit** (the existing project dialog).

## States

- Loading: three card skeletons in the shell.
- No projects: dashed empty state with a create CTA.
- No matches: dashed empty state with **Clear filters**.
- Error: the Shell-First error panel with retry.
- Sign in required: retained for the future auth mode; `LocalUser` never
  produces a 401 in the current local stage.

## Decisions

- The app keeps its existing semantic tokens (indigo primary, slate surfaces).
  The mockup's sky/teal palette, fonts, and Tailwind config are reference-only.
- The status tabs use the backend vocabulary: **All Projects**, **Draft**,
  **Active**, **Archived**. The mockup's Pre-Production/In-Production/Wrapped
  labels are not stored or shown.
- Cover images are styled placeholders: a muted gradient, film icon, and faint
  project initial. No external hotlinks and no new image binary.
- Assets and Settings are present in the studio rail as disabled “Soon” items.
- Delete lives inside the edit dialog so the cards keep the mockup's single
  Edit action. The existing confirmation dialog remains.
- The Sign out button is removed for now; `/logout` and the auth code remain for
  the future auth path.
