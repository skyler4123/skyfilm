import BasePageController from "lib/page_controller.js"

import { ApiError, fetchJson } from "lib/api.js"
import { formatRelativeTime } from "lib/format.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

/**
 * @typedef {import("../../types/IntegrationsResponse").IntegrationsResponse} IntegrationsResponse
 * @typedef {import("../../types/IntegrationProviderView").IntegrationProviderView} IntegrationProviderView
 * @typedef {import("../../types/IntegrationSummary").IntegrationSummary} IntegrationSummary
 * @typedef {import("../../types/IntegrationCredentialFieldView").IntegrationCredentialFieldView} IntegrationCredentialFieldView
 * @typedef {import("../../types/IntegrationMutationResponse").IntegrationMutationResponse} IntegrationMutationResponse
 * @typedef {import("../../types/IntegrationHealthResponse").IntegrationHealthResponse} IntegrationHealthResponse
 */

const STATUS_STYLES = {
  ok: {
    classes: "border-success/20 bg-success/10 text-success",
    dot: "bg-success",
    label: "integrations-status-ok",
  },
  error: {
    classes: "border-danger/20 bg-danger/10 text-danger",
    dot: "bg-danger",
    label: "integrations-status-error",
  },
  untested: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
    label: "integrations-status-untested",
  },
  unconfigured: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
    label: "integrations-status-not-configured",
  },
  disabled: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
    label: "integrations-status-disabled",
  },
}

/**
 * Integrations page: provider cards, save, test, and remove.
 *
 * // Depends on BE: integrations::index — GET /integrations.json
 */
export default class extends BasePageController {
  static targets = [
    ...BasePageController.targets,
    "deleteDialog",
    "deleteName",
    "deleteButton",
  ]
  static values = {
    ...BasePageController.values,
    saveUrlTemplate: String,
    testUrlTemplate: String,
    loginUrl: String,
  }

  connect() {
    this.unauthorized = false
    this.pendingRemoveProvider = null
    super.connect()
  }

  disconnect() {
    super.disconnect()
    this.mutationAbort?.abort()
  }

  renderContent() {
    this.unauthorized = false
    super.renderContent()
  }

  renderError(error) {
    if (error instanceof ApiError && error.status === 401) {
      this.unauthorized = true
      this.contentTarget.innerHTML = this.signInHTML()
      this.afterRender()
      return
    }

    super.renderError(error)
  }

  contentHTML() {
    const providers = this.pageData?.providers ?? []
    if (providers.length === 0) return this.emptyHTML()

    return providers.map((provider) => this.cardHTML(provider)).join("")
  }

