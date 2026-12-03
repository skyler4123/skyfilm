# Skyfilm import map: how to import JavaScript

Skyfilm loads browser JavaScript natively. There is no Node.js, npm, bundler,
or Ruby asset pipeline. The import map is the single place that names app
folders and vendored packages; application code imports those names instead of
encoding relative paths.

## 1. The files

| File | Role |
|---|---|
| `assets/views/layouts/_importmap.html` | The browser import map. Source of truth for app prefixes and vendor entries. |
| `config/importmap.lock.json` | Integrity manifest for vendored packages only: `file`, `sha256`, `source`, `url`, `version`. |
| `bin/importmap` | Python tool: `pin`, `unpin`, `install`, `check`, `list`. Manages vendor packages and verifies the app prefixes. |
| `assets/static/javascript/` | App code, served as-is at `/static/javascript/`. |
| `assets/static/vendor/` | Vendored packages, served at `/static/vendor/`. |

The map is emitted before the module entry point in
`assets/views/layouts/application.html`:

```html
<script type="importmap">
  {% include "layouts/_importmap.html" %}
</script>
<script type="module" src="/static/javascript/application.js"></script>
```

The map must stay before any `<script type="module">` or
`<link rel="modulepreload">`. The include file must remain pure JSON: no
comments and no trailing commas.

## 2. The map today

```json
{
  "imports": {
    "@hotwired/stimulus": "/static/vendor/@hotwired--stimulus.js",
    "controllers/": "/static/javascript/controllers/",
    "dayjs": "/static/vendor/dayjs.js",
    "lib/": "/static/javascript/lib/"
  }
}
```

## 3. Two kinds of entries — do not mix them

| Kind | Example | Managed by | Needs a lock entry? |
|---|---|---|---|
| App prefix | `"lib/": "/static/javascript/lib/"` | You, by hand | No |
| Vendor pin | `"dayjs": "/static/vendor/dayjs.js"` | `./bin/importmap pin` | Yes |

The lock file is an integrity manifest for downloaded vendor files. It is not
a registry of app folders. Adding `lib/` to the lock makes `check` fail,
because it expects `file`, `sha256`, and `url` for every pin.

`pin` and `install` preserve the app prefixes: they load the existing map and
only add or refresh pin keys. `unpin` refuses to remove an app prefix. `check`
ignores map entries whose value is not under `/static/vendor/`, but it does
verify that `controllers/` and `lib/` map to the expected paths.

## 4. How resolution works

- A key ending in `/` is a prefix: the rest of the specifier is appended to the
  value.
- A key without `/` is an exact mapping.
- The longest matching key wins.
- There is no extension resolution. The specifier must end in `.js` when the
  target is a `.js` file.
- The mapped URL must be same-origin, or CORS-enabled.

With the current map:

| Specifier | Resolves to |
|---|---|
| `lib/api.js` | `/static/javascript/lib/api.js` |
| `lib/page_controller.js` | `/static/javascript/lib/page_controller.js` |
| `controllers/projects/index_controller.js` | `/static/javascript/controllers/projects/index_controller.js` |
| `@hotwired/stimulus` | `/static/vendor/@hotwired--stimulus.js` |
| `dayjs` | `/static/vendor/dayjs.js` |

The trap: `controllers/` is a directory prefix, not Rails' per-file pin. A
static import must be `controllers/projects/index_controller.js`, not
`controllers/projects/index_controller`. The lazy loader appends `.js` itself
when it dynamically imports a controller; your static imports must include it.

## 5. The app import convention

Cross-directory imports use an import-map name:

```js
// assets/static/javascript/controllers/projects/index_controller.js
import BasePageController from "lib/page_controller.js"
import { ApiError, fetchJson } from "lib/api.js"
import { formatDate } from "lib/format.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"
```

A `./sibling.js` import is allowed only within the same directory. The module
entry point uses one for its bootstrap:

```js
// assets/static/javascript/application.js
import { lazyLoadControllersFrom } from "./stimulus-loading.js"
```

Do not use `../` or absolute `/static/javascript/...` imports. They work in the
browser, but they bypass the map and break when a file moves.

