# Render adapters and shot version outputs

Skyfilm renders a shot version through a render adapter. The adapter is the
seam between the app and an external renderer such as a cloud ComfyUI
deployment, Vast.ai, or a local service. The first adapter is **Mock**: it
behaves like a remote renderer but returns the committed sample media, so the
whole job, polling, storage, and output flow works in development and tests
without a GPU or a network dependency. The second adapter is **ComfyUI Cloud**:
it runs an API-format workflow on the configured ComfyUI integration.

This document is the contract for `src/render/`, `src/workers/render.rs`,
`src/controllers/shot_versions.rs`, and the render columns on `shot_versions`.

## The job in one picture

```text
POST .../versions/{uid}/render
        │
        ▼
shot_versions.status = queued
        │
        ▼
RenderWorker { shot_version_id }
        │
        ▼
adapter.submit()  ──► external job id
        │
        ▼
adapter.poll()    ──► queued / running(progress) / succeeded / failed
        │
        ▼
adapter.fetch()   ──► result bytes
        │
        ▼
files::Model::create_from_uploads()  ──► version folder
        │
        ▼
shot_version_outputs rows with file_id
        │
        ▼
shot_versions.status = completed
```

A real adapter makes HTTP calls inside `submit`, `poll`, and `fetch`. The
worker, the database state, and the storage code are identical for every
adapter.

## Job state lives on the shot version

The existing render columns are the job state; there is no duplicate
`render_jobs` table.

| Column | Meaning |
|---|---|
| `adapter_key` | The adapter implementation, e.g. `mock` |
| `workflow_profile_key` | Renderer-specific workflow/profile name |
| `render_params_json` | Renderer-specific parameters |
| `external_job_id` | The remote job id returned by `submit` |
| `status` | `pending`, `queued`, `rendering`, `completed`, `failed` |
| `progress` | 0–100, updated while polling |
| `started_at`, `completed_at` | Render timing |
| `error_message` | Why a failed render stopped |

`completed` is final. A failed version may be retried. Create a new shot
version to render again after success.

## Folder ownership

Every level of the produced media tree is owned by a model:

```text
Files/                       project root folder
  Shots/                     system folder created with the project
    SH-001/                  created with the shot, linked by folders.shot_id
      v1/                    created with the version, linked by folders.shot_version_id
        SH-001-v1-primary.mp4
        SH-001-v1-preview.png
        SH-001-v1-audio.mp3
      v2/
```

Rendered media stays at the same level inside a version folder; there are no
audio/image/video subfolders. `files.kind` identifies the media type, and the
folder JSON accepts `?kind=image|audio|video` for server-side filtering.

Do not upload or copy files with `std::fs`. Render outputs go through
`files::Model::create_from_uploads`, which uses `ctx.storage` and computes the
same checksum, MIME type, extension, and dimensions as a user upload.

## Outputs link to files

`shot_version_outputs.file_id` points at the stored `files` row. The output
keeps render metadata (`media_type`, `output_role`, `has_audio`, dimensions),
while `files` owns the bytes and storage key. `storage_key`, `byte_size`, and
`mime_type` are mirrored onto the output for compatibility; `file_id` is the
canonical link.

Deleting a file sets `shot_version_outputs.file_id` to null. Deleting a
project removes every blob in its folder tree, including rendered outputs.

## Adapter contract

`src/render/adapter.rs` defines:

```rust
#[async_trait]
pub trait RenderAdapter: Send + Sync {
    fn key(&self) -> &'static str;

    async fn submit(&self, ctx: &AppContext, request: &RenderRequest)
        -> Result<RenderHandle>;

    async fn poll(&self, ctx: &AppContext, request: &RenderRequest, handle: &RenderHandle)
        -> Result<RenderProgress>;

    async fn fetch(&self, ctx: &AppContext, request: &RenderRequest, handle: &RenderHandle)
        -> Result<Vec<RenderArtifact>>;
}
```

- `RenderRequest` carries the shot code, version number, prompts, workflow
  profile, render params, and the resolved adapter config.
- `RenderHandle` carries the external job id and submission time.
- `RenderProgress` is `Queued`, `Running { progress }`, `Succeeded`, or
  `Failed { message }`.
- `RenderArtifact` carries the original filename, content type, bytes, output
  role, and audio flag.

Add a new adapter in `src/render/`, register it in `adapter_for`, and add its key
to `supported_keys`. No worker or storage changes are needed.

## Adapter config resolution

`shot_versions.adapter_key` selects the adapter. If it is empty, the
`settings.render.default_adapter` is used.

