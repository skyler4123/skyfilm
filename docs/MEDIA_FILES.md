# Media files and project folders

Skyfilm stores uploaded media (images, audio, and video) through Loco's storage
abstraction, the framework equivalent of Rails Active Storage. The database
keeps file metadata; the bytes live in local storage.

This document is the contract for `folders`, `files`, `src/models/folders.rs`,
`src/models/files.rs`, `src/controllers/files.rs`, and the `storage` blocks in
`config/*.yaml`.

## Folder and File, not Assets

`folders` and `files` are deliberately separate from `assets` and
`asset_versions`:

- **Asset** — a logical creative element (a character, prop, location, or other
  reusable production asset) with versions and prompt metadata.
- **File** — one physical stored attachment: exactly one blob, one storage key,
  one content type. It is not a logical asset and it is not versioned.

Do not merge these concerns. The Assets tables are untouched by this feature;
linking an asset version to a stored `File` is future work.

The Rust model is `files::Model`, so `std::fs::File` is never imported or
shadowed. `File` is a safe name here.

## Schema

```
projects 1 ─── 1 folders 1 ─── * files
```

### `folders`

| Column | Type | Notes |
|---|---|---|
| `id` | bigint | primary key |
| `uid` | UUID | public identifier, unique |
| `project_id` | bigint | FK to `projects`, cascade, **unique** |
| `name` | string | display name; the auto-created root folder is `Files` |
| `created_at`, `updated_at` | timestamp with time zone | |

The unique index on `project_id` is the one-folder-per-project invariant. There
are no subfolders in the current stage; adding them later means dropping the
unique index and adding a parent pointer.

### `files`

| Column | Type | Notes |
|---|---|---|
| `id` | bigint | primary key |
| `uid` | UUID | public identifier, unique |
| `folder_id` | bigint | FK to `folders`, cascade |
| `original_name` | string | display name, sanitized to a basename |
| `storage_key` | string | internal storage path, unique; never sent to clients |
| `content_type` | string | canonical MIME type |
| `kind` | string | `image`, `audio`, or `video` |
| `byte_size` | bigint | blob size in bytes |
| `checksum` | string | lowercase SHA-256 hex of the blob |
| `created_at`, `updated_at` | timestamp with time zone | |

A `File` row always represents exactly one attachment. Replacing media means
deleting the old `File` and uploading a new one; there is no multi-attachment
array and no version chain here.

## Storage

Uploads go through `ctx.storage`, never `std::fs`. The default provider is
Loco's local filesystem driver, selected in each config:

```yaml
storage:
  kind: Local
  path: storage/development
```

| Environment | Root |
|---|---|
| development | `storage/development` |
| test | `storage/test` |
| production | `storage`, overridable with `STORAGE_PATH` |

Storage keys are generated from public identifiers and a sanitized extension:

```
projects/{project_uid}/{folder_uid}/{file_uid}.{ext}
```

The original filename is metadata only. The extension is filtered to ASCII
alphanumerics; an unsafe or missing extension falls back to the MIME type's
canonical extension.

`/storage/` is gitignored because it is runtime data. Back up the SQLite
database and the storage root together; restoring one without the other leaves
metadata without blobs or blobs without metadata.

In production, mount the storage path on a persistent volume. A container-local
directory disappears when the container is replaced even though the database
rows remain.

## Project lifecycle

- Creating a project inserts its root folder in `Project`'s `after_save` hook.
  `Project::create_for_user` already runs inside a transaction, so the project
  and folder commit together.
- The unique index on `folders.project_id` rejects a second folder for a
  project even if a future code path forgets the model hook.
- Deleting a project removes every stored blob in its folder, then deletes the
  project row. Foreign-key cascades remove the folder and file rows.
- There is no folder delete endpoint. Files are deleted individually or with
  their project.

Existing projects created before this feature have no folder. Skyfilm is
pre-release: reset the local database (`cargo loco db reset`) instead of
backfilling. A folder request for such a project returns 404.

## API