Generated ts-rs bindings live in `assets/static/javascript/types/` as `.ts`
files. They are referenced only from JSDoc `@typedef` comments, not executed by
the browser, so they keep their relative type-only paths and are not part of
the import-map check.

## 6. Adding a new app file

Under `lib/` — no map change:

```text
assets/static/javascript/lib/money.js
```

```js
import { formatMoney } from "lib/money.js"
```

Under `controllers/` — no map change:

```text
assets/static/javascript/controllers/projects/show_controller.js
```

Tera: `data-controller="projects--show"` makes the lazy loader import
`controllers/projects/show_controller.js`. To import the class directly
elsewhere:

```js
import ProjectsShowController from "controllers/projects/show_controller.js"
```

A new top-level folder — add one prefix:

```text
assets/static/javascript/components/status_badge.js
```

```json
"components/": "/static/javascript/components/"
```

```js
import { statusBadge } from "components/status_badge.js"
```

One prefix per top-level app folder. Both the key and the value end with `/`.
Add the prefix to `APP_PREFIXES` in `bin/importmap` when it should be checked
in CI.

## 7. Adding a vendor package

```sh
./bin/importmap pin dayjs@1.11.23
./bin/importmap pin dayjs@1.11.23/plugin/utc
./bin/importmap pin @hotwired/stimulus@3.2.2
```

The tool asks JSPM for a browser ESM build, downloads it to
`assets/static/vendor/`, writes the lock and the map, and prints the pin.
Import the bare key exactly as pinned:

```js
import dayjs from "dayjs"
import utc from "dayjs/plugin/utc"
```

Other commands:

```sh
./bin/importmap list
./bin/importmap check
./bin/importmap install   # restore vendor files from the lock
./bin/importmap unpin dayjs
```

Vendor files are committed. Never edit them; re-pin instead. No npm, no
`node_modules`.

## 8. What `check` verifies

`./bin/importmap check` runs in CI and verifies:

- `controllers/` maps to `/static/javascript/controllers/`.
- `lib/` maps to `/static/javascript/lib/`.
- Every lock pin's file exists and its SHA-256 matches.
- The map points to the locked URL.
- A vendor map entry has a lock entry.
- App JavaScript has no `../` static imports, no absolute
  `/static/javascript/...` imports, and no app-prefix import missing `.js`.

The scan covers `assets/static/javascript/**/*.js` and looks only at static
`import`/`export` statements, so JSDoc type imports are ignored.

## 9. Why not relative paths?

- They work, but they encode the file's depth. Moving
  `controllers/projects/index_controller.js` into
  `controllers/projects/archive/` breaks every `../../lib` import.
- They bypass the map, so the map is no longer the single place to rename a
  module or swap an implementation.
- They produce `../../..` chains that are hard to read and review.
- The project convention is import-map names; mixed styles make reviews noisy.

Rule: cross-directory imports use the map; `./sibling.js` is allowed only
within the same directory.

## 10. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `Failed to resolve module specifier "lib/api.js"` | No `lib/` prefix, or typo | Add the prefix; check the trailing slash |
| 404 on `/static/javascript/controllers/projects/index_controller` | Missing `.js` | Add `.js` |
| `Failed to resolve module specifier "controllers/foo"` | Same | Add `.js` |
| Import map JSON error | Comment or trailing comma in `_importmap.html` | Make it pure JSON |
| Map ignored | A module script loaded before the map | Keep the map before `application.js` |
| Stale code after edit | Static files are not fingerprinted | Hard reload / disable cache |
| `check` fails after pin | Hash or URL mismatch | Re-pin or `./bin/importmap install` |
| 404 under `/static/vendor/` | Missing vendor file | `./bin/importmap install` |

## 11. Adding a new page controller

1. Put the helper in `lib/` and import it as `lib/<name>.js`.
2. Put the route controller in `controllers/` and import shared code through
   the map.
3. Give the Tera element a matching `data-controller` identifier.
4. Run `./bin/importmap check`.
5. Hard reload and confirm the console is clean.