The worker looks for an enabled `render_adapter_configs` row with that
`adapter_key` and picks the most specific scope:

1. project-specific (`project_id` matches)
2. global (`project_id` null)

`endpoint_url` and `config_json` are passed to the adapter. A missing config row
is valid; the Mock adapter falls back to `settings.render.mock`.

Adapter configs are read, not managed, by this feature. They stay separate
from the app-global connection in `integrations`, which owns the provider
endpoint and credentials. The ComfyUI adapter resolves its API key from the
enabled `comfyui` integration and merges it with the matching
`render_adapter_configs` tuning. See `docs/INTEGRATIONS.md`.

## Mock adapter

`MockAdapter` simulates a cloud renderer:

- `submit` returns `mock-{uuid}`.
- `poll` reports progress from elapsed time until the configured delay.
- `fetch` returns `sample/video/sample.mp4`, `sample/image/sample.png`, and
  `sample/audio/sample.mp3`.
- The sample bytes are embedded with `include_bytes!`, so the mock works even
  when the repository's `sample/` folder is not next to a deployed binary.
- `config_json: { "delay_ms": 1000, "fail": true }` on a project-scoped or
  global `render_adapter_configs` row overrides the delay and forces a failure
  for the tests.

Defaults live in each `config/<env>.yaml`:

```yaml
settings:
  render:
    default_adapter: comfy_router
    default_workflow_profile: wan2_7_r2v
    poll_interval_ms: 5000
    timeout_ms: 600000
    wait_for_terminal_ms: 180000
    mock:
      delay_ms: 2000
      fail: false
```

`config/test.yaml` uses the Mock adapter and sets the delay and poll interval to
`0` so `ForegroundBlocking` worker tests complete immediately and the default
test suite never calls a network provider. `wait_for_terminal_ms` is how long a
browser render form waits for a terminal state before redirecting; the worker
keeps running after that. Router renders can take about a minute, so development
waits three minutes.

## Comfy Router adapter

`ComfyRouterAdapter` is the credit-backed path and the development default. It
uses Comfy Router at `https://api.comfy.org` and draws on the workspace's
prepaid balance; it does not need a Comfy Cloud subscription.

- Credentials are the same `comfyui` integration API key. The integration
  endpoint is **not** used for Router; `endpoint_url` on a matching
  `render_adapter_configs` row can override the Router base URL.
- The bundled profile `wan2_7_r2v` uses the same two reference images and prompt
  from `sample/comfyui/vidu_q2_r2v/`, rendered with
  `wan/wan2.7-r2v` reference-to-video.
- The sample prompt is rewritten from Vidu's `@a`/`@b` subject markers to Wan's
  `character1`/`character2` syntax.
- `submit` posts the reference images inline as base64 data URLs to
  `/v2/models/wan/wan2.7-r2v/requests` and stores the Router `request_id`.
- `poll` reads the request status URL; `fetch` collects the result and downloads
  the signed `output.video_url`.
- `render_params_json` may override `duration` (2–10 seconds), `resolution`
  (`720P`/`1080P`), `ratio`, `seed`, and `prompt_extend`.
- Failures such as `402 insufficient_credits`, rate limits, and content-policy
  rejections are recorded on the shot version with the provider's message.

## ComfyUI Cloud adapter

`ComfyUiAdapter` submits an API-format workflow to a ComfyUI Cloud connection:

- Credentials come from the enabled `comfyui` integration. The adapter never
  reads `.env` at runtime and never logs the API key.
- `endpoint_url` on the matching `render_adapter_configs` row wins; otherwise
  the integration endpoint is used, then the provider default.
- The built-in profile `vidu_q2_r2v` bundles the workflow and its two reference
  images under `sample/comfyui/vidu_q2_r2v/`.
- `submit` uploads the reference images to `/api/upload/image`, patches the
  `LoadImage` nodes, replaces the Vidu prompt with the version's
  `director_prompt` when set, and posts the workflow to `/api/prompt` with
  `extra_data.api_key_comfy_org`.
- `poll` reads `/api/job/{prompt_id}/status`; `fetch` reads
  `/api/jobs/{prompt_id}` and downloads each output through `/api/view`,
  following the signed storage URL without sending the API key to that host.
- Optional `render_params_json` keys override the workflow's `model`, `audio`,
  `duration`, `seed`, `aspect_ratio`, `resolution`, and `movement_amplitude`.