  cardHTML(provider) {
    const key = escapeHtml(provider.key)
    const integration = provider.integration
    const configured = Boolean(integration?.configured)
    const enabled = integration ? integration.enabled : true
    const name = escapeHtml(t(provider.name_key, provider.key))
    const description = escapeHtml(t(provider.description_key, ""))
    const endpoint = escapeHtml(integration?.endpoint_url ?? provider.default_endpoint)
    const testDisabled = configured ? "" : "disabled"

    return `
      <article class="rounded-xl border border-line bg-card p-6 shadow-sm" data-testid="integration-card-${key}">
        <header class="flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between">
          <div class="flex min-w-0 items-start gap-3">
            <span class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary">
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-5" aria-hidden="true">
                <path stroke-linecap="round" stroke-linejoin="round" d="M13.19 8.688a4.5 4.5 0 0 1 1.242 7.244l-4.5 4.5a4.5 4.5 0 0 1-6.364-6.364l1.757-1.757m13.35-.622 1.757-1.757a4.5 4.5 0 0 0-6.364-6.364l-4.5 4.5a4.5 4.5 0 0 0 1.242 7.244" />
              </svg>
            </span>
            <div class="min-w-0">
              <h2 class="text-lg font-bold text-foreground">${name}</h2>
              <p class="mt-1 text-sm text-muted-foreground">${description}</p>
            </div>
          </div>
          <div class="flex shrink-0 flex-col items-start gap-1 sm:items-end">
            ${this.statusBadge(provider)}
            <span class="text-xs text-muted-foreground">${this.healthHTML(provider)}</span>
          </div>
        </header>

        <div class="mt-4 flex flex-wrap items-center gap-4 text-sm">
          <a href="${escapeHtml(provider.docs_url)}" target="_blank" rel="noopener noreferrer" class="cursor-pointer text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="integration-docs-${key}">
            ${escapeHtml(t("integrations-docs"))}
          </a>
          ${
            provider.api_key_url
              ? `<a href="${escapeHtml(provider.api_key_url)}" target="_blank" rel="noopener noreferrer" class="cursor-pointer text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="integration-get-key-${key}">
                  ${escapeHtml(t("integrations-get-key"))}
                </a>`
              : ""
          }
        </div>

        <form class="mt-6 space-y-4" data-action="submit->integrations--index#save" data-provider-key="${key}" data-testid="integration-form-${key}">
          ${provider.requires_endpoint ? this.endpointFieldHTML(provider, endpoint) : ""}
          ${provider.credential_fields.map((field) => this.credentialFieldHTML(provider, field, integration)).join("")}

          <div class="hidden rounded-lg border border-danger/20 bg-danger/10 p-3 text-sm text-danger" role="alert" data-integration-errors data-testid="integration-form-errors-${key}"></div>

          <div class="flex flex-col gap-3 border-t border-line pt-4 sm:flex-row sm:items-center sm:justify-between">
            <label class="inline-flex cursor-pointer items-center gap-2 text-sm text-foreground">
              <input type="checkbox" name="enabled" class="size-4 cursor-pointer accent-primary" ${enabled ? "checked" : ""}>
              <span>${escapeHtml(t("integrations-enabled"))}</span>
            </label>

            <div class="flex flex-wrap items-center gap-2">
              ${
                configured
                  ? `<button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-danger/20 bg-danger/10 px-4 py-2 text-sm font-medium text-danger hover:bg-danger/20 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger" data-action="click->integrations--index#confirmRemove" data-provider-key="${key}" data-testid="integration-remove-${key}">
                      ${escapeHtml(t("integrations-remove"))}
                    </button>`
                  : ""
              }
              <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-50" data-action="click->integrations--index#test" data-provider-key="${key}" ${testDisabled} data-testid="integration-test-${key}">
                ${escapeHtml(t("integrations-test"))}
              </button>
              <button type="submit" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-50" data-testid="integration-save-${key}">
                ${escapeHtml(t("integrations-save"))}
              </button>
            </div>
          </div>

          <p class="text-xs text-muted-foreground">${escapeHtml(t("integrations-test-saved-hint"))}</p>
        </form>
      </article>`
  }

  endpointFieldHTML(provider, endpoint) {
    const id = `integration-${provider.key}-endpoint`
    return `
      <div class="space-y-1.5">
        <label for="${id}" class="text-sm font-medium text-foreground">${escapeHtml(t("integrations-field-endpoint"))}</label>
        <input
          id="${id}"
          name="endpoint_url"
          type="url"
          required
          value="${endpoint}"
          class="w-full rounded-lg border border-line bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-primary"
          data-testid="integration-endpoint-${escapeHtml(provider.key)}"
        >
        <p class="text-xs text-muted-foreground">${escapeHtml(t("integrations-field-endpoint-help"))}</p>
        <p class="hidden text-xs text-danger" data-field-error="endpoint_url"></p>
      </div>`
  }

  credentialFieldHTML(provider, field, integration) {
    const state = integration?.credentials?.find((credential) => credential.key === field.key)
    const configured = Boolean(state?.configured)
    const isSecret = field.kind === "secret"
    const value = isSecret ? "" : state?.value ?? ""
    const required = field.required && !configured
    const type = isSecret ? "password" : field.kind === "url" ? "url" : "text"
    const id = `integration-${provider.key}-${field.key}`
    const placeholder = isSecret
      ? state?.hint
        ? `${t("integrations-key-ending-in")} ${state.hint}`
        : configured
          ? t("integrations-key-saved")
          : t(field.placeholder_key, "")
      : ""
    const help = field.help_key ? `<p class="text-xs text-muted-foreground">${escapeHtml(t(field.help_key))}</p>` : ""
    const saved = isSecret && configured
      ? `<p class="text-xs text-muted-foreground" data-testid="integration-key-saved-${escapeHtml(provider.key)}">${escapeHtml(t("integrations-key-saved"))}${state.hint ? ` · ${escapeHtml(t("integrations-key-ending-in"))} ${escapeHtml(state.hint)}` : ""}</p>`
      : ""

    return `
      <div class="space-y-1.5">
        <label for="${id}" class="text-sm font-medium text-foreground">${escapeHtml(t(field.label_key, field.key))}</label>
        <input
          id="${id}"
          name="${escapeHtml(field.key)}"
          type="${type}"
          ${required ? "required" : ""}
          autocomplete="${isSecret ? "new-password" : "off"}"
          value="${escapeHtml(value)}"
          placeholder="${escapeHtml(placeholder)}"
          class="w-full rounded-lg border border-line bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-primary"
          data-testid="integration-field-${escapeHtml(provider.key)}-${escapeHtml(field.key)}"
        >
        ${help}
        ${saved}
        <p class="hidden text-xs text-danger" data-field-error="${escapeHtml(field.key)}"></p>
      </div>`
  }

