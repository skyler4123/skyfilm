# Media files and project folders

Skyfilm stores uploaded media (images, audio, and video) through Loco's storage
abstraction, the framework equivalent of Rails Active Storage. The database
keeps file metadata; the bytes live in local storage.

This document is the contract for `folders`, `files`, `src/models/folders.rs`,
`src/models/files.rs`, `src/controllers/assets.rs`,
`src/controllers/files.rs`, and the `storage` blocks in `config/*.yaml`.

## Folder and File, not Library records

`folders` and `files` are deliberately separate from the creative library:

- **Library record** — a dedicated `characters`, `locations`, `images`, or
  `audio_tracks` row. It owns prompt/metadata and a nullable `*_file_id`.
- **File** — one physical stored attachment: exactly one blob, one storage key,
  one content type. It is not a logical library record and it is not versioned.

Do not merge these concerns. Library records link to `files`; they never store
a path or duplicate a storage key. The old generic `assets` / `asset_versions`
tables were removed before the first release.

The Rust model is `files::Model`, so `std::fs::File` is never imported or
shadowed. `File` is a safe name here.

## Schema

```
projects 1 ─── 1 root folders 1 ─── * folders (parent_id) 1 ─── * files
                         │
                         ├── 1 Shots folder ─── * shot folders (shot_id)
                         │                       └── * version folders (shot_version_id)
                         └── 1 Library folder ─── * Characters
                                                 * Locations
                                                 * Images
                                                 * Audio
```

### `folders`

| Column | Type | Notes |
|---|---|---|
| `id` | bigint | primary key |
| `uid` | UUID | public identifier, unique |
| `project_id` | bigint | FK to `projects`, cascade |
| `parent_id` | bigint, nullable | FK to `folders`, cascade; null on the root |
| `name` | string | display name; the auto-created root folder is `Files` |
| `shot_id` | bigint, nullable | FK to `shots`, cascade; unique; set on a shot folder |
| `shot_version_id` | bigint, nullable | FK to `shot_versions`, cascade; unique; set on a version folder |
| `created_at`, `updated_at` | timestamp with time zone | |

A project has exactly one root folder (`parent_id IS NULL`), enforced by a
partial unique index on `project_id`. Child folders may repeat the project ID;
the model rejects duplicate sibling names inside the same parent.

Creating a project also creates the system `Shots` and `Library` folders below
the root. `Library` has `Characters`, `Locations`, `Images`, and `Audio`
subfolders for reusable media. Creating a shot creates
`Files/Shots/{shot.code}`. Creating a shot version creates
`Files/Shots/{shot.code}/v{version_number}`. The version folder is the one that
owns rendered media; it is linked by `shot_version_id`, while the shot folder is
linked by `shot_id`. `Shots` and `Library` are reserved names and cannot be
created as user folders.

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
| `width`, `height` | integer, nullable | pixel resolution when known |
| `created_at`, `updated_at` | timestamp with time zone | |

A `File` row always represents exactly one attachment. Replacing media means
deleting the old `File` and uploading a new one; there is no multi-attachment
array and no version chain here.

Resolution is extracted server-side: `imagesize` reads image dimensions and a
small ISO-BMFF parser reads the `tkhd` box for MP4/MOV. Audio and unsupported
video containers keep `width`/`height` null.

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

- Creating a project inserts its root folder, the system `Shots` folder, and the
  `Library` tree in `Project`'s `after_save` hook. `Project::create` already runs
  inside a transaction, so the project and folders commit together.
- Creating a shot inserts `Files/Shots/{shot.code}` in the shot's `after_save`
  hook. Creating a shot version inserts `.../v{version_number}` in the
  version's `after_save` hook. Both hooks use the same transaction as the
  parent insert.
- The partial unique index on `folders.project_id` rejects a second root folder
  for a project. Unique indexes on `shot_id` and `shot_version_id` keep one
  folder per shot and one per version.
- Deleting a project removes every stored blob in its folder tree, then deletes
  the project row. Foreign-key cascades remove all nested folders and file rows.
- There is no folder delete endpoint. Files are deleted individually or with
  their project.

Existing projects created before this feature have no folder. Skyfilm is
pre-release: reset the local database (`cargo loco db reset`) instead of
backfilling. A folder request for such a project returns 404.

## Pages and API

All routes are local and unauthenticated by design. Every project and file is
visible to the single operator; a missing project or file returns 404.

### Assets pages

| Route | Response |
|---|---|
| `GET /assets` | Shell-First project chooser |
| `GET /assets.json` | `ProjectsResponse` for all projects |
| `GET /projects/{project_uid}/assets` | Shell for the project root folder |
| `GET /projects/{project_uid}/assets.json` | Root folder contents |
| `GET /projects/{project_uid}/assets/{folder_uid}` | Shell for a nested folder |
| `GET /projects/{project_uid}/assets/{folder_uid}.json` | Nested folder contents |

