# Shell-First pages

> HTML is the shell; JSON is the page.

Shell-First is Skyfilm's pattern for pages whose body is highly dynamic. The
server renders the layout, page title, primary action, and a skeleton. A
Stimulus page controller fetches the page data as JSON from the **same route**
and composes the content area on the client. The server owns user resolution,
navigation, layout, and the JSON contract; the client owns page composition.

This is the **Thin Shell-First** adaptation. It is not a SPA router, not htmx,
and not server-rendered fragments. It deliberately does **not** have a client
cache, `poll()` loops, JS-rendered chrome, or Turbo. Tera renders the chrome on
every full page load.

The working demo is [`/projects`](assets/views/projects/index.html). The login
flow at [`/login`](assets/views/auth/login.html) is kept for future auth but is
not on the current app path. Read this document before adding another
Shell-First page.

## Contents

1. [When to use it](#1-when-to-use-it)
2. [The page contract](#2-the-page-contract)
3. [Loco mechanics](#3-loco-mechanics)
4. [File layout](#4-file-layout)
5. [The base page controller](#5-the-base-page-controller)
6. [A page controller](#6-a-page-controller)
7. [The shell template](#7-the-shell-template)
8. [i18n across the boundary](#8-i18n-across-the-boundary)
9. [Typed JSON with ts-rs](#9-typed-json-with-ts-rs)
10. [Rules that prevent pain](#10-rules-that-prevent-pain)
11. [What not to port](#11-what-not-to-port)
12. [Rollout](#12-rollout)
13. [Definition of done](#13-definition-of-done)
14. [The Skyfilm demo](#14-the-skyfilm-demo)

## 1. When to use it

Use Shell-First when the page is mostly a data surface:

- lists and tables with filters, pagination, or row actions
- pages with modals, inline forms, and client-side validation
- pages whose empty, loading, and error states matter
- pages that need a stable JSON contract for future clients

Do **not** use it for:

- a simple static page (the kitchen sink, a marketing page)
- a sign-in form or settings form with little dynamic data (plain Tera is
  simpler)
- a page where the first paint must contain the records and JavaScript may be
  absent

The cost is two requests and mandatory JavaScript for the page body. The shell
and skeleton paint immediately, so the page does not look blank.

## 2. The page contract

One route answers two representations:

| Request | Response | Contains |
|---|---|---|
| `GET /projects` | HTML | Layout, page header, primary action, filter toolbar, controller root, skeleton, JSON URL. **No records or counts.** |
| `GET /projects.json` | JSON | `{ projects: [...], pagination: {...}, counts: {...} }` scoped to the current user; accepts `q`, `status`, `sort` |
| `GET /projects/{uid}.json` | JSON | `{ project: {...} }` |
| `POST /projects.json` | JSON | `{ message, project }` or `{ errors: [{ field, code }] }` |
| `PATCH /projects/{uid}.json` | JSON | `{ message, project }` |
| `DELETE /projects/{uid}.json` | JSON | `{ message }` |

The HTML response may contain page chrome and a skeleton, but never a record,
record ID, or record-derived label. The JSON endpoint is the data boundary:
scope every query by the resolved user. Never rely on the shell hiding a link.

### Envelopes

- Lists: `{ "projects": [...], "pagination": { "page", "page_size", "total_pages", "total_items" }, "counts": { "all", "draft", "active", "archived" } }`
- One record: `{ "project": {...} }`
- Mutations: `{ "message": "projects-toast-created", "project": {...} }` or `{ "message": "projects-toast-deleted" }`
- Validation / not found: `{ "errors": [{ "field": "name", "code": "required" }] }`
- `401` is reserved for the future auth extractor; the client keeps a branch
  for it, but local-mode `LocalUser` never returns one.

`message` is a translation key, not English copy. Add fields, don't rename
keys.

## 3. Loco mechanics

### Enable `respond_to`

The `respond_to` middleware is off by default. It is enabled in all three
configs:

```yaml
server:
  middlewares:
    respond_to:
      enable: true
      extension: true
```

`extension: true` makes `/projects.json` route to `/projects` with the JSON
format selected. There is no second `/api/projects` controller. The existing
`/api` routes are untouched because no prefix is configured.

### One handler, two branches

The handler prefetches only for the JSON branch, because
`format::respond_to` branches are synchronous:

```rust
#[debug_handler]
async fn index(
    Format(respond_to): Format,
    LocalUser(user): LocalUser,
    ViewEngine(v): ViewEngine<TeraView>,
    Query(pagination): Query<query::PaginationQuery>,
    State(ctx): State<AppContext>,
) -> Result<Response> {
    if matches!(&respond_to, RespondTo::Json) {
        let page = projects::Model::list_for_user(&ctx.db, &user, &pagination).await?;
        return format::json(ProjectsResponse { /* ... */ });
    }

    format::render().view(&v, "projects/index.html", data!({ /* shell only */ }))
}
```

Do not query in the HTML branch. Do not put records in the `data!` map.

### User resolution: public shell, local-user JSON

The shell is public and contains no page data. The JSON branch uses
`LocalUser` from [`src/controllers/extractors.rs`](src/controllers/extractors.rs),
which always resolves the default user created by Init. It deliberately ignores
JWTs and cookies. Mutations use the same extractor, so they run as the default
user without a login.

Login is kept for future auth, not deleted: the auth controllers, JWT
extractors, login page/controller, and `/api/auth/*` routes stay intact. When
auth is enabled, replace `LocalUser` with JWT-based resolution (or gate it by
config) and make the JSON branch return 401 again for missing tokens.

The browser JWT is still an HttpOnly cookie named `skyfilm_token`. It is the
same JWT the API accepts as a Bearer token; `auth.jwt.location` tries Bearer
first, then the cookie:

```yaml
auth:
  jwt:
    location:
      - from: Bearer
      - from: Cookie
        name: skyfilm_token
```

In the future auth mode, `POST /api/auth/login` sets the cookie and
`POST /logout` clears it. The sign-in page at `/login` is a plain Tera form, not
Shell-First. No token is stored in HTML or localStorage. In local mode the
cookie is set and cleared normally, but `LocalUser` does not consult it.

CSRF is already solved by `forgery_protection` in header mode. A same-origin
`fetch` sends `Origin` / `Sec-Fetch-Site`, so `fetchJson` does not need a CSRF
token. Do not add one unless the app switches to token mode.

### Scoping

The demo scopes projects through `organization_memberships`:

- `Project::list_for_user` returns projects from every organization the user
  belongs to. In local mode the default user belongs to the default
  organization, so this is the default organization's projects.
- `Project::find_for_user`, `update_for_user`, and `delete_for_user` require a
  membership and return `EntityNotFound` for non-members. Projects in other
  organizations are invisible to the default user.
- Creating a project uses the user's first organization. Init gives the default
  user the default organization as that first membership. The old personal
  studio fallback remains for a non-default user created through the auth API;
  replace it with real onboarding when Skyfilm grows beyond a single local
  creator.

## 4. File layout

```text
assets/views/layouts/application.html              base layout, toast root, noscript
assets/views/layouts/app.html                      app shell: studio rail + workspace
assets/views/layouts/_studio_sidebar.html         brand, nav, local runtime status
assets/views/projects/index.html                  controller root + toolbar + skeleton + dialogs + i18n
assets/views/assets/index.html                    project chooser shell
assets/views/assets/folder.html                   folder browser shell + upload controls
assets/views/integrations/index.html              provider connection settings shell
assets/views/auth/login.html                      plain Tera sign-in form
assets/static/javascript/
  lib/api.js                                     fetchJson, ApiError
  lib/html.js                                    escapeHtml
  lib/i18n.js                                    t() from the server-injected dictionary
  lib/format.js                                  Intl date, size, and resolution formatters
  lib/ui.js                                      native toast helper
  lib/page_controller.js                         fetch/render/error/retry/abort
  controllers/projects/index_controller.js       projects list + modal CRUD
  controllers/assets/index_controller.js         project chooser
  controllers/assets/folder_controller.js        folder browser + upload
  controllers/integrations/index_controller.js   provider connection cards + health checks
  controllers/auth/login_controller.js           login form
  controllers/session_controller.js              sign out
  types/                                         generated ts-rs bindings
src/initializers/init.rs                          default org/user/membership
src/controllers/projects.rs                      respond_to + JSON mutations
src/controllers/assets.rs                        folder pages, create, multi-upload
src/controllers/integrations.rs                  integrations shell + JSON mutations
src/controllers/session.rs                       login page + logout (future auth)
src/controllers/extractors.rs                    LocalUser + OptionalJWT
src/dtos/projects.rs                             response envelopes
src/dtos/files.rs                                folder/file envelopes
src/dtos/integrations.rs                         masked provider/connection envelopes
src/integrations/                                provider trait, registry, ComfyUI health check
src/models/projects.rs                           scoped CRUD + ProjectParams
src/models/folders.rs                            nested folder tree
src/models/files.rs                              uploads, metadata, storage
src/models/integrations.rs                       scoped connections, credential merge, health
```

No client cache, no poll, no JS chrome, no Turbo.

## 5. The base page controller

[`lib/page_controller.js`](assets/static/javascript/lib/page_controller.js)
owns the JSON URL, the content target, fetch/render, abort, `aria-busy`, and
the generic error/retry panel. It stores page data in `this.pageData`, **not**
`this.data`: Stimulus already defines `data` as a getter.

Imports use the `lib/` import-map prefix. The `.js` extension is required.

```js
import { Controller } from "@hotwired/stimulus"
import { fetchJson } from "lib/api.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"

export default class extends Controller {
  static targets = ["content"]
  static values = { jsonUrl: String }

  connect() { this.load() }
  disconnect() { this.abort?.abort() }

  async load(page = 1) {
    this.abort?.abort()
    this.abort = new AbortController()
    this.page = page
    this.setBusy(true)

    try {
      const data = await fetchJson(this.fetchUrl(page), { signal: this.abort.signal })
      if (!this.element.isConnected) return
      this.pageData = data
      this.renderContent()
      this.afterRender()
    } catch (error) {
      if (error.name === "AbortError") return
      this.renderError(error)
    } finally {
      if (this.element.isConnected) this.setBusy(false)
    }
  }
  // fetchUrl, setBusy, renderContent, errorHTML, retry...
}
```

A page controller extends it and implements `contentHTML()`. Every user value
must go through `escapeHtml`. `afterRender()` is the hook for enabling shell
actions; keep the 401 branch for the future auth mode even though local
`LocalUser` requests do not produce one.

## 6. A page controller

[`projects/index_controller.js`](assets/static/javascript/controllers/projects/index_controller.js)
shows the pattern:

- `contentHTML()` chooses the card grid, the no-projects state, or the
  no-matching-projects state.
- `cardHTML()` escapes every value and stores the full semantic class pairs for
  status styles. Filter tabs, search, and sort are sent as `status`, `q`, and
  `sort` query parameters.
- a 401 override renders the sign-in state instead of the generic error; this
  is dormant while app routes use `LocalUser`.
- `openNew`, `edit`, `save`, `confirmDelete`, and `deleteProject` own the
  modal/CRUD flow.
- `previousPage` / `nextPage` re-fetch the same JSON URL with `?page=N`.
- `memberUrl(uid)` expands the server-provided URL template; it never calls
  `pathname() + ".json"`.

The shell passes the route template:

```html
<div
  data-controller="projects--index"
  data-projects--index-json-url-value="/projects.json"
  data-projects--index-member-url-template-value="/projects/{uid}.json"
  data-projects--index-login-url-value="/login?return_to=/projects"
>
```

URLs are server-owned. Change routing in Rust and the shell, not in JS string
concatenation.

## 7. The shell template

The Tera template contains the page title, primary action, filter toolbar,
skeleton, native dialogs, and the client i18n block. It contains no project
records or record-derived counts.

```html
{% extends "layouts/app.html" %}

{% block page %}
<div
  class="mx-auto flex max-w-7xl flex-col gap-6"
  data-controller="projects--index"
  data-projects--index-json-url-value="{{ json_url }}"
  data-projects--index-member-url-template-value="{{ member_url_template }}"
  data-projects--index-login-url-value="{{ login_url }}"
>
  <header class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
    <div class="flex flex-col gap-1">
      <h1 class="text-3xl font-bold text-foreground">{{ t(key="projects-title", lang=locale) }}</h1>
      <p class="text-sm text-muted-foreground">{{ t(key="projects-subtitle", lang=locale) }}</p>
    </div>
    <button type="button" disabled data-projects--index-target="newButton" data-action="click->projects--index#openNew" class="…canonical primary button…">
      {{ t(key="projects-new", lang=locale) }}
    </button>
  </header>

  <section data-projects--index-target="toolbar" aria-label="{{ t(key="projects-toolbar-label", lang=locale) }}">
    <!-- status tabs with empty count spans; search; sort -->
  </section>

  <div id="projects-content" data-projects--index-target="content" aria-busy="true">
    <span class="sr-only">{{ t(key="projects-loading", lang=locale) }}</span>
    <!-- card skeleton, never records -->
  </div>

  <dialog class="w-full max-w-lg rounded-xl border border-line bg-card p-0 text-foreground backdrop:bg-overlay" data-projects--index-target="dialog">
    <!-- form shell; Stimulus fills it -->
  </dialog>
</div>
{% endblock %}
```

The primary action starts `disabled` and is enabled by `afterRender()` after a
successful page load. In the future auth mode, a 401 hides it and renders the
sign-in state; local mode never reaches that branch.

## 8. i18n across the boundary

Tera's `t()` is server-side. Client-rendered labels need a dictionary. The
shell injects only the keys the page's JS uses:

```html
<script type="application/json" id="client-i18n">
{
  "projects-empty-title": {{ t(key="projects-empty-title", lang=locale) | json_encode() | safe }},
  "projects-toast-created": {{ t(key="projects-toast-created", lang=locale) | json_encode() | safe }}
}
</script>
```

Tera 2 removed the old `json_encode` filter, so the app registers a compatible
one in [`src/initializers/view_engine.rs`](src/initializers/view_engine.rs).

[`lib/i18n.js`](assets/static/javascript/lib/i18n.js) parses the block once and
exposes:

```js
t("projects-empty-title")             // translated string
t("projects-status-active", "Active") // fallback if the key is absent
```

Rules:

- all copy lives in `assets/i18n/<locale>/main.ftl`
- the Tera shell uses `t()` directly
- the JS dictionary contains only client-rendered labels
- no English string literals in `contentHTML()`
- add a key to every locale or let the Fluent fallback handle it consciously
- the dictionary is page-specific; a page with many labels can add them all
  to its block
- the helper does not interpolate variables; render labels and numbers
  separately, or add interpolation to `lib/i18n.js` when a real need appears
- every Shell-First dictionary includes `common-error` and `common-retry` for
  the base controller's error panel

The current demo passes `locale: "en-US"` from the handler. Locale negotiation
is a separate feature; the mechanism is ready for it.

## 9. Typed JSON with ts-rs

Response DTOs live in [`src/dtos/projects.rs`](src/dtos/projects.rs) and derive
`Serialize`, `Deserialize`, and `TS`. Request params live with the model in
[`src/models/projects.rs`](src/models/projects.rs). `#[ts(export, export_to =
"../assets/static/javascript/types/")]` writes bindings during `cargo test`.

Use the generated types in JSDoc, not runtime imports:

```js
/**
 * @typedef {import("../../types/ProjectsResponse").ProjectsResponse} ProjectsResponse
 * @typedef {import("../../types/ProjectSummary").ProjectSummary} ProjectSummary
 */
```

The types are editor and review aids. The browser never imports `.ts` files.

## 10. Rules that prevent pain

1. **HTML contains no page data.** If a record is in the shell, it belongs in
   JSON.
2. **The JSON endpoint is the data boundary.** Scope every query by the
   resolved user/org. In local mode that user is the default user from Init;
   when auth is enabled it becomes the authorization boundary again. Never
   rely on a hidden link.
3. **One route, two representations.** No duplicate `/api` controller.
4. **The JSON URL and member URL templates come from data attributes.** Never
   build them with `pathname()`.

   A detail page is the one exception for the record key itself: the shell
   cannot embed a record UID, so it carries a template such as
   `/projects/{uid}.json` and the page controller fills `{uid}` from the final
   path segment. The URL shape still comes from the server; only the path
   parameter is read from the browser.
5. **Escape at every interpolation site.** Client templates do not auto-escape.
6. **Build loading, empty, and error states, and keep the 401/sign-in branch.**
   The skeleton is in Tera; the error panel has a retry. Local mode does not
   render the sign-in state, but future auth uses it.
7. **Abort in-flight fetches on disconnect**, and guard
   `this.element.isConnected` after every await.
8. **No `poll()`.** Tera guarantees the targets exist.
9. **No client cache until measured.** The shell is server-rendered; shared
   state is embedded or fetched explicitly.
10. **Translations come from Fluent**, never hardcoded English in `contentHTML()`.
11. **Mutations return `{ message, resource }` or `{ errors }`.** After success,
    re-fetch the page JSON and re-render, or reload with a pending toast.
12. **Store full semantic class pairs in data.** Never build class names with
    `bg-${color}`; Tailwind cannot see them.
13. **Document the BE↔FE link in both files:**
    - Rust: `// Serves Stimulus: projects--index — GET /projects.json`
    - JS: `// Depends on BE: projects::index — GET /projects.json`

## 11. What not to port

- `poll()` and the client-cache/localStorage version dance.
- A JS-rendered sidebar/header (`layoutHTML()`).
- SweetAlert2 and Toastify; use native `<dialog>` and the small toast helper.
- Rails path helpers; use data attributes with URL templates.
- `render html: "", layout: true`; Tera renders a real shell.
- Turbo, until page transitions actually hurt. Full page loads are fine for a
  local app.
- A global `#modal-root` before a second page shares a dialog. The pilot keeps
  its dialogs in the page shell.

## 12. Rollout

1. **Foundations** — `respond_to` config, `lib/` helpers, base page controller,
   toast root, i18n dictionary, ts-rs bindings.
2. **Pilot** — `/projects` with list, empty, create/edit modal, delete confirm,
   validation errors, local user resolution, and tests. This proves the
   contract.
3. **Rollout** — one route at a time: DTO + model scope, `respond_to` handler,
   Tera shell + skeleton, page controller + `contentHTML()`, request + e2e
   tests, delete the old server-rendered body.
4. **Optional** — a small navigation controller or Turbo only if full page
   loads feel slow. A client cache only if a real shared-state need appears.

## 13. Definition of done

- `GET /resource` returns the shell with the controller root, skeleton, and
  JSON URL — no records
- `GET /resource.json` returns the typed envelope, scoped to the resolved user
- the controller renders `contentHTML()` and replaces the skeleton
- loading, empty, and error states exist; `aria-busy` is correct; the
  401/sign-in branch is retained for future auth
- every user value is escaped
- in-flight fetches abort on disconnect
- mutations return `{ message, resource }` or `{ errors }`; success refreshes
  the list
- labels come from Fluent; dates use the shared formatter
- request tests cover the shell, local user resolution, scoping, validation,
  and mutations
- e2e covers the primary action, empty state, escaping, filtering, search, and
  sort without a login
- the styling guard, CSS build, and e2e suite pass

Request-test note: Loco's request harness defaults `Content-Type` to
`application/json`. Call `.content_type("text/html")` when asserting the shell
branch; otherwise the `Format` extractor correctly chooses JSON and the test
sees the JSON response.

## 14. The Skyfilm demo

Routes:

- `/` — redirects to `/projects`
- `/projects` — Shell-First project card grid with status tabs, search, and sort
- `/projects.json` — local-user list with counts and `status`/`q`/`sort` filters
- `/projects/{uid}` — Shell-First project dashboard shell (scenes, shots, versions, renders)
- `/projects/{uid}.json` — local-user dashboard data plus show/update/delete
- `/assets` — Shell-First project chooser for the Assets sidebar item
- `/assets.json` — local-user project list used by the chooser
- `/projects/{uid}/assets` — project root folder browser (HTML and JSON)
- `/projects/{uid}/assets/{folder_uid}` — nested folder browser (HTML and JSON)
- `/integrations` — Shell-First provider connection settings (HTML and JSON)
- `/integrations/{provider_key}` — save/delete a connection (JSON only)
- `/integrations/{provider_key}/test` — test a saved connection (JSON only)
- `/login` — plain Tera sign-in form, kept for future auth
- `/logout` — clears the HttpOnly JWT cookie

Run it:

```sh
./bin/build-css
cargo loco start
```

Open <http://localhost:5150/>. It redirects to `/projects`; Init has already
created `user1@example.com` / `12341234`, so no seed or login is needed. If you
want to exercise the future auth path, open `/login` with those credentials.
The default user belongs to the default organization; projects created through
the app land there.

Verify:

```sh
./bin/build-css
cargo test --test styling
cargo test
./bin/test-e2e
```