  statusBadge(provider) {
    const status = this.statusFor(provider)
    return `
      <span class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${status.classes}" data-testid="integration-status-${escapeHtml(provider.key)}">
        <span class="size-1.5 rounded-full ${status.dot}" aria-hidden="true"></span>
        ${escapeHtml(t(status.label))}
      </span>`
  }

  healthHTML(provider) {
    const integration = provider.integration
    if (!integration) return escapeHtml(t("integrations-never-checked"))

    const checked = integration.last_health_checked_at
      ? `${t("integrations-last-checked")} ${formatRelativeTime(integration.last_health_checked_at)}`
      : t("integrations-never-checked")
    const message =
      integration.last_health_status === "error" && integration.last_health_message
        ? t(
            `integrations-health-${integration.last_health_message}`,
            t("integrations-health-error"),
          )
        : ""
    const tone =
      integration.last_health_status === "error" ? "text-danger" : "text-muted-foreground"
    return `<span class="${tone}">${escapeHtml(checked)}${message ? ` · ${escapeHtml(message)}` : ""}</span>`
  }

  statusFor(provider) {
    const integration = provider.integration
    if (!integration?.configured) return STATUS_STYLES.unconfigured
    if (!integration.enabled) return STATUS_STYLES.disabled
    if (integration.last_health_status === "ok") return STATUS_STYLES.ok
    if (integration.last_health_status === "error") return STATUS_STYLES.error
    return STATUS_STYLES.untested
  }

  emptyHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="integrations-empty">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="M13.19 8.688a4.5 4.5 0 0 1 1.242 7.244l-4.5 4.5a4.5 4.5 0 0 1-6.364-6.364l1.757-1.757m13.35-.622 1.757-1.757a4.5 4.5 0 0 0-6.364-6.364l-4.5 4.5a4.5 4.5 0 0 0 1.242 7.244" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("integrations-empty-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("integrations-empty-body"))}</p>
      </div>`
  }

  signInHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-line bg-card px-6 py-12 text-center" data-testid="integrations-sign-in">
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("integrations-sign-in-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("integrations-sign-in-body"))}</p>
        <a href="${escapeHtml(this.loginUrlValue)}" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="integrations-sign-in-link">
          ${escapeHtml(t("integrations-sign-in-action"))}
        </a>
      </div>`
  }

