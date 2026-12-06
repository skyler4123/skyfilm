import BasePageController from "lib/page_controller.js"

import { ApiError, fetchJson } from "lib/api.js"
import {
  formatAspectRatio,
  formatDate,
  formatFps,
  formatNumber,
  formatRelativeTime,
} from "lib/format.js"
import { escapeHtml } from "lib/html.js"
import { t, tPlural } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

/**
 * @typedef {import("../../types/ProjectsResponse").ProjectsResponse} ProjectsResponse
 * @typedef {import("../../types/ProjectListItem").ProjectListItem} ProjectListItem
 * @typedef {import("../../types/ProjectEnvelope").ProjectEnvelope} ProjectEnvelope
 * @typedef {import("../../types/ProjectMutationResponse").ProjectMutationResponse} ProjectMutationResponse
 */

const STATUS_STYLES = {
  draft: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
  },
  active: {
    classes: "border-info/20 bg-info/10 text-info",
    dot: "bg-info",
  },
  archived: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
  },
}

const TAB_ACTIVE_CLASSES = ["bg-card", "text-foreground", "shadow-sm"]
const TAB_INACTIVE_CLASSES = ["text-muted-foreground", "hover:text-foreground"]

export default class extends BasePageController {
  static targets = [
    ...BasePageController.targets,
    "newButton",
    "toolbar",
    "searchInput",
    "sortSelect",
    "dialog",
    "form",
    "dialogTitle",
    "dialogDeleteButton",
    "formErrors",
    "nameInput",
    "loglineInput",
    "statusSelect",
    "saveButton",
    "deleteDialog",
    "deleteName",
    "deleteButton",
  ]
  static values = {
    ...BasePageController.values,
    memberUrlTemplate: String,
    projectUrlTemplate: String,
    assetsUrlTemplate: String,
    loginUrl: String,
  }

  connect() {
    this.unauthorized = false
    this.mode = "create"
    this.editingUid = null
    this.statusFilter = "all"
    this.searchTimer = null
    super.connect()
  }

  disconnect() {
    window.clearTimeout(this.searchTimer)
    super.disconnect()
    this.mutationAbort?.abort()
  }

