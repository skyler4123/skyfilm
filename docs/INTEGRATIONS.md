# Integrations

Integrations are app-level connections to external services. The first
provider is **ComfyUI Cloud**; the module is provider-agnostic so future render
clouds and other services can use the same page and persistence.

This document is the contract for `src/integrations/`,
`src/models/integrations.rs`, `src/controllers/integrations.rs`, and the
`/integrations` Shell-First page.

## Two settings concepts

Skyfilm keeps provider connections separate from renderer tuning:

| Table | Meaning |
|---|---|
| `integrations` | One global provider connection: provider, endpoint, credentials, health |
| `render_adapter_configs` | Per-project or global renderer tuning: workflow profile, model, fail/delay, etc. |

The ComfyUI render adapter resolves credentials from the global integration
and tuning from the matching render adapter config. The
integrations page does **not** submit render jobs.

## Data model

One row per provider, enforced by a unique index on `provider_key`.

| Column | Meaning |
|---|---|
| `uid` | Public id |
| `provider_key` | `comfyui`, future provider keys |
| `endpoint_url` | Provider base URL; falls back to the provider default |
| `credentials_json` | Secret fields, e.g. `{ "api_key": "..." }` |
| `config_json` | Non-secret provider fields |
| `enabled` | Disabled connections are ignored by consumers |
| `last_health_status` | `ok` or `error` |
| `last_health_message` | Stable translation code, never provider response text |
| `last_health_checked_at` | Last manual check |
| `created_at`, `updated_at` | Timestamps |

Changing the endpoint or any credential clears the previous health result.
Saving only `enabled` leaves the key and health state intact.

## Secrets

- API keys are stored in the local SQLite database. Skyfilm is a single-user,
  local-first app; the database file is the trust boundary for this stage.
- The full key is never returned by `/integrations.json`, never rendered into
  the shell, and never logged.
- The page shows only the last four characters of a saved secret.
- A blank secret input on save means "keep the existing key". Deleting the
  connection removes it.
- Do not put a key in a URL. Endpoint validation rejects userinfo, query
  strings, and fragments.
- `.env` is git-ignored. `COMFYUI`, `RUNCOMFY`, and `RUNCOMFY_DEPLOYMENT_ID`
  are developer conveniences for the manual live checks; the app never reads
  them at runtime.
- CI never calls the real provider. Mocked tests cover the connection path.
- This local stage validates the endpoint scheme but does not run Loco's
  outbound address guard. The interface is one operator's machine, so private
  or self-hosted endpoints are allowed. If Skyfilm becomes multi-user, add an
  allowlist or `loco_rs::net::OutboundGuard` here.

If at-rest encryption becomes a requirement, add it here, not by scattering
crypto into the controller.

## Provider contract

`src/integrations/provider.rs` defines `IntegrationProvider`:

```rust
#[async_trait]
pub trait IntegrationProvider: Send + Sync {
    fn metadata(&self) -> ProviderMetadata;
    fn credential_fields(&self) -> Vec<CredentialField>;
    async fn test_connection(
        &self,
        timeout: Duration,
        connection: &IntegrationConnection,
    ) -> Result<ConnectionReport>;
}
```

- `ProviderMetadata` carries the provider key plus Fluent keys for the name and
  description, documentation and get-key URLs, the default endpoint, and
  whether the endpoint is required.
- `CredentialField` declares how the generic form renders a field: secret or
  not, required, label/help/placeholder keys.
- `IntegrationConnection` carries the endpoint and the resolved maps. It
  deliberately does not implement `Debug`.
- `ConnectionReport` is either `ok` or `error` with a stable message code.

Registry functions live in `src/integrations/mod.rs`:
`all_providers`, `provider_for`, and `supported_keys`.

## ComfyUI Cloud

- Base URL: `https://cloud.comfy.org`
- Auth: `X-API-Key`
- Health check: `GET /api/user`
- A successful check returns `200` with an active account.
- `401` → `invalid_key`
- `402` → `insufficient_credits`
- `403` → `forbidden`
- `429` → `inactive_subscription`
- Timeout → `timeout`
- Connection failure → `unreachable`
- Other non-success → `http_error` / `provider_error`