  async save(event) {
    event.preventDefault()
    const form = event.currentTarget
    const providerKey = form.dataset.providerKey
    if (!providerKey || !form.reportValidity()) return

    this.clearFormErrors(form)
    const submit = form.querySelector("button[type='submit']")
    const originalLabel = submit?.textContent
    if (submit) {
      submit.disabled = true
      submit.textContent = t("integrations-saving")
    }

    try {
      const result = await fetchJson(this.saveUrl(providerKey), {
        method: "PUT",
        body: JSON.stringify(this.formPayload(form, providerKey)),
        signal: this.mutationSignal(),
      })
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 422) {
        this.showFormErrors(form, error.payload?.errors ?? [])
        return
      }
      if (error instanceof ApiError && error.status === 401) {
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("integrations-toast-save-error"), "danger")
    } finally {
      if (submit?.isConnected) {
        submit.disabled = false
        submit.textContent = originalLabel
      }
    }
  }

  async test(event) {
    const button = event.currentTarget
    const providerKey = button.dataset.providerKey
    if (!providerKey) return

    const originalLabel = button.textContent
    button.disabled = true
    button.textContent = t("integrations-testing")

    try {
      const result = await fetchJson(this.testUrl(providerKey), {
        method: "POST",
        body: JSON.stringify({}),
        signal: this.mutationSignal(),
      })
      const tone = result.integration?.last_health_status === "ok" ? "success" : "danger"
      showToast(t(result.message, result.message), tone)
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 401) {
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("integrations-toast-test-error"), "danger")
    } finally {
      if (button.isConnected) {
        button.disabled = false
        button.textContent = originalLabel
      }
    }
  }

  confirmRemove(event) {
    const providerKey = event.currentTarget.dataset.providerKey
    const provider = this.providerFor(providerKey)
    if (!provider) return

    this.pendingRemoveProvider = providerKey
    this.deleteNameTarget.textContent = t(provider.name_key, provider.key)
    if (!this.deleteDialogTarget.open) this.deleteDialogTarget.showModal()
  }

  closeDeleteDialog() {
    if (this.hasDeleteDialogTarget && this.deleteDialogTarget.open) {
      this.deleteDialogTarget.close()
    }
  }

  async removeConnection() {
    const providerKey = this.pendingRemoveProvider
    if (!providerKey) return

    this.deleteButtonTarget.disabled = true
    try {
      const result = await fetchJson(this.saveUrl(providerKey), {
        method: "DELETE",
        signal: this.mutationSignal(),
      })
      this.closeDeleteDialog()
      this.pendingRemoveProvider = null
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 401) {
        this.closeDeleteDialog()
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("integrations-toast-remove-error"), "danger")
    } finally {
      if (this.hasDeleteButtonTarget) this.deleteButtonTarget.disabled = false
    }
  }

  formPayload(form, providerKey) {
    const provider = this.providerFor(providerKey)
    const payload = {
      endpoint_url: form.querySelector("[name='endpoint_url']")?.value.trim() || null,
      enabled: form.querySelector("[name='enabled']")?.checked ?? true,
      credentials: {},
      config: {},
    }

    for (const field of provider?.credential_fields ?? []) {
      const input = form.querySelector(`[name='${field.key}']`)
      if (!input) continue
      const value = input.value.trim()
      if (field.kind === "secret") {
        if (value) payload.credentials[field.key] = value
      } else {
        payload.config[field.key] = value
      }
    }

    return payload
  }

  providerFor(providerKey) {
    return (this.pageData?.providers ?? []).find((provider) => provider.key === providerKey)
  }

  saveUrl(providerKey) {
    return this.saveUrlTemplateValue.replace("{provider_key}", encodeURIComponent(providerKey))
  }

  testUrl(providerKey) {
    return this.testUrlTemplateValue.replace("{provider_key}", encodeURIComponent(providerKey))
  }

  mutationSignal() {
    this.mutationAbort?.abort()
    this.mutationAbort = new AbortController()
    return this.mutationAbort.signal
  }

  showFormErrors(form, errors) {
    this.clearFormErrors(form)

    const summary = form.querySelector("[data-integration-errors]")
    if (summary) {
      const messages = errors.length
        ? errors
            .map((error) => `<li>${escapeHtml(this.errorMessage(error))}</li>`)
            .join("")
        : `<li>${escapeHtml(t("integrations-errors-generic"))}</li>`
      summary.innerHTML = `<ul class="list-disc space-y-1 pl-5">${messages}</ul>`
      summary.classList.remove("hidden")
    }

    for (const error of errors) {
      const target = Array.from(form.querySelectorAll("[data-field-error]")).find(
        (element) => element.dataset.fieldError === error.field,
      )
      if (!target) continue
      target.textContent = this.errorMessage(error)
      target.classList.remove("hidden")

      const input = form.querySelector(`[name='${error.field}']`)
      input?.setAttribute("aria-invalid", "true")
    }
  }

  clearFormErrors(form) {
    const summary = form.querySelector("[data-integration-errors]")
    if (summary) {
      summary.innerHTML = ""
      summary.classList.add("hidden")
    }

    for (const target of form.querySelectorAll("[data-field-error]")) {
      target.textContent = ""
      target.classList.add("hidden")
    }
    for (const input of form.querySelectorAll("[aria-invalid='true']")) {
      input.removeAttribute("aria-invalid")
    }
  }

  errorMessage(error) {
    const specific = `integrations-errors-${error.field}-${error.code}`
    const generic = `integrations-errors-${error.code}`
    return t(specific, t(generic, t("integrations-errors-generic")))
  }
}
