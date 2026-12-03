import { Controller } from "@hotwired/stimulus"

import { fetchJson } from "../lib/api.js"
import { escapeHtml } from "../lib/html.js"
import { t } from "../lib/i18n.js"

/**
 * Fetches a page's JSON contract and composes the content target.
 *
 * The Tera shell owns the layout, title, action, and skeleton. A page
 * controller extends this and implements contentHTML(); it must escape every
 * user value it interpolates.
 */
export default class extends Controller {
  static targets = ["content"]
  static values = { jsonUrl: String }

  connect() {
    this.load()
  }

  disconnect() {
    this.abort?.abort()
  }

  async load(page = 1) {
    if (!this.hasContentTarget || !this.jsonUrlValue) return

    this.abort?.abort()
    this.abort = new AbortController()
    this.page = page
    this.setBusy(true)

    try {
      const data = await fetchJson(this.fetchUrl(page), { signal: this.abort.signal })
      if (!this.element.isConnected) return

      this.pageData = data
      this.renderContent()
      this.afterRender()
    } catch (error) {
      if (error.name === "AbortError") return
      this.renderError(error)
    } finally {
      if (this.element.isConnected) this.setBusy(false)
    }
  }

  fetchUrl(page) {
    const url = new URL(this.jsonUrlValue, window.location.origin)
    if (page > 1) url.searchParams.set("page", String(page))
    return url
  }

  setBusy(busy) {
    if (this.hasContentTarget) {
      this.contentTarget.setAttribute("aria-busy", String(busy))
    }
  }

  renderContent() {
    this.contentTarget.innerHTML = this.contentHTML()
  }

  contentHTML() {
    return ""
  }

  afterRender() {}

  renderError(error) {
    this.contentTarget.innerHTML = this.errorHTML(error)
    this.afterRender()
  }

  errorHTML(error) {
    return `
      <div class="flex flex-col items-center justify-center gap-3 rounded-xl border border-line bg-card p-8 text-center">
        <p class="text-sm text-danger">${escapeHtml(t("common-error"))}</p>
        <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->${this.identifier}#retry">
          ${escapeHtml(t("common-retry"))}
        </button>
      </div>`
  }

  retry() {
    this.load(this.page ?? 1)
  }
}