  fetchUrl(page) {
    const url = new URL(this.jsonUrlValue, window.location.origin)
    if (page > 1) url.searchParams.set("page", String(page))

    if (this.statusFilter !== "all") {
      url.searchParams.set("status", this.statusFilter)
    }

    const search = this.hasSearchInputTarget ? this.searchInputTarget.value.trim() : ""
    if (search) url.searchParams.set("q", search)

    const sort = this.hasSortSelectTarget ? this.sortSelectTarget.value : "recent"
    if (sort && sort !== "recent") url.searchParams.set("sort", sort)

    return url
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

  afterRender() {
    if (this.hasNewButtonTarget) {
      this.newButtonTarget.disabled = this.unauthorized || !this.pageData
      this.newButtonTarget.hidden = this.unauthorized
    }
    if (this.hasToolbarTarget) {
      this.toolbarTarget.hidden = this.unauthorized
    }

    this.updateCounts()
    this.updateTabState()
  }

  contentHTML() {
    const projects = this.pageData?.projects ?? []
    if (projects.length === 0) {
      const totalProjects = Number(this.pageData?.counts?.all ?? 0)
      return totalProjects === 0 ? this.emptyHTML() : this.noMatchesHTML()
    }

    return `
      <section aria-label="${escapeHtml(t("projects-title"))}" class="grid grid-cols-1 items-stretch gap-6 md:grid-cols-2 xl:grid-cols-3" data-testid="projects-grid">
        ${projects.map((project) => this.cardHTML(project)).join("")}
      </section>
      ${this.paginationHTML()}`
  }

  cardHTML(project) {
    const uid = escapeHtml(project.uid)
    const name = escapeHtml(project.name)
    const initial = escapeHtml((project.name || "?").trim().charAt(0).toUpperCase() || "?")
    const logline = project.logline
      ? `<p class="line-clamp-2 text-pretty text-sm text-muted-foreground">${escapeHtml(project.logline)}</p>`
      : `<p class="text-sm text-muted-foreground">${escapeHtml(t("projects-no-logline"))}</p>`

    const meta = [
      formatAspectRatio(Number(project.default_width), Number(project.default_height)),
      formatFps(Number(project.default_fps)),
    ]
      .filter(Boolean)
      .join(" · ")

    const sceneCount = Math.max(0, Number(project.scene_count) || 0)
    const shotCount = Math.max(0, Number(project.shot_count) || 0)
    const completedShots = Math.min(
      Math.max(0, Number(project.completed_shot_count) || 0),
      shotCount,
    )
    const percent = shotCount > 0 ? Math.round((completedShots / shotCount) * 100) : 0
    const progressColor = percent >= 100 && shotCount > 0 ? "bg-success" : "bg-primary"
    const sceneLabel = `${formatNumber(sceneCount)} ${tPlural("projects-scenes", sceneCount)}`
    const shotLabel = `${formatNumber(shotCount)} ${tPlural("projects-shots", shotCount)}`
    const updated = formatRelativeTime(project.updated_at)
    const updatedTitle = formatDate(project.updated_at)

    return `
      <article class="flex h-full flex-col justify-between gap-4 rounded-xl border border-line bg-card p-4 shadow-sm transition-shadow hover:shadow-md" data-project-uid="${uid}" data-testid="project-card">
        <div class="flex flex-col gap-4">
          <div class="relative aspect-video overflow-hidden rounded-lg border border-line bg-muted">
            <div class="absolute inset-0 flex items-center justify-center bg-gradient-to-br from-primary/10 via-muted to-muted">
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-10 text-muted-foreground/60" aria-hidden="true">
                <path stroke-linecap="round" stroke-linejoin="round" d="M15.75 10.5 20.47 5.78a.75.75 0 0 1 1.28.53v11.38a.75.75 0 0 1-1.28.53l-4.72-4.72M4.5 18.75h9a2.25 2.25 0 0 0 2.25-2.25v-9a2.25 2.25 0 0 0-2.25-2.25h-9A2.25 2.25 0 0 0 2.25 7.5v9a2.25 2.25 0 0 0 2.25 2.25Z" />
              </svg>
              <span class="absolute bottom-2 left-3 text-3xl font-black uppercase text-muted-foreground/20" aria-hidden="true">${initial}</span>
            </div>
            <div class="absolute right-2 top-2">${this.statusBadge(project.status)}</div>
          </div>

          <div class="flex flex-col gap-1">
            <div class="flex flex-wrap items-baseline justify-between gap-2">
              <h2 class="text-lg font-bold text-foreground">${name}</h2>
              <span class="text-xs tabular-nums text-muted-foreground">${escapeHtml(meta)}</span>
            </div>
            ${logline}
          </div>
        </div>

        <div class="flex flex-col gap-3">
          <div class="flex flex-col gap-1.5">
            <div class="flex items-center justify-between gap-2 text-xs text-muted-foreground">
              <span>${escapeHtml(sceneLabel)} · ${escapeHtml(shotLabel)}</span>
              <span class="tabular-nums text-foreground">${formatNumber(completedShots)} / ${formatNumber(shotCount)} (${percent}%)</span>
            </div>
            <div class="h-1.5 w-full overflow-hidden rounded-full bg-muted" aria-hidden="true">
              <div class="h-full ${progressColor} rounded-full" style="width: ${percent}%"></div>
            </div>
          </div>

          <div class="flex items-center justify-between gap-2 border-t border-line pt-3">
            <span class="text-xs text-muted-foreground" title="${escapeHtml(updatedTitle)}">${escapeHtml(t("projects-updated"))} ${escapeHtml(updated)}</span>
            <div class="flex flex-wrap items-center justify-end gap-3">
              <a
                href="${escapeHtml(this.projectUrl(project.uid))}"
                class="inline-flex cursor-pointer items-center gap-1 text-sm font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
                aria-label="${escapeHtml(t("projects-open"))} ${name}"
                data-testid="project-open"
              >
                <span>${escapeHtml(t("projects-open"))}</span>
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3" />
                </svg>
              </a>
              <a
                href="${escapeHtml(this.assetsUrl(project.uid))}"
                class="inline-flex cursor-pointer items-center gap-1 text-sm font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
                aria-label="${escapeHtml(t("projects-assets"))} ${name}"
                data-testid="project-assets"
              >
                <span>${escapeHtml(t("projects-assets"))}</span>
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z" />
                </svg>
              </a>
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1 text-sm font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
                aria-label="${escapeHtml(t("projects-edit"))} ${name}"
                data-action="click->projects--index#edit"
                data-projects--index-uid-param="${uid}"
                data-testid="project-edit"
              >
                <span>${escapeHtml(t("projects-edit"))}</span>
                <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
                  <path stroke-linecap="round" stroke-linejoin="round" d="M13.5 4.5 21 12m0 0-7.5 7.5M21 12H3" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      </article>`
  }

  statusBadge(status) {
    const style = STATUS_STYLES[status] ?? STATUS_STYLES.draft
    const label = t(`projects-status-${status}`, status)

    return `
      <span class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${style.classes}">
        <span class="h-1.5 w-1.5 rounded-full ${style.dot}"></span>
        ${escapeHtml(label)}
      </span>`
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
      <div class="flex flex-col gap-3 rounded-xl border border-line bg-card px-4 py-3 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between" data-testid="projects-pagination">
        <span>${escapeHtml(t("projects-total"))}: ${formatNumber(totalItems)} · ${escapeHtml(t("projects-page"))} ${formatNumber(page)} / ${formatNumber(totalPages)}</span>
        <div class="flex gap-2">
          <button type="button" class="${buttonClasses}" data-action="click->projects--index#previousPage" ${previousDisabled ? "disabled" : ""}>
            ${escapeHtml(t("projects-previous"))}
          </button>
          <button type="button" class="${buttonClasses}" data-action="click->projects--index#nextPage" ${nextDisabled ? "disabled" : ""}>
            ${escapeHtml(t("projects-next"))}
          </button>
        </div>
      </div>`
  }

  emptyHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="projects-empty">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="M15.75 10.5 20.47 5.78a.75.75 0 0 1 1.28.53v11.38a.75.75 0 0 1-1.28.53l-4.72-4.72M4.5 18.75h9a2.25 2.25 0 0 0 2.25-2.25v-9a2.25 2.25 0 0 0-2.25-2.25h-9A2.25 2.25 0 0 0 2.25 7.5v9a2.25 2.25 0 0 0 2.25 2.25Z" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("projects-empty-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("projects-empty-body"))}</p>
        <button type="button" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->projects--index#openNew" data-testid="projects-empty-create">
          ${escapeHtml(t("projects-new"))}
        </button>
      </div>`
  }

  noMatchesHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="projects-no-matches">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="m21 21-5.197-5.197m0 0A7.5 7.5 0 1 0 5.196 5.196a7.5 7.5 0 0 0 10.607 10.607Z" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("projects-no-matches-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("projects-no-matches-body"))}</p>
        <button type="button" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->projects--index#clearFilters" data-testid="projects-clear-filters">
          ${escapeHtml(t("projects-clear-filters"))}
        </button>
      </div>`
  }

  signInHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-line bg-card px-6 py-12 text-center" data-testid="projects-sign-in">
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("projects-sign-in-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("projects-sign-in-body"))}</p>
        <a href="${escapeHtml(this.loginUrlValue)}" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="projects-sign-in-link">
          ${escapeHtml(t("projects-sign-in-action"))}
        </a>
      </div>`
  }

  filter(event) {
    const filter = event.currentTarget.dataset.filter
    if (!filter || filter === this.statusFilter) return

    window.clearTimeout(this.searchTimer)
    this.statusFilter = filter
    this.updateTabState()
    this.load(1)
  }

  filterKeydown(event) {
    const keys = ["ArrowLeft", "ArrowRight", "Home", "End"]
    if (!keys.includes(event.key)) return

    event.preventDefault()
    const tabs = this.tabButtons()
    const index = tabs.indexOf(event.currentTarget)
    if (index === -1) return

    let next = index
    if (event.key === "ArrowLeft") next = index === 0 ? tabs.length - 1 : index - 1
    if (event.key === "ArrowRight") next = index === tabs.length - 1 ? 0 : index + 1
    if (event.key === "Home") next = 0
    if (event.key === "End") next = tabs.length - 1

    tabs[next]?.focus()
    tabs[next]?.click()
  }

  search() {
    window.clearTimeout(this.searchTimer)
    this.searchTimer = window.setTimeout(() => this.load(1), 300)
  }

  sort() {
    window.clearTimeout(this.searchTimer)
    this.load(1)
  }

  clearFilters() {
    window.clearTimeout(this.searchTimer)
    this.statusFilter = "all"
    if (this.hasSearchInputTarget) this.searchInputTarget.value = ""
    if (this.hasSortSelectTarget) this.sortSelectTarget.value = "recent"
    this.updateTabState()
    this.load(1)
  }

  tabButtons() {
    return Array.from(this.element.querySelectorAll("[role='tab'][data-filter]"))
  }

  updateTabState() {
    for (const tab of this.tabButtons()) {
      const selected = tab.dataset.filter === this.statusFilter
      tab.setAttribute("aria-selected", String(selected))
      tab.tabIndex = selected ? 0 : -1

      for (const className of TAB_ACTIVE_CLASSES) {
        tab.classList.toggle(className, selected)
      }
      for (const className of TAB_INACTIVE_CLASSES) {
        tab.classList.toggle(className, !selected)
      }
    }
  }

  updateCounts() {
    const counts = this.pageData?.counts
    if (!counts) return

    for (const element of this.element.querySelectorAll("[data-filter-count]")) {
      const count = Number(counts[element.dataset.filterCount] ?? 0)
      element.textContent = formatNumber(Number.isFinite(count) ? count : 0)
    }
  }

  openNew() {
    this.mode = "create"
    this.editingUid = null
    this.formTarget.reset()
    this.statusSelectTarget.value = "draft"
    this.dialogTitleTarget.textContent = t("projects-form-create-title")
    this.clearFormErrors()
    this.updateDialogDeleteButton()
    this.showDialog()
  }

  async edit(event) {
    const uid = event.params.uid
    if (!uid) return

    this.clearFormErrors()
    this.mode = "edit"
    this.editingUid = uid
    this.dialogTitleTarget.textContent = t("projects-form-edit-title")

    try {
      const payload = await fetchJson(this.memberUrl(uid), { signal: this.mutationSignal() })
      const project = payload.project
      this.nameInputTarget.value = project.name
      this.loglineInputTarget.value = project.logline ?? ""
      this.statusSelectTarget.value = project.status
      this.updateDialogDeleteButton()
      this.showDialog()
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 401) {
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("projects-toast-load-error"), "danger")
    }
  }

