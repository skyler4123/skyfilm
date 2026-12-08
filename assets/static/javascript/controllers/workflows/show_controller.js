import BasePageController from "lib/page_controller.js"

import { fetchJson } from "lib/api.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

const FIELD_CLASS =
  "w-full rounded-lg border border-line bg-background px-3 py-2 font-mono text-xs text-foreground placeholder:text-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"

/**
 * Shell-First shot workflow handoff page.
 *
 * Depends on BE: workflows::show — GET .../workflow
 */
export default class extends BasePageController {
  static values = {
    ...BasePageController.values,
    exportUrl: String,
    syncUrl: String,
    seedUrl: String,
    promoteUrl: String,
  }

  async load(page = 1) {
    this.exportLoadedFor = null
    await super.load(page)
  }

  contentHTML() {
    const workflow = this.pageData?.workflow
    if (!workflow) {
      return this.emptyHTML()
    }
    return `
      ${this.statusHTML(workflow)}
      ${this.syncHTML(workflow)}`
  }

  emptyHTML() {
    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-6 shadow-sm">
        <p class="text-sm text-muted-foreground">${escapeHtml(t("workflow-no-workflow"))}</p>
        ${this.seedHTML()}
      </section>`
  }

  statusHTML(workflow) {
    const statusKey = workflow.api_stale
      ? "workflow-status-api-stale"
      : workflow.api_available
        ? "workflow-status-api-ready"
        : workflow.ui_available
          ? "workflow-status-ui-only"
          : "workflow-status-empty"
    const warning = workflow.api_stale || !workflow.api_available
    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-6 shadow-sm">
        <div class="flex flex-wrap items-center gap-2">
          <span class="rounded-full border border-primary/20 bg-primary/10 px-2.5 py-1 text-xs font-semibold text-primary">${escapeHtml(t(statusKey))}</span>
          <span class="rounded-full border border-line px-2.5 py-1 text-xs text-muted-foreground">${escapeHtml(t(`workflow-origin-${workflow.origin}`, workflow.origin))}</span>
          <span class="rounded-full border border-line px-2.5 py-1 text-xs text-muted-foreground">${escapeHtml(t("workflow-adapter"))}: ${escapeHtml(workflow.adapter_key ?? "—")}</span>
        </div>
        ${
          warning
            ? `<p class="rounded-lg border border-warning/20 bg-warning/10 px-3 py-2 text-sm text-warning">${escapeHtml(workflow.api_stale ? t("workflow-stale") : t("workflow-api-missing"))}</p>`
            : ""
        }
        <div class="flex flex-wrap gap-2">
          <a href="${escapeHtml(this.exportUrlValue)}?format=ui" download class="inline-flex cursor-pointer items-center justify-center rounded-lg border border-line bg-card px-3 py-2 text-sm font-medium text-foreground hover:bg-muted">${escapeHtml(t("workflow-export-ui"))}</a>
          <a href="${escapeHtml(this.exportUrlValue)}?format=api" download class="inline-flex cursor-pointer items-center justify-center rounded-lg border border-line bg-card px-3 py-2 text-sm font-medium text-foreground hover:bg-muted">${escapeHtml(t("workflow-export-api"))}</a>
        </div>
        <div class="flex flex-wrap gap-2">
          ${this.seedHTML()}
          <button type="button" class="cursor-pointer rounded-lg border border-line px-3 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->workflows--show#promote" data-testid="workflow-promote">${escapeHtml(t("workflow-promote"))}</button>
        </div>
      </section>`
  }

  seedHTML() {
    return `
      <div class="flex flex-wrap gap-2">
        <button type="button" class="cursor-pointer rounded-lg border border-line px-3 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->workflows--show#seed" data-source="bundled" data-testid="workflow-seed-bundled">${escapeHtml(t("workflow-seed-bundled"))}</button>
        <button type="button" class="cursor-pointer rounded-lg border border-line px-3 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->workflows--show#seed" data-source="scene" data-testid="workflow-seed-scene">${escapeHtml(t("workflow-seed-scene"))}</button>
      </div>`
  }