Folder contents use the same envelope for root and nested folders:

```json
{
  "project": { "uid": "…", "name": "Apollo" },
  "folder": { "uid": "…", "name": "Files", "created_at": "…", "updated_at": "…" },
  "breadcrumb": [
    { "uid": "…", "name": "Files", "created_at": "…", "updated_at": "…" }
  ],
  "folders": [
    { "uid": "…", "name": "Shots", "created_at": "…", "updated_at": "…" }
  ],
  "files": [
    {
      "uid": "…",
      "original_name": "sample.png",
      "content_type": "image/png",
      "kind": "image",
      "byte_size": 94580,
      "checksum": "…",
      "width": 380,
      "height": 320,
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

Folder contents accept `?kind=image`, `?kind=audio`, or `?kind=video` to filter
the file list by media type. This is how a shot version folder shows its mixed
renders at one level without audio/image/video subfolders. An unknown kind
returns a 422 field error on `kind`.

Rendered shot version outputs link to their `files` rows through
`shot_version_outputs.file_id`; see
[`RENDER_ADAPTERS.md`](RENDER_ADAPTERS.md) for the render flow.

### Create a folder

```http
POST /projects/{project_uid}/assets/{folder_uid}/folders
Content-Type: application/json

{ "name": "Shots" }
```

The response is `201`:

```json
{
  "message": "assets-toast-folder-created",
  "folder": { "uid": "…", "name": "Shots", "created_at": "…", "updated_at": "…" }
}
```

Validation errors use field `name`: `required`, `too_long`, `taken`.

### Upload attachments

```http
POST /projects/{project_uid}/assets/{folder_uid}/files
Content-Type: multipart/form-data
```

Send one or more parts named `file`; the request may repeat the part to upload
several files at once. The response is `201`:

```json
{
  "message": "files-toast-uploaded",
  "files": [{ "...": "FileSummary" }]
}
```

Using the sample fixtures in this repository:

```sh
curl -F "file=@sample/image/sample.png" \
  -F "file=@sample/image/sample.jpg" \
  -F "file=@sample/image/sample.webp" \
  -F "file=@sample/audio/sample.mp3" \
  http://localhost:5150/projects/<project_uid>/assets/<folder_uid>/files
```

Validation errors use the standard `ValidationErrors` envelope with field
`file`:

| Code | Cause |
|---|---|
| `required` | no file part named `file`, or no filename |
| `empty` | zero-byte upload |
| `unsupported_type` | not image, audio, or video; SVG is rejected |
| `too_large` | size cannot fit in a signed 64-bit byte count |
| `too_long` | original filename exceeds 255 characters |

The request body limit is `100mb`, configured by the `limit_payload`
middleware in each environment. The handler buffers files in memory; this is
acceptable for the local single-user app. Streaming large uploads is future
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
- Supported image formats include PNG, JPEG/JPG, and WebP; resolution is
  extracted for all three. The extension decides the canonical MIME type, so
  `.jpg` and `.jpeg` both become `image/jpeg`.
- `image/svg+xml` is rejected because SVG is an active document and would be
  served inline from the app origin.
- Content is served with `nosniff`, so an image cannot be interpreted as HTML.
- Access is always checked through the folder and project before storage is
  touched.

## Tests

`tests/models/files.rs`, `tests/models/folders.rs`,
`tests/requests/assets.rs`, and `tests/requests/files.rs` cover:

- automatic root folder creation and the one-root invariant
- nested folder creation, breadcrumbs, sibling-name uniqueness, and project isolation
- multi-file upload, image/video resolution metadata, and audio null metadata
- upload, list, download, and delete for the staged PNG, JPEG, WebP, MP3,
  and MP4 samples
- pagination and validation errors
- project deletion removing metadata and blobs from nested folders
- the automatic `Shots/{code}/v{n}` folder hierarchy
- server-side filtering by media kind

`tests/system/assets.rs` is the browser test: project chooser, nested folder
creation, Upload button wiring, drag-and-drop multi-file upload, metadata
rendering, and persistence after refresh.

`tests/workers/render.rs` covers render outputs being stored in the version
folder and linked from `shot_version_outputs`.

## Future work

- Folder rename, move, and delete.
- Character/location version chains. For now those records are living library
  entries; completed shot versions keep their own compiled workflow snapshot.
- Streaming uploads and downloads for large video files.
- Duration metadata for audio and video.
- Deduplication and quota accounting using `checksum` and `byte_size`.
- S3/GCS/Azure drivers through the same `ctx.storage` surface; application code
  must not branch on the storage backend.
