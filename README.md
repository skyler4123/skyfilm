# Skyfilm

Skyfilm is a screenplay-to-production management platform with an AI video
workflow, organized the way a film director runs a project. It is not a final
video editor and not a single-purpose AI generator. It is the production hub
that connects the written script, reusable creative assets, camera and prompt
direction, shot iterations, and rendered outputs.

## Local, single-user

Skyfilm is built for one creator working locally on their own machine. This is
not a temporary mode: there are no accounts, users, organizations, or
authentication. Every project, asset, integration, and render belongs to the
single local operator.

Open `/projects` directly; no seed or login is required.

### Pre-release data policy

Skyfilm has not shipped. There is no old data to preserve: delete the local
SQLite file and restart after schema changes. Do not add backfills or
compatibility migrations until the first release. Migrations still define the
schema and still run automatically.

## Long-term vision: a local production hub

Skyfilm stays a local, single-operator app. The long-term work is deeper
production tooling — script breakdown, reusable assets, shot iteration, render
orchestration, and output organization — not accounts, teams, billing, or
multi-tenant infrastructure.

## Scope boundary: no final editing

Skyfilm does not replace non-linear editing software. Once shots are generated
and approved, the user takes the resulting media files into an external editing
tool to assemble the final cut.

## Stack: local-first, single-user

