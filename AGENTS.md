# Agent guide for this Loco app

This is a [Loco](https://loco.rs) app — **Rails for Rust**. When you are unsure
how something should work here, the answer is almost always "the way Rails does
it." Where Loco diverges, it is because Rust forced it.

## What this app is

Skyfilm is a screenplay-to-production management and AI video workflow app. It
connects a written script, reusable creative assets, camera and prompt
direction, shot iterations, and rendered outputs — organized the way a film
director runs a project. It is **not** a video editor: final cuts are assembled
in external non-linear editing software. Build for a single local creator first;
teams, multiple render engines, and billing are long-term concerns, not current
requirements.

## Read this first

A complete Loco skill ships with this app at **`.claude/skills/loco/`**, matched
to the exact `loco-rs` version in `Cargo.toml`:

| File | What it gives you |
|---|---|
| `.claude/skills/loco/SKILL.md` | start here — the router, `AppContext`, project layout, CLI |
| `.claude/skills/loco/doctrine.md` | what good Loco code looks like; read before writing any |
| `.claude/skills/loco/api-index.md` | every public `loco_rs` symbol, generated from rustdoc — **check here before guessing an API name** |
| `.claude/skills/loco/recipes/` | how to add a model, endpoint, worker, task, mailer, middleware, auth, tests |

The same skill is also copied to **`.agents/skills/loco/`**, where Zed, Cursor and
other Agent Skills clients look for it; the two copies are identical.

If your tool supports Agent Skills, it will load `SKILL.md` automatically. If
not, read it directly — it is a normal markdown file.

## The three rules that prevent most mistakes

1. **Generate, then edit.** `cargo loco generate <thing>` writes the file *and*
   the wiring. Rust has no autoloading; hand-wiring is how "the handler exists
   but 404s" happens.
2. **Use the batteries.** This app already has an ORM, queue, scheduler, task
   runner, storage, cache, and test harness. Adding a crate for something Loco
   already does is the most common mistake.
3. **Fat model, slim controller.** Domain logic on the model; handlers parse,
   call a model method, and render.

## Stage: pre-release, local single-user

Skyfilm has not been released. There is no installed base and no data to
preserve across a release. Do not write backfills, compatibility shims, or
dual-write migrations. Change the schema, delete the local SQLite file, and
migrate from scratch. Migrations still define the schema and still run
automatically.

The app is permanently a local, single-operator application. There are no
`users`, `organizations`, `organization_memberships`, accounts, JWTs, cookies,
sessions, login pages, or auth routes, and there is no future auth seam. Do not
reintroduce them. Projects, folders, files, integrations, render configs, and
metering rows are global to the one operator.

- App data routes are unauthenticated by design.
- Integrations are app-global: one row per `provider_key`.
- `/` redirects to `/projects`; there is no sign-in gate.

## Project constraints

Skyfilm is local-first and single-user. SQLite is the only database; do not
add `db-postgres`, a Postgres service, or a Postgres `DATABASE_URL`. There is
no Redis: caching is in-process (`cache_inmem`) and workers run in the Loco
process.

The frontend is native import maps plus Stimulus — no Node.js, no Ruby, no
bundler, and no Turbo. Third-party JavaScript is committed under
`assets/static/vendor/` and tracked in `config/importmap.lock.json`. App
controllers live in `assets/static/javascript/controllers/` and lazy-load by
naming convention. App imports use the import map: `lib/...` and
`controllers/...` with the `.js` extension; `./sibling.js` is allowed only
within the same directory. Read `docs/IMPORTMAP.md` before changing imports.
Add libraries with `./bin/importmap pin ...`; do not add a package manager.

## Media storage

Every project owns exactly one root `Folder`, created by the project model, and
each `File` row represents one stored blob (image, audio, or video). Files go
through `ctx.storage` — Loco's Active Storage equivalent — never `std::fs`.
Deleting a project removes its stored blobs. The creative library
(`characters`, `locations`, `images`, `audio_tracks`) stores `*_file_id`
references into `files`; it never stores a path. Read
`docs/MEDIA_FILES.md` before changing the schema, routes, or storage config.

Library media lives under `Files/Library/{Characters,Locations,Images,Audio}/`.
Rendered media lives in the shot version's folder:
`Files/Shots/{shot.code}/v{version_number}/`. The shot version owns that folder
(`folders.shot_version_id`), and `shot_version_outputs.file_id` links each
output to its stored `File`. Rendering goes through the adapter layer in
`src/render/`; read `docs/RENDER_ADAPTERS.md` before adding a renderer or
changing the render worker.

## Library and workflows

The creative library is four dedicated tables — `characters`, `locations`,
`images`, and `audio_tracks` — not a generic assets table. Scene pools
(`scene_version_*`) select library records with aliases and overrides. Shot
versions pin one scene version and own one `shot_version_workflows` row. Read
`docs/WORKFLOW_SYNC.md` before changing prompt resolution, pool membership,
workflow sync, or the render handoff.

Prompt compilation lives in `src/render/workflow_compiler.rs`; it must stay
pure and unit-tested. API-format workflow JSON is the execution source of truth;
UI-format JSON is layout only. Never auto-convert UI JSON to API JSON, and never
store a file path in a library table.

## Integrations

Account connections to external services live in `integrations`, managed from
the Shell-First `/integrations` page. They are separate from
`render_adapter_configs`, which holds per-project renderer tuning. Credentials
are stored in local SQLite, never returned by JSON or HTML, and never logged.
Read `docs/INTEGRATIONS.md` before adding a provider or changing the integration
schema, routes, health checks, or secret handling.

## Styling

Colors are defined once in `assets/tailwind/input.css` and exposed as semantic
utilities. Use `bg-background`, `bg-card`, `text-foreground`,
`text-muted-foreground`, `border-line`, `bg-primary`,
`text-primary-foreground`, and the status tokens. Never use raw palette classes
(`bg-white`, `text-slate-500`, `border-slate-200`) or `dark:` for a semantic
color — the variable switches automatically. To reskin the app, change the
tokens, not the templates. Need transparency? Use `bg-primary/10`.

Inter is the body font and Plus Jakarta Sans is the display font; both are
self-hosted in `assets/static/fonts/` and declared in `input.css`. Dark mode is
the `.dark` class on `<html>`, controlled by the pre-paint script in
`application.html` and `darkmode_controller.js`. After editing `input.css`,
run `./bin/build-css` (or keep `./bin/dev` running).

## Design system and mockups

Read **`DESIGN.md`** before translating any design mockup. A mockup is a
picture of intent, not a source of values: map its colors to the existing
tokens, then rebuild its controls from the canonical snippets.

- Put mockups in `mockups/`, never under `assets/views`.
- `/design` is the kitchen sink at `assets/views/design/kitchen_sink.html`.
  Copy from it; add a genuinely new repeated pattern there first.
- Only semantic tokens are allowed. `tests/styling.rs` rejects raw palette
  classes, arbitrary colors, `dark:` color overrides, and literal inline
  colors.
- Keep dark mode as-is: `skyfilm-theme` plus the system fallback.
- Need an avatar or placeholder image? Use the committed sample at
  `sample/image/sample.png`; `sample/audio/sample.mp3` and
  `sample/video/sample.mp4` are there for media surfaces too. Do not hotlink an
  external placeholder service or add a new binary for this.

## Shell-First pages

Read **`SHELL_FIRST.md`** before building a dynamic page. The rule is: **HTML is
the shell; JSON is the page.** Tera renders the layout, page header, primary
action, and skeleton; a Stimulus page controller fetches the same route's JSON
and composes the content area.

- Use `respond_to` with `Format(respond_to)`; no duplicate `/api` controller.
- The JSON endpoint is the data boundary. Skyfilm has no ownership scope, so
  every record is visible to the local operator. Never put records in the HTML
  response.
- Extend `lib/page_controller.js`; implement `contentHTML()` and escape every
  value. Use URL templates from data attributes, not `pathname()`.
- Keep the Skyfilm adaptation: no client cache, no `poll()`, no JS-rendered
  chrome, no Turbo.
- The working demo is `/projects`; app routes are unauthenticated by design.
  Generated ts-rs types live in `assets/static/javascript/types/`.
- Every Shell-First page needs loading, empty, and error states. Each page
  needs request and e2e coverage.

## Before you call it done

```sh
./bin/importmap check
./bin/build-css
cargo test --test styling
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo test
./bin/test-e2e   # browser/feature tests; one-time ./bin/setup-e2e first
```

## More

- Docs: <https://loco.rs/docs/>
- Framework agent guide: <https://loco.rs/AGENTS.md>
