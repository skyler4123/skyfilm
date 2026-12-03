import BasePageController from "../base_page_controller.js"

import { ApiError, fetchJson } from "../../lib/api.js"
import { formatDate } from "../../lib/format.js"
import { escapeHtml } from "../../lib/html.js"
import { t } from "../../lib/i18n.js"
import { showToast } from "../../lib/ui.js"

/**
 * @typedef {import("../../types/ProjectsResponse").ProjectsResponse} ProjectsResponse
 * @typedef {import("../../types/ProjectSummary").ProjectSummary} ProjectSummary
 * @typedef {import("../../types/ProjectEnvelope").ProjectEnvelope} ProjectEnvelope
 * @typedef {import("../../types/ProjectMutationResponse").ProjectMutationResponse} ProjectMutationResponse
 */

const STATUS_STYLES = {
  draft: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
  },
  active: {
    classes: "border-success/20 bg-success/10 text-success",
    dot: "bg-success",
  },
  archived: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
  },
}

export default class extends BasePageController {
  static targets = [
    ...BasePageController.targets,
    "newButton",
    "signOutButton",
    "dialog",
    "form",
    "dialogTitle",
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
    loginUrl: String,
  }

  connect() {
    this.unauthorized = false
    this.mode = "create"
    this.editingUid = null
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

  afterRender() {
    if (this.hasNewButtonTarget) {
      this.newButtonTarget.disabled = this.unauthorized || !this.pageData
      this.newButtonTarget.hidden = this.unauthorized
    }
    if (this.hasSignOutButtonTarget) {
      this.signOutButtonTarget.hidden = this.unauthorized
    }
  }

  contentHTML() {
    const projects = this.pageData?.projects ?? []
    if (projects.length === 0) return this.emptyHTML()

    return `
      <div class="overflow-hidden rounded-xl border border-line bg-card" data-testid="projects-table">
        <div class="overflow-x-auto">
          <table class="w-full table-auto border-collapse">
            <thead class="border-b border-line bg-muted text-sm text-muted-foreground">
              <tr>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("projects-table-project"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("projects-table-status"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("projects-table-updated"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-right font-medium">${escapeHtml(t("projects-table-actions"))}</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-line">
              ${projects.map((project) => this.rowHTML(project)).join("")}
            </tbody>
          </table>
        </div>
        ${this.paginationHTML()}
      </div>`
  }

  rowHTML(project) {
    const uid = escapeHtml(project.uid)
    const logline = project.logline
      ? `<p class="mt-1 line-clamp-1 text-xs text-muted-foreground">${escapeHtml(project.logline)}</p>`
      : ""

    return `
      <tr class="transition-colors hover:bg-muted" data-project-uid="${uid}" data-testid="project-row">
        <td class="px-6 py-4">
          <p class="text-sm font-medium text-foreground">${escapeHtml(project.name)}</p>
          ${logline}
        </td>
        <td class="px-6 py-4">${this.statusBadge(project.status)}</td>
        <td class="whitespace-nowrap px-6 py-4 text-sm text-muted-foreground">${escapeHtml(formatDate(project.updated_at))}</td>
        <td class="px-6 py-4">
          <div class="flex justify-end gap-2">
            <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->projects--index#edit" data-projects--index-uid-param="${uid}" data-testid="project-edit">
              ${escapeHtml(t("projects-edit"))}
            </button>
            <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-danger/20 bg-danger/10 px-4 py-2 text-sm font-medium text-danger hover:bg-danger/20 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger" data-action="click->projects--index#confirmDelete" data-projects--index-uid-param="${uid}" data-testid="project-delete">
              ${escapeHtml(t("projects-delete"))}
            </button>
          </div>
        </td>
      </tr>`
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
    if (!pagination) return ""

    const page = Number(pagination.page ?? 1)
    const totalPages = Number(pagination.total_pages ?? 1)
    const totalItems = Number(pagination.total_items ?? 0)
    const previousDisabled = page <= 1
    const nextDisabled = page >= totalPages

    return `
      <div class="flex flex-col gap-3 border-t border-line px-6 py-3 text-xs text-muted-foreground sm:flex-row sm:items-center sm:justify-between" data-testid="projects-pagination">
        <span>${escapeHtml(t("projects-total"))}: ${totalItems} · ${escapeHtml(t("projects-page"))} ${page} / ${totalPages}</span>
        <div class="flex gap-2">
          <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-50" data-action="click->projects--index#previousPage" ${previousDisabled ? "disabled" : ""}>
            ${escapeHtml(t("projects-previous"))}
          </button>
          <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:cursor-not-allowed disabled:opacity-50" data-action="click->projects--index#nextPage" ${nextDisabled ? "disabled" : ""}>
            ${escapeHtml(t("projects-next"))}
          </button>
        </div>
      </div>`
  }

  emptyHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-line bg-card px-6 py-12 text-center" data-testid="projects-empty">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 13.5h3.86a2.25 2.25 0 0 1 2.012 1.244l.256.512a2.25 2.25 0 0 0 2.013 1.244h3.218a2.25 2.25 0 0 0 2.013-1.244l.256-.512a2.25 2.25 0 0 1 2.013-1.244h3.859m-19.5.338V18a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18v-4.162c0-.224-.034-.447-.1-.661L19.24 5.338a2.25 2.25 0 0 0-2.15-1.588H6.911a2.25 2.25 0 0 0-2.15 1.588L2.35 13.177a2.25 2.25 0 0 0-.1.661Z" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("projects-empty-title"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("projects-empty-body"))}</p>
        <button type="button" class="mt-5 inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->projects--index#openNew" data-testid="projects-empty-create">
          ${escapeHtml(t("projects-new"))}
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

  openNew() {
    this.mode = "create"
    this.editingUid = null
    this.formTarget.reset()
    this.statusSelectTarget.value = "draft"
    this.dialogTitleTarget.textContent = t("projects-form-create-title")
    this.clearFormErrors()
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
      this.showDialog()
    } catch (error) {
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
    const uid = event.params.uid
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
      this.deleteDialogTarget.close()
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error instanceof ApiError && error.status === 401) {
        this.deleteDialogTarget.close()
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

  memberUrl(uid) {
    return this.memberUrlTemplateValue.replace("{uid}", encodeURIComponent(uid))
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