- If the shot version owns a `shot_version_workflows` row with executable API
  JSON, that workflow replaces the bundled profile. The adapter uploads each
  bound `RenderAsset`, patches the slot inputs declared in `bindings_json`,
  applies the managed prompt/seed, and preserves every other node. A stale or
  missing API workflow fails the render with an actionable message.
- The bundled profile remains the fallback for versions that have no stored
  workflow. See `docs/WORKFLOW_SYNC.md` for the round-trip contract.

ComfyUI Cloud API rendering requires a paid subscription. A free-tier API key
passes the `/api/user` health check but `POST /api/prompt` returns `403` with
`API key authentication is not available for free tier accounts`. The adapter
records that provider message on the shot version so the dashboard explains the
failure instead of showing a generic render error. That is why new versions
default to `comfy_router` instead.

New versions use `default_adapter` and `default_workflow_profile` from settings.
When the previous version used a different renderer, the previous prompt is not
copied; the bundled sample prompt is used instead.

`config/development.yaml` defaults to Comfy Router so the dashboard's Render
button exercises the credit-backed path. Other environments keep Mock unless
they opt in, and both Comfy adapters still require a saved `comfyui` integration.

## Backend API

| Route | Response |
|---|---|
| `POST /projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}/render` | `202` `{ message, shot_version }` |
| `GET /projects/{project_uid}/shots/{shot_uid}/versions/{version_uid}` | `{ shot_version }` |

`shot_version` includes status, progress, external job id, error message,
folder reference, and outputs with their linked files. The render endpoint
rejects an unsupported adapter, an in-progress version, and a completed version
with a 422 field error. Routes are local and unauthenticated by design.

The project dashboard posts its Render form to the same route. A browser request
(`Accept: text/html`) gets a `303` back to `/projects/{uid}` and waits up to
`settings.render.wait_for_terminal_ms` for the worker, so a quick render is
visible after the full page reload. A cloud render that takes longer continues
in the worker; refreshing the dashboard shows its final state. A JSON request
keeps the `202` response and returns immediately. The dashboard page itself is
Shell-First: the Stimulus controller only reads `GET /projects/{uid}.json`, and
all mutations are plain form posts followed by a full reload.

The folder itself is visible through the existing Assets routes. A render can
be started and its progress followed with JSON requests; no frontend work is
required for the backend feature.

## Failure and idempotency

- Adapter, fetch, validation, and storage failures are recorded on the version
  as `failed` with `error_message`; the worker does not retry automatically.
- The queue/worker path is idempotent: a completed version is a no-op.
- A render that cannot finish within `timeout_ms` becomes failed.
- Output metadata insertion uses one transaction. If it fails, the files
  written for that attempt are removed.
- Do not hold a database transaction while polling or sleeping.

## Tests

- `tests/models/folders.rs` covers the `Shots/{code}/v{n}` hierarchy.
- `tests/models/files.rs` covers the media-kind folder filter.
- `tests/workers/render.rs` covers the complete Mock render, file storage,
  output/file links, project deletion cleanup, failure recording, and
  completed-version idempotency.
- `tests/workers/comfyui.rs` drives the ComfyUI adapter against a local
  `wiremock` server: upload, submit, poll, fetch, and storage. CI never calls
  the real provider.
- `tests/workers/comfy_router.rs` drives the Router adapter against `wiremock`:
  submit, poll, collect, download, and storage.
- `src/render/comfyui.rs` and `src/render/comfy_router.rs` unit tests cover the
  samples, status mapping, output extraction, and provider errors.
- `tests/models/shots.rs` covers renderer defaults and prompt copying when a
  new version switches renderers.
- `tests/requests/shot_versions.rs` covers trigger, status/show, missing
  records, unsupported adapters, and in-progress/completed rejection.
- `tests/requests/assets.rs` covers the folder JSON `kind` filter.

## Adding a real adapter

1. Implement `RenderAdapter` in `src/render/<name>.rs`; use the ComfyUI adapter
   as the reference for a networked implementation.
2. Add it to `adapter_for` and `supported_keys` in `src/render/mod.rs`.
3. Resolve credentials from the `integrations` row. Do not add a second
   credential store.
4. Store endpoint and free-form tuning in `render_adapter_configs.config_json`.
5. Make `fetch` download result bytes and return them as `RenderArtifact`s;
   the worker stores them with the same `files` path.
6. Add tests that run the worker against `wiremock`; keep live provider checks
   `#[ignore]`d.

A text/LLM adapter is future work: `files` currently accepts only image, audio,
and video, so generated text would need its own artifact and storage contract.
