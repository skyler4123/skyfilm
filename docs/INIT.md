# Init: default organization and user

Skyfilm is pre-release and local-first. There is no sign-up flow and, in the
current stage, no authentication gate. On every server start an idempotent
initializer makes sure the app has a default organization, a default user, and
an owner membership. App routes resolve that default user, so opening
`/projects` works immediately.

This document is the contract for startup, the default records, and the future
auth seam. Read it before changing `src/initializers/`, `src/controllers/`,
`src/models/users.rs`, `src/models/organizations.rs`, or project ownership.

## Pre-release data policy

Skyfilm has not shipped. There is no installed base and no data that must be
preserved across a release. Do not write backfills, compatibility shims, or
dual-write migrations. Change the schema, delete the local SQLite file, and
migrate from scratch.

Migrations still define the schema and still run automatically. "No old data"
is permission to be destructive, not permission to skip migrations.

## What Init creates

| Record | Lookup key | Values |
|---|---|---|
| Organization | slug `skyfilm-studio` | name `Skyfilm Studio`, plan `free`, status `active` |
| User | email `user1@example.com` | name `user1`, password `12341234` |
| Membership | organization + user | role `owner` |

The user is given a stable public id (`11111111-1111-1111-1111-111111111111`)
and API key after creation so fixtures, tests, and local tooling do not depend
on generated values. These are local defaults, not production credentials.

The default user is not marked email-verified. The current login flow does not
require verification, and leaving the timestamp unset matches the old seed
fixture.

## Startup contract

1. Loco creates the app context and runs migrations.
2. `InitInitializer::before_run` runs before the router is built.
3. Init opens one transaction and looks up the organization by slug and the
   user by email.
4. Missing records are created. Existing records are reused and never updated.
5. The membership is created only when the organization/user pair is missing.
6. The transaction commits. A failure aborts startup; the server must not serve
   an app whose default user is missing.

A second start is a no-op. If the default user is deleted later, the next start
recreates it; that is intentional for a local single-user app.

## Local access

App data routes use the `LocalUser` extractor in
`src/controllers/extractors.rs`. It always resolves the default user and
deliberately ignores any JWT or cookie. `/projects` and `/projects.json`
therefore work without a login, and every project is created in the default
organization.

Login is still in the app, but it is not on the app path:

- `/login`, `/logout`, `/api/auth/*`, the login page/controller, and the JWT
  extractors stay intact and untouched.
- Logging in still returns a token and sets `skyfilm_token`, but `LocalUser`
  does not consult it.
- The projects page controller keeps its 401/sign-in branch as the future auth
  fallback. In local mode that branch is dormant.
- Clicking **Sign out** clears the optional cookie and redirects to `/login`;
  `/projects` still works as the default user.

## Project ownership

`projects` has `organization_id`, not `user_id`. The default user owns the
default organization through `organization_memberships`, and every project
created through the app gets the default organization's id. This is enough for
one local creator and leaves the schema ready for teams later.

Do not add a `projects.user_id` column to model the current single user. User
access already flows through organization membership.

Every project also owns one root `Folder` named `Files` and a system `Shots`
folder below it, created by the project model's `after_save` hook in the same
transaction. Uploaded media (`File` rows) belongs to that folder tree and
therefore to the project; deleting the project removes the stored blobs and the
folder/file rows. Read [`MEDIA_FILES.md`](MEDIA_FILES.md) for that contract.
Projects created before this feature have no folder; reset the pre-release
database instead of backfilling.

## Future auth

When real authentication is enabled:

1. Replace `LocalUser` with JWT-based resolution, or make it switch on a
   config setting.
2. Require a real organization membership for project access.
3. Add sign-up/onboarding and organization creation.
4. Remove or gate Init so a production deployment does not recreate the local
   default user.

The existing auth controllers, JWT extracts, and login UI are the starting
point; they were intentionally left in place.

## Tests

- `tests/models/init.rs` boots the app and asserts Init created the default
  organization, user, and owner membership; running Init again creates no
  duplicates.
- `tests/requests/projects.rs` covers unauthenticated JSON access, scoping to
  the default organization, creation/deletion, validation, and visibility of
  projects from other organizations.
- `tests/system/projects.rs` opens `/projects` without login and exercises the
  full CRUD flow; a separate smoke test confirms `/login` still renders.
- `tests/requests/page.rs` asserts `/` redirects to `/projects`.
- `tests/models/files.rs`, `tests/models/folders.rs`, and
  `tests/requests/files.rs` cover project folders and stored media.

## Non-goals

- Init is not `cargo loco db seed`. Seed remains available for extra demo or
  test fixtures; the default user is not in `src/fixtures/users.yaml`.
- Init does not backfill old databases. Delete the local database instead.
- Init does not create a second organization, team, or billing record.
