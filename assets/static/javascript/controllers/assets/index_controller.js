import BasePageController from "lib/page_controller.js"

import { ApiError } from "lib/api.js"
import { formatDate, formatRelativeTime } from "lib/format.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"

/**
 * @typedef {import("../../types/ProjectsResponse").ProjectsResponse} ProjectsResponse
 * @typedef {import("../../types/ProjectListItem").ProjectListItem} ProjectListItem
 */

// Depends on BE: assets::index — GET /assets.json
export default class extends BasePageController {
  static values = {
    ...BasePageController.values,
    assetsUrlTemplate: String,
    projectsUrl: String,
    loginUrl: String,
  }

  renderContent() {
    this.unauthorized = false
    super.renderContent()
  }

  renderError(error) {
    if (error instanceof ApiError && error.status === 401) {
      this.unauthorized = true
      this.contentTarget.innerHTML = this.signInHTML()
      return
    }
    super.renderError(error)
  }

  contentHTML() {
    const projects = this.pageData?.projects ?? []
    if (projects.length === 0) return this.emptyHTML()

    return `
      <section aria-label="${escapeHtml(t("assets-title"))}" class="grid grid-cols-1 gap-4 md:grid-cols-2" data-testid="assets-project-grid">
        ${projects.map((project) => this.cardHTML(project)).join("")}
      </section>
      ${this.paginationHTML()}`
  }

  cardHTML(project) {
    const uid = escapeHtml(project.uid)
    const name = escapeHtml(project.name)
    const logline = project.logline
      ? `<p class="line-clamp-2 text-sm text-muted-foreground">${escapeHtml(project.logline)}</p>`
      : `<p class="text-sm text-muted-foreground">${escapeHtml(t("assets-no-logline"))}</p>`
    const updated = formatRelativeTime(project.updated_at)
    const updatedTitle = formatDate(project.updated_at)

    return `
      <article class="flex flex-col justify-between gap-4 rounded-xl border border-line bg-card p-5 shadow-sm transition-shadow hover:shadow-md" data-testid="assets-project-card">
        <div class="flex flex-col gap-2">
          <div class="flex items-start gap-3">
            <span class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary">
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-5" aria-hidden="true">
                <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z" />
              </svg>
            </span>
            <div class="min-w-0">
              <h2 class="text-lg font-bold text-foreground">${name}</h2>
              ${logline}
            </div>
          </div>
        </div>

        <div class="flex items-center justify-between gap-3 border-t border-line pt-4">
          <span class="text-xs text-muted-foreground" title="${escapeHtml(updatedTitle)}">${escapeHtml(t("assets-updated"))} ${escapeHtml(updated)}</span>
          <a
            href="${escapeHtml(this.assetsUrl(project.uid))}"
            class="inline-flex cursor-pointer items-center gap-1 text-sm font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
            aria-label="${escapeHtml(t("assets-project-open"))} ${name}"
            data-testid="assets-project-open"
          >
            <span>${escapeHtml(t("assets-project-open"))}</span>
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
              <path stroke-linecap="round" stroke-linejoin="round" d="M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3" />
            </svg>
          </a>
        </div>
      </article>`
  }

  paginationHTML() {
    const pagination = this.pageData?.pagination
    if (!pagination || Number(pagination.total_pages ?? 1) <= 1) return ""

    const page = Number(pagination.page ?? 1)
    const totalPages = Number(pagination.total_pages ?? 1)
    const totalItems = Number(pagination.total_items ?? 0)
    const previousDisabled = page <= 1
    const nextDisabled = page >= totalPages
    const buttonClasses =
      "inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-50"

    return `
      <div class="flex flex-col gap-3 rounded-xl border border-line bg-card px-4 py-3 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between" data-testid="assets-pagination">
        <span>${escapeHtml(t("assets-total"))}: ${Number(totalItems)} · ${escapeHtml(t("assets-page"))} ${Number(page)} / ${Number(totalPages)}</span>
        <div class="flex gap-2">
          <button type="button" class="${buttonClasses}" data-action="click->assets--index#previousPage" ${previousDisabled ? "disabled" : ""}>
            ${escapeHtml(t("assets-previous"))}
          </button>
          <button type="button" class="${buttonClasses}" data-action="click->assets--index#nextPage" ${nextDisabled ? "disabled" : ""}>
            ${escapeHtml(t("assets-next"))}
          </button>
        </div>
      </div>`
  }

  emptyHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="assets-empty">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("assets-empty-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("assets-empty-body"))}</p>
        <a href="${escapeHtml(this.projectsUrlValue)}" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="assets-go-projects">
          ${escapeHtml(t("assets-go-projects"))}
        </a>
      </div>`
  }

  signInHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-line bg-card px-6 py-12 text-center" data-testid="assets-sign-in">
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("assets-sign-in-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("assets-sign-in-body"))}</p>
        <a href="${escapeHtml(this.loginUrlValue)}" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="assets-sign-in-link">
          ${escapeHtml(t("assets-sign-in-action"))}
        </a>
      </div>`
  }

  assetsUrl(uid) {
    return this.assetsUrlTemplateValue.replace("{uid}", encodeURIComponent(uid))
  }

  previousPage() {
    const page = Number(this.pageData?.pagination?.page ?? 1)
    if (page > 1) this.load(page - 1)
  }

  nextPage() {
    const pagination = this.pageData?.pagination
    const page = Number(pagination?.page ?? 1)
    if (pagination && page < Number(pagination.total_pages ?? 1)) this.load(page + 1)
  }
}
