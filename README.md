# Welcome to Loco :train:

[Loco](https://loco.rs) is a web and API framework running on Rust.

This is the **SaaS starter** which includes a `User` model and authentication based on JWT.
It also includes configuration sections that help you pick either a frontend or a server-side template setup for your fullstack server.

## Local-first, single-user

Skyfilm is built to run on one machine for one user. That determines the stack:

- **Database: SQLite only.** The app compiles Loco with `db-sqlite` and
  SeaORM with `sqlx-sqlite`. Do not add `db-postgres` or a Postgres service.
  SQLite has a single writer, so the connection pool is capped at one.
- **No Redis.** Caching is in-process (`cache_inmem`), and workers run inside
  the Loco process. There is no queue broker to start.
- **CI matches local.** Tests run against the SQLite database from
  `config/test.yaml`; the workflow has no service containers.
- **Production** still requires `DATABASE_URL`, but it must be a `sqlite://`
  file URI, not a Postgres URI.

## Quick Start

First-time setup:

```sh
./bin/setup-tailwind
./bin/dev
```

`./bin/dev` runs the Loco server and the Tailwind watcher in one terminal. See
[Tailwind and one-terminal development](#tailwind-and-one-terminal-development).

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
| `assets/views/home/hello.html` | includes the stylesheet link |
| `Procfile.dev` | dev process list read by `bin/dev` |
| `bin/dev` | single-terminal process runner |
| `bin/setup-tailwind` | downloads the standalone Tailwind CLI |
| `bin/build-css` | minified production build |

### Tailwind source

`assets/tailwind/input.css` uses:

```css
@import "tailwindcss" source(none);
@source "../views";
```

`source(none)` disables Tailwind's automatic project-wide scan, and
`@source "../views"` limits it to the Tera templates. This also keeps Tailwind
from watching its own `output.css`, which would otherwise trigger an endless
rebuild loop. If you add Tailwind classes outside `assets/views`, add another
`@source` line for that file or directory.

### Production

```sh
./bin/build-css
cargo build --release
```

If you do not enable Loco's `embedded_assets` feature, ship `assets/static/`
next to the binary. If you do enable it, run `./bin/build-css` before
`cargo build --release`.

### Troubleshooting

- `Tailwind standalone CLI missing` — run `./bin/setup-tailwind`.
- CSS does not update — check the `[css]` log; `Procfile.dev` must use
  `--watch=always`.
- Distrobox does not see file changes — add `--poll=500` to the `css` command.
- Port already in use — `PORT=5151 ./bin/dev`.
- `bin/dev` exits when one process dies — intentional; the log says which one.

## Full Stack Serving

You can check your [configuration](config/development.yaml) to pick either frontend setup or server-side rendered template, and activate the relevant configuration sections.

## Getting help

Check out [a quick tour](https://loco.rs/docs/tutorials/the-tour/) or [build your first app](https://loco.rs/docs/tutorials/your-first-app/).
