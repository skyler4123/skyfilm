# Local single-user model

Skyfilm is a local, single-user app. There is no sign-up, login, user record,
organization, membership, or billing account. Opening `/projects` works
immediately.

This document is the contract for the current data model. Read it before
changing startup, ownership, integrations, or any table that looks like it
should be scoped to a person or team.

## What is intentionally absent

- No `users`, `organizations`, or `organization_memberships` tables.
- No JWT configuration, auth extractors, login/logout routes, login page, or
  cookies.
- No mailer and no user tasks.
- No `local user` resolution in handlers. App routes take no user argument.
- No metering tables for production events, storage snapshots, or billable
  actions.

Do not reintroduce these for the local stage. If Skyfilm later grows into a
multi-user or team product, tenancy is a deliberate design change, not a
leftover scaffold.

## Ownership and scoping

- `projects` has no owner column. `Project::list` returns every project.
- `integrations` is global with one row per provider, unique on
  `provider_key`. The first provider is `comfyui`.
- `render_adapter_configs` is project-specific when `project_id` is set, or
  global when it is null. There is no organization tier.
- `folders` and `files` belong to projects and are looked up by public UID.
  There is no membership check; a missing or unknown UID is a 404.
- Deleting a project still removes its folder tree, file rows, and stored
  blobs.

## Startup

There is no Init initializer. Loco runs migrations and the view-engine
initializer; the app is immediately usable with an empty database.

## Pre-release data policy

Skyfilm has not shipped. There is no installed base and no data that must be
preserved across a release. Do not write backfills, compatibility shims, or
dual-write migrations. Change the schema, delete the local SQLite file, and
migrate from scratch. Migrations still define the schema and still run
automatically.

The current schema was rebuilt this way: the users/organizations migrations and
the metering tables are gone, and `projects`/`integrations` no longer carry
`organization_id`.

## Tests

- `tests/models/projects.rs` covers global project CRUD.
- `tests/models/files.rs` covers uploads, content, deletion, and project cleanup
  without a user or organization.
- `tests/models/integrations.rs` covers global provider connections.
- `tests/models/render_adapter_configs.rs` covers project-specific and global
  renderer tuning.
- `tests/requests/*` asserts unauthenticated HTML/JSON access.
- `tests/system/*` opens `/projects` and exercises the workflow without login.