The provider does not copy response bodies into the stored health message.

The health check proves the key and account status only. ComfyUI free-tier keys
can pass `/api/user` while `POST /api/prompt` returns `403`
(`API key authentication is not available for free tier accounts`). Comfy Cloud
workflow rendering requires a paid subscription; the render error carries the
provider's message. The same key also authenticates **Comfy Router** at
`https://api.comfy.org`, which is pay-per-use and draws from the workspace's
prepaid credit balance without a Cloud subscription. The Router render adapter
uses that key against the Router base URL; the integration endpoint remains the
Cloud endpoint.

## RunComfy

- Base URL: `https://api.runcomfy.net`
- Auth: `Authorization: Bearer <api_key>`
- Connection fields: the API key (secret) and a **deployment ID** (non-secret
  config, required) identifying the serverless deployment in the account.
- Health check, in order:
  1. `GET /prod/v2/balance` — proves the key. A zero balance is a normal
     response, not an error; the balance value itself is never stored or shown.
  2. `GET /prod/v2/deployments/{deployment_id}` — proves the deployment
     exists and is accessible with the key. Its status (`standby`) and
     enabled state do not gate health.
- `401` → `invalid_key`
- `403` → `forbidden`
- `404` on the deployment → `deployment_not_found`
- Missing deployment ID → `missing_deployment_id`
- Timeout → `timeout`
- Connection failure → `unreachable`
- Other non-success → `http_error` / `provider_error`

The provider does not copy response bodies into the stored health message.
RunComfy has no render adapter yet; this provider only adds the connection
to the integrations page.

## Routes

| Route | Response |
|---|---|
| `GET /integrations` | Shell-First HTML; no records or secrets |
| `GET /integrations.json` | Provider metadata plus masked connection state |
| `PUT /integrations/{provider_key}` | Create/update connection |
| `POST /integrations/{provider_key}/test` | Test saved config, persist health |
| `DELETE /integrations/{provider_key}` | Remove connection |

Routes have no auth or owner scope. Unknown providers return
404; validation errors use the stable 422 `{ errors: [{ field, code }] }`
envelope.

Connection failures are a successful HTTP response. The response carries
`message` plus the updated integration so the page can show a danger toast and
the persisted health state.

## Page

- `assets/views/integrations/index.html` is the shell.
- `assets/static/javascript/controllers/integrations/index_controller.js`
  extends `lib/page_controller.js` and renders provider cards from JSON.
- Fields are generated from provider metadata, so adding a provider does not
  require a new hand-written form.
- Save persists; Test uses the saved configuration. The test button is disabled
  until the connection is configured.
- Loading, empty, and error states are required.

## Tests

- `tests/models/integrations.rs` covers upsert, credential merge, health reset,
  global listing, validation, and deletion.
- `tests/requests/integrations.rs` covers the shell and JSON secret boundary,
  save/test/update/delete, `X-API-Key` matching, 401/429/unreachable mapping,
  and validation. It uses a local `wiremock` server; CI has no network
  dependency.
- `tests/system/integrations.rs` drives the real page against a local mock
  server: save, test, mask, and remove.
- `tests/requests/integrations.rs::comfyui_live_connection_check` is
  `#[ignore]`d. It is the manual live check:

  ```sh
  set -a; . ./.env; set +a
  cargo test --test mod comfyui_live -- --ignored
  cargo test --test mod runcomfy_live -- --ignored
  ```

  Never add a live check to the default test path.

## Adding a provider

1. Implement `IntegrationProvider` in `src/integrations/<name>.rs`.
2. Register it in `all_providers`.
3. Add Fluent keys for the provider name, description, and any field labels,
   help, and placeholders, then add the client-rendered keys to the
   `client-i18n` block in `assets/views/integrations/index.html`.
4. Add provider metadata and network tests with `wiremock`.
5. If the provider renders, add its render adapter separately and document how
   it resolves this integration's credentials.
