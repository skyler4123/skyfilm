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
2. **Use the batteries.** This app already has an ORM, queue, scheduler, mailer,
   task runner, storage, cache, and test harness. Adding a crate for something
   Loco already does is the most common mistake.
3. **Fat model, slim controller.** Domain logic on the model; handlers parse,
   call a model method, and render.

## Project constraints

Skyfilm is local-first and single-user. SQLite is the only database; do not
add `db-postgres`, a Postgres service, or a Postgres `DATABASE_URL`. There is
no Redis: caching is in-process (`cache_inmem`) and workers run in the Loco
process.

The frontend is native import maps plus Stimulus — no Node.js, no Ruby, no
bundler, and no Turbo. Third-party JavaScript is committed under
`assets/static/vendor/` and tracked in `config/importmap.lock.json`. App
controllers live in `assets/static/javascript/controllers/` and lazy-load by
naming convention. Add libraries with `./bin/importmap pin ...`; do not add a
package manager.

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