  async save(event) {
    event.preventDefault()
    if (!this.formTarget.reportValidity()) return

    this.clearFormErrors()
    this.saveButtonTarget.disabled = true

    const isEdit = this.mode === "edit"
    const payload = {
      name: this.nameInputTarget.value.trim(),
      logline: this.loglineInputTarget.value.trim() || null,
      status: this.statusSelectTarget.value,
    }

    try {
      const result = await fetchJson(isEdit ? this.memberUrl(this.editingUid) : this.jsonUrlValue, {
        method: isEdit ? "PATCH" : "POST",
        body: JSON.stringify(payload),
        signal: this.mutationSignal(),
      })
      this.closeDialog()
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 422) {
        this.showFormErrors(error.payload?.errors ?? [])
        return
      }
      if (error instanceof ApiError && error.status === 401) {
        this.closeDialog()
        await this.load(this.page ?? 1)
        return
      }
      this.showFormErrors([{ field: "base", code: "save_failed" }])
    } finally {
      this.saveButtonTarget.disabled = false
    }
  }

  confirmDelete(event) {
    this.openDeleteDialog(event.params.uid)
  }

  confirmDeleteEditing() {
    if (this.mode !== "edit" || !this.editingUid) return
    const uid = this.editingUid
    this.closeDialog()
    this.openDeleteDialog(uid)
  }

  openDeleteDialog(uid) {
    if (!uid) return

    const project = (this.pageData?.projects ?? []).find((item) => item.uid === uid)
    if (!project) return

    this.deleteUid = uid
    this.deleteNameTarget.textContent = project.name
    if (!this.deleteDialogTarget.open) this.deleteDialogTarget.showModal()
  }

  async deleteProject() {
    if (!this.deleteUid) return
    this.deleteButtonTarget.disabled = true

    try {
      const result = await fetchJson(this.memberUrl(this.deleteUid), {
        method: "DELETE",
        signal: this.mutationSignal(),
      })
      this.closeDeleteDialog()
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 401) {
        this.closeDeleteDialog()
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("projects-toast-delete-error"), "danger")
    } finally {
      this.deleteButtonTarget.disabled = false
    }
  }

  closeDialog() {
    if (this.hasDialogTarget && this.dialogTarget.open) this.dialogTarget.close()
  }

  closeDeleteDialog() {
    if (this.hasDeleteDialogTarget && this.deleteDialogTarget.open) this.deleteDialogTarget.close()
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

  showDialog() {
    if (this.hasDialogTarget && !this.dialogTarget.open) this.dialogTarget.showModal()
  }

  updateDialogDeleteButton() {
    if (!this.hasDialogDeleteButtonTarget) return
    this.dialogDeleteButtonTarget.hidden = this.mode !== "edit" || !this.editingUid
  }

  memberUrl(uid) {
    return this.memberUrlTemplateValue.replace("{uid}", encodeURIComponent(uid))
  }

  projectUrl(uid) {
    return this.projectUrlTemplateValue.replace("{uid}", encodeURIComponent(uid))
  }

  assetsUrl(uid) {
    return this.assetsUrlTemplateValue.replace("{uid}", encodeURIComponent(uid))
  }

  mutationSignal() {
    this.mutationAbort?.abort()
    this.mutationAbort = new AbortController()
    return this.mutationAbort.signal
  }

  showFormErrors(errors) {
    const messages = errors.length
      ? errors.map((error) => this.errorMessage(error)).join("")
      : `<li>${escapeHtml(t("projects-errors-generic"))}</li>`

    this.formErrorsTarget.innerHTML = `<ul class="list-disc space-y-1 pl-5">${messages}</ul>`
    this.formErrorsTarget.classList.remove("hidden")
  }

  errorMessage(error) {
    const specific = `projects-errors-${error.field}-${error.code}`
    const generic = `projects-errors-${error.code}`
    return `<li>${escapeHtml(t(specific, t(generic, t("projects-errors-generic"))))}</li>`
  }

  clearFormErrors() {
    this.formErrorsTarget.innerHTML = ""
    this.formErrorsTarget.classList.add("hidden")
  }
}