Skyfilm is built with [Loco](https://loco.rs) on Rust, with Tera server-side
rendering, native import maps and Stimulus for the frontend, and SQLite. It has
no accounts or authentication layer; every row belongs to the one local
operator.

The local single-user design determines the stack:

- **Database: SQLite only.** The app compiles Loco with `db-sqlite` and
  SeaORM with `sqlx-sqlite`. Do not add `db-postgres` or a Postgres service.
  SQLite has a single writer, so the connection pool is capped at one.
- **No Redis.** Caching is in-process (`cache_inmem`), and workers run inside
  the Loco process. There is no queue broker to start.
- **No Node.js or Ruby frontend toolchain.** JavaScript is loaded with native
  import maps and Stimulus. Third-party files are vendored and committed, so
  there is no `npm install`, bundler, or `node_modules`.
- **CI matches local.** Tests run against the SQLite database from
  `config/test.yaml`; the workflow has no service containers.
- **Production** still requires `DATABASE_URL` (a `sqlite://` file URI) and
  `HOST`; there is no Postgres option.

## Quick Start

First-time setup:

```sh
./bin/setup-tailwind
./bin/dev
```

`./bin/dev` runs the Loco server and the Tailwind watcher in one terminal. See
[Tailwind and one-terminal development](#tailwind-and-one-terminal-development).

The JavaScript is already committed under `assets/static/vendor/`; there is no
`npm install` step. See [Frontend: import map + Stimulus](#frontend-import-map--stimulus).

```text
[web] listening on http://0.0.0.0:5150
[css] ≈ tailwindcss v4.3.4
[css] Done in 20ms
```

## Tailwind and one-terminal development

This app uses the Tailwind standalone CLI plus a small Bash `bin/dev` runner.
No Node.js, no `node_modules`, no Ruby gem, and no Foreman.

### Why this shape

`foreman` and `tailwindcss-rails` are Ruby tools. This setup keeps the dev stack
Rust/Loco-centric: a standalone Tailwind binary and a Bash supervisor. The
`Procfile.dev` file is retained so the workflow stays Rails-like.

### First-time setup

```sh
./bin/setup-tailwind
```

This downloads the pinned Tailwind CLI to `bin/tailwindcss`. The binary is large
and gitignored, so run this once per checkout. The version is pinned in
`bin/setup-tailwind`; set `TAILWINDCSS_VERSION=...` to use another release.

### Daily development

```sh
./bin/dev
```

`bin/dev`:

1. builds `assets/static/css/output.css` once,
2. reads `Procfile.dev`,
3. starts `web` and `css`,
4. prefixes each log line with `[web]` or `[css]`,
5. stops both processes on `Ctrl+C`.

Open <http://localhost:5150>.

Override the port:

```sh
PORT=5151 ./bin/dev
```

The Loco binding is set in `Procfile.dev` to `0.0.0.0` so the server is
reachable from the host/Distrobox. Change that line to `-b localhost` for
local-only development.

To run only the web server, use `cargo loco start -b 0.0.0.0` (matching
`Procfile.dev`). The stylesheet must already exist; run `./bin/build-css` or
`./bin/dev` once.

### Files

| Path | Purpose |
|---|---|
| `assets/tailwind/input.css` | Tailwind source |
| `assets/static/css/output.css` | generated CSS, served at `/static/css/output.css`; gitignored |
| `assets/views/layouts/application.html` | includes the stylesheet link and theme bootstrap |
| `assets/static/fonts/` | self-hosted Inter + Plus Jakarta Sans (OFL) |
| `assets/static/javascript/controllers/darkmode_controller.js` | dark-mode toggle |
| `assets/views/layouts/_theme_toggle.html` | floating theme button |
| `Procfile.dev` | dev process list read by `bin/dev` |
| `bin/dev` | single-terminal process runner |
| `bin/setup-tailwind` | downloads the standalone Tailwind CLI |
| `bin/build-css` | minified production build |
| `DESIGN.md` | design-system policy for translating mockups |
| `SHELL_FIRST.md` | HTML shell + JSON page contract for dynamic pages |
| `mockups/` | design-team mockups and intake notes; never served or scanned |
| `assets/views/design/kitchen_sink.html` | canonical snippet catalog at `/design` |
| `assets/views/projects/index.html` | Shell-First projects demo at `/projects` |
| `assets/views/assets/` | Shell-First project chooser and folder browser at `/assets` |
| `assets/views/integrations/` | Shell-First integration connection settings at `/integrations` |
| `docs/INTEGRATIONS.md` | provider contract, credentials, health checks, and tests |
| `tests/styling.rs` | design-token guard |

### Tailwind source

`assets/tailwind/input.css` uses:

```css
@import "tailwindcss" source(none);
@source "../views";
@source "../static/javascript";
```

`source(none)` disables Tailwind's automatic project-wide scan.
`@source "../views"` covers the Tera templates, and
`@source "../static/javascript"` covers classes that controllers add
dynamically. This also keeps Tailwind from watching its own `output.css`, which
would otherwise trigger an endless rebuild loop. If you add Tailwind classes
anywhere else, add another `@source` line.

### Design tokens

All colors live in `assets/tailwind/input.css`. The `:root` block defines light
mode and `.dark` overrides it; `@theme inline` exposes them as utilities such as
`bg-background`, `text-muted-foreground`, `border-line`, `bg-primary`, and
`text-primary-foreground`.

Use those semantic utilities in templates. Do not write raw palette classes
(`bg-white`, `text-slate-500`, `border-slate-200`), and do not write `dark:` for
a semantic color — the variable switches automatically. For transparency, use
the opacity modifier: `bg-primary/10`, `border-danger/30`.

To rebrand the app, change `--primary` and `--primary-foreground` in both the
`:root` and `.dark` blocks. To adjust another surface, text, or status color,
change its token the same way. No template edits are needed. The palette uses
OKLCH values taken from Tailwind's slate, indigo, emerald, amber, red, and blue
scales.

#### Fonts

Inter is the body font and Plus Jakarta Sans is the display font. The variable
WOFF2 files are self-hosted in `assets/static/fonts/` (latin subset, SIL Open
Font License), declared with `@font-face` in `input.css`, and preloaded in
`application.html`. Headings use `--font-display` automatically.

#### Dark mode

`application.html` runs a small pre-paint script that reads
`localStorage["skyfilm-theme"]`, falls back to `prefers-color-scheme`, and adds
`class="dark"` to `<html>` before the stylesheet paints. The floating button
(`_theme_toggle.html`) is driven by `darkmode_controller.js`; an explicit
choice is stored under `skyfilm-theme`, and without one the page follows the
operating system.

### Working with design mockups

The full policy is [`DESIGN.md`](DESIGN.md). The short version: a mockup is a
picture of intent, not a source of values. Map its colors to the existing
semantic tokens, rebuild its controls from the canonical snippets, and do not
copy its palette, fonts, Tailwind config, or custom CSS.

- Put mockups in `mockups/` at the repo root. Do not put them under
  `assets/views`; Tailwind scans that directory and Tera could serve them.
- Browse the canonical snippets at `/design`, served from
  `assets/views/design/kitchen_sink.html`. New pages copy from there; add a
  genuinely new repeated pattern there first.
- `tests/styling.rs` guards the views, app JavaScript, and Rust against raw
  palette classes, arbitrary colors, `dark:` color overrides, and literal
  inline colors.
- Need an avatar or placeholder image? Use the committed sample at
  `sample/image/sample.png`; `sample/image/sample.jpg`,
  `sample/image/sample.webp`, `sample/audio/sample.mp3`, and
  `sample/video/sample.mp4` are there for media surfaces and format tests too.
  Do not hotlink an external placeholder service or add a new binary for this.

Before calling a mockup done:

```sh
./bin/build-css
cargo test --test styling
cargo test
./bin/test-e2e
```

### Shell-First pages

Dynamic pages use the Shell-First pattern documented in
[`SHELL_FIRST.md`](SHELL_FIRST.md): **HTML is the shell; JSON is the page.**
Tera renders the layout, page header, primary action, filter toolbar, and
skeleton; a Stimulus page controller fetches the same route's JSON and composes
the content area.

The working demo is `/projects`:

- `GET /projects` — Tera shell, project card skeleton, no records
- `GET /projects.json` — project cards and counts; accepts `status`, `q`, and `sort`
- `GET/PATCH/DELETE /projects/{uid}.json` — show, update, delete
- `POST /projects.json` — create

`respond_to` is enabled in every config, and the `Format` extractor picks the
HTML or JSON branch in one handler. The base page controller is
`assets/static/javascript/lib/page_controller.js`; helpers live alongside it in
`assets/static/javascript/lib/`. Generated ts-rs bindings live in
`assets/static/javascript/types/`.

There is no client cache, `poll()`, JS-rendered chrome, or Turbo. The shell is
public; the JSON endpoint is the data boundary. Skyfilm has no accounts or
ownership scopes, so every project is visible to the local operator. Open
`/projects` directly; no seed or login is needed. Read
[`SHELL_FIRST.md`](SHELL_FIRST.md) for the contract, file layout, i18n
dictionary, and definition of done.

### Project dashboard

`GET /projects/{uid}` is the Shell-First artist dashboard. Its HTML response is
only the shell, skeleton, URL templates, and client i18n dictionary.
`GET /projects/{uid}.json` is the page data: the project, its scenes, shots,
versions, prompts, and rendered output files. A Stimulus page controller at
`assets/static/javascript/controllers/projects/show_controller.js` composes the
content.

Actions are deliberately plain browser forms. They post, redirect with `303`,
and reload the whole page, so the shell and JSON contract always rebuild the
content from server data. There is no client-side mutation or component
patching.

- `POST /projects/{uid}/scenes` — create a scene, its first shot, and version 1
- `POST /projects/{uid}/shots/{shot_uid}/versions` — create the next version
- `POST /projects/{uid}/shots/{shot_uid}/versions/{version_uid}` — save the
  prompt and renderer
- `POST /projects/{uid}/shots/{shot_uid}/versions/{version_uid}/render` —
  enqueue a render; the browser form waits briefly for the local Mock renderer
  before redirecting

The renderer select offers `Mock`, `ComfyUI Cloud`, and `Comfy Router`.
Rendered files are shown inline as video, image, and audio, with a download
link.

### Library, scene pools, and shot workflows

The project library stores reusable `characters`, `locations`, `images`, and
`audio_tracks`. A scene version pins a pool of those records with aliases and
overrides; a shot version owns one workflow artifact with optional UI and API
ComfyUI JSON.

- `GET /projects/{uid}/library` — Shell-First creative library
- `GET /projects/{uid}/library.json` — characters, locations, images, audio
- `POST /projects/{uid}/library/{characters|locations|images|audio_tracks}` —
  create a library record
- `PATCH/DELETE /projects/{uid}/library/{kind}/{uid}` — update or remove
- `GET /projects/{uid}/scenes/{scene_uid}/versions/{version_uid}` — scene pool
- `POST /projects/{uid}/scenes/{scene_uid}/versions/{version_uid}/spawn` —
  create new shot versions from the pool
- `GET /projects/{uid}/shots/{shot_uid}/versions/{version_uid}/workflow` —
  Shell-First ComfyUI handoff
- `GET .../workflow/export?format=ui|api` — download workflow JSON
- `POST .../workflow/sync` — store UI JSON, API JSON, and bindings
- `POST .../workflow/seed` — copy the bundled or scene workflow template
- `POST .../workflow/promote` — save a shot workflow as the scene template

Read [`docs/WORKFLOW_SYNC.md`](docs/WORKFLOW_SYNC.md) before changing prompt
resolution, workflow sync, or the render handoff.

### Integrations

`GET /integrations` is the Shell-First connection settings page. It configures
account-level services rather than per-project render tuning.

- `GET /integrations` — Tera shell, provider card skeleton, no records or secrets
- `GET /integrations.json` — provider metadata plus masked connection health
- `PUT /integrations/{provider_key}` — save or update a connection
- `POST /integrations/{provider_key}/test` — test the saved key and persist health
- `DELETE /integrations/{provider_key}` — remove the connection

ComfyUI Cloud is the first provider. Its health check calls
`GET https://cloud.comfy.org/api/user` with `X-API-Key`. API keys are stored in
the local SQLite database and never returned by JSON or HTML; the page only
shows the last four characters. CI uses a local mocked HTTP server, and
`tests/requests/integrations.rs` also contains an ignored live check for the
developer `COMFYUI` key. Read
[`docs/INTEGRATIONS.md`](docs/INTEGRATIONS.md) before adding a provider.

### Media files and project folders

Every project owns one root folder (`Files`), created in the same transaction
as the project. Folders can contain nested folders and files. Uploaded images,
audio, and video are stored through Loco's storage abstraction under the
configured local root (`storage/development`, `storage/test`, or `storage`);
the database keeps the metadata, checksum, MIME type, storage key, and known
pixel resolution.

- `GET /assets` — Shell-First project chooser for the Assets sidebar item
- `GET /projects/{uid}/assets` — project root folder, folder browser
- `GET /projects/{uid}/assets/{folder_uid}` — nested folder browser
- `POST /projects/{uid}/assets/{folder_uid}/folders` — create a child folder
- `POST /projects/{uid}/assets/{folder_uid}/files` — multipart upload, repeat
  part `file` to upload several files at once
- `GET /files/{uid}` — file metadata
- `GET /files/{uid}/content` — stored bytes
- `DELETE /files/{uid}` — metadata and blob

The Assets page supports the Upload button and drag-and-drop. Deleting a
project removes its folder tree, files, and stored blobs. Library records
(`characters`, `locations`, `images`, `audio_tracks`) reference these files by
id and live under `Files/Library/`. Read
[`docs/MEDIA_FILES.md`](docs/MEDIA_FILES.md) for the schema, storage layout,
limits, validation rules, and curl examples using `sample/`.

### Production

```sh
./bin/build-css
cargo build --release
```

If you do not enable Loco's `embedded_assets` feature, ship the `assets/`
directory next to the binary; it contains the views, CSS, and vendored
JavaScript. If you do enable it, run `./bin/build-css` before
`cargo build --release`.

### Troubleshooting

- `Tailwind standalone CLI missing` — run `./bin/setup-tailwind`.
- CSS does not update — check the `[css]` log; `Procfile.dev` must use
  `--watch=always`.
- Distrobox does not see file changes — add `--poll=500` to the `css` command.
- Port already in use — `PORT=5151 ./bin/dev`.
- `bin/dev` exits when one process dies — intentional; the log says which one.
- `Failed to resolve module specifier` — an app prefix is missing from the
  import map, or the map and the lock disagree; run `./bin/importmap check`.
- A controller does not load — the identifier must match the filename:
  `data-controller="clock"` loads `controllers/clock_controller.js`.
- `404` under `/static/vendor/` — run `./bin/importmap install` to restore the
  committed files.
- A class added from JavaScript is missing — add its directory to
  `assets/tailwind/input.css` with `@source`, then rebuild the CSS.

## Frontend: import map + Stimulus

The browser loads JavaScript natively. There is no Node.js, no `package.json`,
no bundler, no Ruby gem, and no Turbo. Tera still renders the HTML; Stimulus
adds behavior to it.

### How it fits together

- `assets/views/layouts/application.html` is the Tera layout. It links the
  stylesheet, emits the import map, and loads `application.js` as a module.
- `assets/views/layouts/_importmap.html` is pure JSON. It tells the browser how
  to resolve bare imports (`@hotwired/stimulus`, `dayjs`) and the app prefixes
  (`controllers/`, `lib/`). It is named `.html` because Tera only loads
  `*.html`.
- `assets/static/javascript/` is the app's own JavaScript, served as-is at
  `/static/javascript/`.
- `assets/static/vendor/` holds third-party files, served at
  `/static/vendor/`. Rails calls its equivalent `vendor/javascript`; Loco
  already serves `assets/static`, so this is the matching location.
- `assets/static/javascript/stimulus-loading.js` lazy-loads controllers by
  convention. `data-controller="hello"` loads
  `controllers/hello_controller.js`, with no import map edit.

### Importing app modules

Cross-directory imports use an import-map name, never a relative path:

```js
import BasePageController from "lib/page_controller.js"
import { fetchJson } from "lib/api.js"
```

The `.js` extension is required. A same-directory sibling may use `./`; that is
the only relative import allowed:

```js
import { lazyLoadControllersFrom } from "./stimulus-loading.js"
```

`./bin/importmap check` fails on `../` imports, absolute
`/static/javascript/...` imports, and `lib/` or `controllers/` imports that
omit `.js`. See [`docs/IMPORTMAP.md`](docs/IMPORTMAP.md) for the full
convention, including how to add app folders and vendor packages.

Native import maps are required: Chrome 89+, Firefox 108+, Safari 16.4+. No
`es-module-shims` polyfill is included.

### Adding a controller

Create `assets/static/javascript/controllers/clock_controller.js`:

```js
import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  connect() {
    this.element.textContent = new Date().toLocaleString()
  }
}
```

Use it in a Tera template:

```html
<div data-controller="clock"></div>
```

No registration and no import map change. For a nested controller, use
`data-controller="admin--user"` and put the file at
`controllers/admin/user_controller.js`.

### Adding a JavaScript library

Use `bin/importmap`. It calls the same JSPM generator that Rails'
`importmap-rails` uses, downloads the browser-ready ESM file(s), updates the
import map, and records the version and SHA-256 in
`config/importmap.lock.json`.

```sh
./bin/importmap pin dayjs@1.11.23
```

Then import it from a controller:

```js
import dayjs from "dayjs"
```

Day.js is a good example of why JSPM is useful: its npm package is UMD, but
JSPM returns an ESM wrapper, so the import works without a bundler.

Plugins are separate pins:

```sh
./bin/importmap pin dayjs@1.11.23/plugin/utc dayjs@1.11.23/plugin/timezone
```

```js
import dayjs from "dayjs"
import utc from "dayjs/plugin/utc"
import timezone from "dayjs/plugin/timezone"

dayjs.extend(utc)
dayjs.extend(timezone)
```

Other commands:

| Command | Purpose |
|---|---|
| `./bin/importmap list` | show pinned packages |
| `./bin/importmap check` | verify pins, hashes, app prefixes, and app imports |
| `./bin/importmap install` | re-download every pin from the lock |
| `./bin/importmap unpin dayjs` | remove a pin |

Some packages resolve to several keys. `./bin/importmap list` shows them, and
you can unpin each one you no longer need.

The helper uses Python 3's standard library. It is only needed when adding or
upgrading JavaScript; the app runtime is pure Rust and serves the committed
files. Pin exact versions for reproducibility.

Import maps only cover JavaScript. If a library also ships CSS (Swiper,
Toastify, and similar), put the CSS in `assets/static/vendor/` and link it from
the layout, or import it from the Tailwind source.

The vendor files are committed. `config/importmap.lock.json` is the source of
truth for versions, source URLs, and hashes.
`assets/static/vendor/README.md` records the licenses.

If JSPM is not reachable, you can also copy a browser-ready ESM file from a
Rails importmap app into `assets/static/vendor/`, add its entry to
`_importmap.html`, and record it in `config/importmap.lock.json`. An entry
inside `pins` looks like this:

```json
"dayjs": {
  "file": "assets/static/vendor/dayjs.js",
  "sha256": "<sha256 of the file>",
  "source": "https://example.com/dayjs.js",
  "url": "/static/vendor/dayjs.js",
  "version": "1.11.23"
}
```

The native `pin` command is preferred because it writes all of that for you.

### Frontend files

| Path | Purpose |
|---|---|
| `assets/views/layouts/application.html` | Tera layout, stylesheet, import map, module script |
| `assets/views/layouts/_importmap.html` | pure JSON import map, updated by `bin/importmap` |
| `assets/static/javascript/application.js` | starts Stimulus and the controller loader |
| `assets/static/javascript/stimulus-loading.js` | lazy controller autoloader |
| `assets/static/javascript/controllers/` | route controllers |
| `assets/static/javascript/lib/` | shared helpers and the base page controller |
| `assets/static/vendor/` | committed third-party ESM files |
| `assets/static/vendor/README.md` | vendored versions and licenses |
| `docs/IMPORTMAP.md` | import map and app import convention |
| `bin/importmap` | pin / unpin / install / check / list helper |
| `config/importmap.lock.json` | pinned versions, sources, and SHA-256 hashes |

## System tests (browser)

Feature tests use a real headless browser through
[thirtyfour](https://github.com/stevepryde/thirtyfour) and W3C WebDriver. They
cover what request tests cannot: the import map, vendored Stimulus, lazy
controller loading, and real click behavior.

The suite is opt-in, so `cargo test` stays fast and needs no browser. The
setup script currently targets Linux x86_64:

```sh
./bin/setup-e2e     # one-time: pinned Chrome for Testing + chromedriver
./bin/test-e2e      # the browser suite
```

Debug with a visible browser or a single test:

```sh
E2E_HEADED=1 ./bin/test-e2e -- --nocapture
./bin/test-e2e home_page_renders
```

### How it fits together

| Path | Purpose |
|---|---|
| `tests/system/main.rs` | test-target entry point |
| `tests/system/harness.rs` | app server, browser session, cleanup |
| `tests/system/home.rs` | homepage feature tests |
| `bin/setup-e2e` | downloads pinned Chrome for Testing + chromedriver into `.e2e/` |
| `bin/test-e2e` | preflight and `cargo test --features e2e --test system` |

The harness boots the Loco app in-process, serves its router on an ephemeral
`127.0.0.1` port, and keeps the real `AppContext`. Tests can insert records and
assert database state while the browser drives the UI. It does not spawn
`cargo loco start`, which would be slower and hide the app context.

Chrome for Testing is pinned in `bin/setup-e2e` and cached in CI. Update
`CHROME_VERSION` there to upgrade; the CI cache key hashes that script, so it
invalidates automatically. The `.e2e/` directory is gitignored.

Each test boots with a fresh temporary SQLite database through
`boot_test_with_create_db`, and the suite stays serial so browser and server
resources remain predictable. Keep `#[serial]` when adding tests.

### Adding a test

Add a module under `tests/system/`, register it in `tests/system/main.rs`, and
use the harness:

```rust
use serial_test::serial;
use thirtyfour::prelude::*;

use crate::harness::run_test;

#[tokio::test]
#[serial]
async fn can_do_something() {
    run_test(|driver, ctx| async move {
        driver.goto(ctx.url("/")).await?;
        driver
            .query(By::Testid("my-button"))
            .single()
            .await?
            .click()
            .await?;
        Ok(())
    })
    .await;
}
```

Give important elements stable `data-testid` hooks and select them with
`By::Testid`. Prefer semantic selectors for things like headings and images.
The browser suite runs as a separate CI job; plain `cargo test` never starts a
browser.

## Model tests and factories

Model tests live in `tests/models/` and use the test-only factories in
`tests/factories/`. The factories fill required fields with `fake` data and
create required parents automatically, so a test only names the relationships
it cares about:

```rust
use crate::factories::prelude::*;

let project = project().name("Apollo").create(&db).await?;
let scene = scene().for_project(&project).create(&db).await?;
let shot = shot().for_scene(&scene).with_active_version().create(&db).await?;
```

Builders expose `for_project`, `for_shot`, `version_number`, `status`, and
similar overrides. `create_list(factory, n, &db)` creates several rows. Run the
model suite with:

```sh
cargo test --test mod models::
```

## Full Stack Serving

This app uses Tera server-side rendering plus Stimulus; it is not a separate
SPA. The JSON API under `/api` remains available for programmatic clients and
tests.

## Getting help

Check out [a quick tour](https://loco.rs/docs/tutorials/the-tour/) or [build your first app](https://loco.rs/docs/tutorials/your-first-app/).