  syncHTML(workflow) {
    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-6 shadow-sm">
        <form class="flex flex-col gap-5" data-action="submit->workflows--show#sync" data-testid="workflow-sync-form">
          ${this.jsonField("ui", "workflow-ui-json", true)}
          ${this.jsonField("api", "workflow-api-json", true)}
          ${this.jsonField("bindings", "workflow-bindings-json", true)}
          <div class="flex justify-end border-t border-line pt-4">
            <button type="submit" class="cursor-pointer rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90" data-testid="workflow-sync">${escapeHtml(t("workflow-sync"))}</button>
          </div>
        </form>
      </section>`
  }

  jsonField(target, labelKey, enabled) {
    return `
      <label class="flex flex-col gap-1.5">
        <span class="flex items-center justify-between gap-2">
          <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t(labelKey))}</span>
          ${
            enabled
              ? `<span class="inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-primary"><input type="file" accept="application/json,.json" class="sr-only" data-action="change->workflows--show#loadFile" data-target="${target}">${escapeHtml(t("workflow-load-file"))}</span>`
              : ""
          }
        </span>
        <textarea name="${target}_json" rows="8" class="${FIELD_CLASS}" data-workflow-json="${target}" data-testid="workflow-${target}-json"></textarea>
      </label>`
  }

  afterRender() {
    const workflow = this.pageData?.workflow
    if (!workflow || this.exportLoadedFor === workflow.uid) return
    this.exportLoadedFor = workflow.uid
    this.fillExports(workflow)
  }

  async fillExports(workflow) {
    const fill = (target, value) => {
      const field = this.element.querySelector(`[data-workflow-json="${target}"]`)
      if (field) field.value = JSON.stringify(value, null, 2)
    }
    try {
      if (workflow.ui_available) {
        fill("ui", await fetchJson(`${this.exportUrlValue}?format=ui`))
      }
      if (workflow.api_available) {
        fill("api", await fetchJson(`${this.exportUrlValue}?format=api`))
      }
    } catch (error) {
      // Downloads still work; don't block the form if prefilling fails.
    }
    if (workflow.bindings && Object.keys(workflow.bindings).length > 0) {
      const field = this.element.querySelector('[data-workflow-json="bindings"]')
      if (field) field.value = JSON.stringify(workflow.bindings, null, 2)
    }
  }

  async sync(event) {
    event.preventDefault()
    const form = event.currentTarget
    const value = (name) => {
      const field = form.elements.namedItem(name)
      return field?.value?.trim() ?? ""
    }
    let ui
    let api
    let bindings
    try {
      const uiText = value("ui_json")
      const apiText = value("api_json")
      const bindingsText = value("bindings_json")
      ui = uiText ? JSON.parse(uiText) : null
      api = apiText ? JSON.parse(apiText) : null
      bindings = bindingsText ? JSON.parse(bindingsText) : null
    } catch (error) {
      showToast(t("workflow-json-invalid"), "danger")
      return
    }
    try {
      const response = await fetchJson(this.syncUrlValue, {
        method: "POST",
        body: JSON.stringify({
          ui_workflow_json: ui,
          api_workflow_json: api,
          bindings_json: bindings,
        }),
      })
      this.pageData = { workflow: response.workflow }
      showToast(t("workflow-toast-synced"))
      this.exportLoadedFor = null
      this.renderContent()
      this.afterRender()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async promote() {
    try {
      const response = await fetchJson(this.promoteUrlValue, {
        method: "POST",
        body: JSON.stringify({}),
      })
      this.pageData = { workflow: response.workflow }
      showToast(t("workflow-toast-promoted"))
      this.exportLoadedFor = null
      this.renderContent()
      this.afterRender()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async seed(event) {
    const source = event.currentTarget.dataset.source
    try {
      const response = await fetchJson(this.seedUrlValue, {
        method: "POST",
        body: JSON.stringify({ source }),
      })
      this.pageData = { workflow: response.workflow }
      showToast(t("workflow-toast-seeded"))
      this.exportLoadedFor = null
      this.renderContent()
      this.afterRender()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async loadFile(event) {
    const input = event.currentTarget
    const file = input.files?.[0]
    const target = input.dataset.target
    if (!file || !target) return
    const field = this.element.querySelector(`[data-workflow-json="${target}"]`)
    if (field) field.value = await file.text()
    input.value = ""
  }

  errorMessage(error) {
    const errors = error?.payload?.errors
    if (Array.isArray(errors) && errors.length > 0) {
      return errors.map((item) => item.message || item.code).join("; ")
    }
    return t("workflow-toast-error")
  }
}