All routes use the local default user and the same organization scoping as
projects. A project or file outside the user's organizations returns 404.

### List the project folder

```http
GET /projects/{project_uid}/folder
```

Query parameters: `page`, `page_size`.

```json
{
  "folder": {
    "uid": "…",
    "name": "Files",
    "created_at": "2026-12-03T13:00:00+00:00"
  },
  "files": [
    {
      "uid": "…",
      "original_name": "sample.png",
      "content_type": "image/png",
      "kind": "image",
      "byte_size": 513189,
      "checksum": "…",
      "content_url": "/files/…/content",
      "created_at": "2026-12-03T13:00:00+00:00"
    }
  ],
  "pagination": {
    "page": 1,
    "page_size": 20,
    "total_pages": 1,
    "total_items": 1
  }
}
```

### Upload one attachment

```http
POST /projects/{project_uid}/folder/files
Content-Type: multipart/form-data
```

Send exactly one file part named `file`. The response is `201`:

```json
{
  "message": "files-toast-uploaded",
  "file": { "...": "FileSummary" }
}
```

Using the sample fixtures in this repository:

```sh
curl -F "file=@sample/image/sample.png" \
  http://localhost:5150/projects/<project_uid>/folder/files
curl -F "file=@sample/audio/sample.mp3" \
  http://localhost:5150/projects/<project_uid>/folder/files
curl -F "file=@sample/video/sample.mp4" \
  http://localhost:5150/projects/<project_uid>/folder/files
```

Validation errors use the standard `ValidationErrors` envelope with field
`file`:

| Code | Cause |
|---|---|
| `required` | no file part named `file`, or no filename |
| `multiple` | more than one file part in the request |
| `empty` | zero-byte upload |
| `unsupported_type` | not image, audio, or video; SVG is rejected |
| `too_large` | size cannot fit in a signed 64-bit byte count |
| `too_long` | original filename exceeds 255 characters |

The request body limit is `100mb`, configured by the `limit_payload`
middleware in each environment. The handler buffers one file in memory; this is
acceptable for the local single-user stage. Streaming large uploads is future
work.

### Show a file

```http
GET /files/{file_uid}
```

Returns `{ "file": FileSummary }`.

### Read the attachment bytes

```http
GET /files/{file_uid}/content
```

Returns the stored bytes with the recorded `Content-Type`, an inline
`Content-Disposition` filename, and `X-Content-Type-Options: nosniff`.
`404` means the metadata row exists but the blob is missing.

```sh
curl -o /tmp/sample.png http://localhost:5150/files/<file_uid>/content
```

### Delete a file

```http
DELETE /files/{file_uid}
```

Deletes the blob first, then the metadata row. A missing blob is treated as
already deleted. The response is:

```json
{ "message": "files-toast-deleted" }
```

## MIME and safety rules

- The filename extension is preferred when `mime_guess` knows it, so a `.txt`
  labelled `image/png` is still rejected.
- Unknown extensions may use the multipart part's declared content type.
- The top-level MIME type must be `image/`, `audio/`, or `video/`.
- `image/svg+xml` is rejected because SVG is an active document and would be
  served inline from the app origin.
- Content is served with `nosniff`, so an image cannot be interpreted as HTML.
- Access is always checked through the file's folder, project, and organization
  membership before storage is touched.

## Tests

`tests/models/files.rs`, `tests/models/folders.rs`, and
`tests/requests/files.rs` cover:

- automatic folder creation and the one-folder unique index
- upload, list, download, and delete for the staged PNG, MP3, and MP4 samples
- pagination, validation errors, and organization scoping
- project deletion removing both metadata and stored blobs

## Future work

- Multiple or nested folders (drop the unique `project_id` index, add
  `parent_folder_id`).
- Link `files` from `asset_versions` or shot outputs instead of duplicating
  storage metadata there.
- Streaming uploads and downloads for large video files.
- Deduplication and quota accounting using `checksum` and `byte_size`.
- S3/GCS/Azure drivers through the same `ctx.storage` surface; application code
  must not branch on the storage backend.
