import BasePageController from "lib/page_controller.js"

import { ApiError, fetchJson } from "lib/api.js"
import {
  formatBytes,
  formatDate,
  formatRelativeTime,
  formatResolution,
} from "lib/format.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

/**
 * @typedef {import("../../types/FolderContentsResponse").FolderContentsResponse} FolderContentsResponse
 * @typedef {import("../../types/FolderSummary").FolderSummary} FolderSummary
 * @typedef {import("../../types/FileSummary").FileSummary} FileSummary
 * @typedef {import("../../types/FilesMutationResponse").FilesMutationResponse} FilesMutationResponse
 * @typedef {import("../../types/FolderMutationResponse").FolderMutationResponse} FolderMutationResponse
 */

const DROP_ACTIVE_CLASSES = ["border-primary", "bg-primary/5"]

// Depends on BE: assets::project_folder / assets::folder — GET /projects/{uid}/assets.json
export default class extends BasePageController {
  static targets = [
    ...BasePageController.targets,
    "breadcrumb",
    "newFolderButton",
    "uploadButton",
    "fileInput",
    "uploadStatus",
    "folderDialog",
    "folderForm",
    "folderNameInput",
    "folderFormErrors",
    "folderSaveButton",
  ]
  static values = {
    ...BasePageController.values,
    folderUrlTemplate: String,
    filesUrlTemplate: String,
    foldersUrlTemplate: String,
    projectAssetsUrl: String,
    assetsUrl: String,
    loginUrl: String,
  }

  connect() {
    this.currentFolder = null
    this.uploading = false
    this.dragDepth = 0
    this.unauthorized = false
    super.connect()
  }

  disconnect() {
    this.uploadAbort?.abort()
    this.mutationAbort?.abort()
    super.disconnect()
  }

  renderContent() {
    this.unauthorized = false
    super.renderContent()
  }

  renderError(error) {
    if (error instanceof ApiError && error.status === 401) {
      this.unauthorized = true
      this.pageData = null
      this.currentFolder = null
      this.updateActions()
      this.contentTarget.innerHTML = this.signInHTML()
      return
    }

    this.pageData = null
    this.currentFolder = null
    super.renderError(error)
  }

  afterRender() {
    this.currentFolder = this.pageData?.folder ?? null
    this.renderBreadcrumb()
    this.updateActions()
  }

  contentHTML() {
    const folders = this.pageData?.folders ?? []
    const files = this.pageData?.files ?? []

    if (folders.length === 0 && files.length === 0) {
      return this.emptyFolderHTML()
    }

    return `
      ${folders.length > 0 ? this.foldersHTML(folders) : ""}
      ${files.length > 0 ? this.filesHTML(files) : this.noFilesHTML()}
      ${this.paginationHTML()}`
  }

  renderBreadcrumb() {
    if (!this.hasBreadcrumbTarget) return

    const project = this.pageData?.project
    if (!project) {
      this.breadcrumbTarget.innerHTML = ""
      return
    }

    const parts = [`<a href="${escapeHtml(this.assetsUrlValue)}" class="cursor-pointer text-primary hover:text-primary/80 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">${escapeHtml(t("assets-title"))}</a>`]
    parts.push(
      `<a href="${escapeHtml(this.projectAssetsUrlValue)}" class="cursor-pointer text-primary hover:text-primary/80 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">${escapeHtml(project.name)}</a>`,
    )

    const breadcrumb = this.pageData?.breadcrumb ?? []
    if (breadcrumb.length <= 1) {
      const current = breadcrumb[0]
      if (current) {
        parts.push(`<span class="text-foreground">${escapeHtml(current.name)}</span>`)
      }
    } else {
      const nested = breadcrumb.slice(1)
      nested.forEach((folder, index) => {
        if (index === nested.length - 1) {
          parts.push(`<span class="text-foreground">${escapeHtml(folder.name)}</span>`)
        } else {
          parts.push(
            `<a href="${escapeHtml(this.folderUrl(folder.uid))}" class="cursor-pointer text-primary hover:text-primary/80 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">${escapeHtml(folder.name)}</a>`,
          )
        }
      })
    }

    this.breadcrumbTarget.innerHTML = parts.join(
      '<span class="mx-1 text-muted-foreground" aria-hidden="true">/</span>',
    )
  }

  foldersHTML(folders) {
    return `
      <section class="flex flex-col gap-3" aria-label="${escapeHtml(t("assets-folders-heading"))}">
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("assets-folders-heading"))}</h2>
        <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
          ${folders.map((folder) => this.folderCardHTML(folder)).join("")}
        </div>
      </section>`
  }

  folderCardHTML(folder) {
    const name = escapeHtml(folder.name)

    return `
      <a
        href="${escapeHtml(this.folderUrl(folder.uid))}"
        class="group flex cursor-pointer items-center gap-3 rounded-xl border border-line bg-card p-4 shadow-sm transition-shadow hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
        aria-label="${escapeHtml(t("assets-open-folder"))} ${name}"
        data-testid="asset-folder-card"
      >
        <span class="flex size-10 shrink-0 items-center justify-center rounded-lg bg-primary/10 text-primary">
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-5" aria-hidden="true">
            <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z" />
          </svg>
        </span>
        <span class="min-w-0 flex-1 truncate text-sm font-medium text-foreground">${name}</span>
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4 shrink-0 text-muted-foreground transition-transform group-hover:translate-x-0.5" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="m8.25 4.5 7.5 7.5-7.5 7.5" />
        </svg>
      </a>`
  }

  filesHTML(files) {
    return `
      <section class="flex flex-col gap-3" aria-label="${escapeHtml(t("assets-files-heading"))}">
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("assets-files-heading"))}</h2>
        <div class="overflow-x-auto rounded-xl border border-line bg-card" data-testid="assets-files-table">
          <table class="w-full table-auto border-collapse">
            <caption class="sr-only">${escapeHtml(t("assets-files-heading"))}</caption>
            <thead class="border-b border-line bg-muted text-sm text-muted-foreground">
              <tr>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("assets-file-name"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("assets-file-type"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("assets-file-size"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("assets-file-resolution"))}</th>
                <th scope="col" class="whitespace-nowrap px-6 py-4 text-left font-medium">${escapeHtml(t("assets-file-added"))}</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-line">
              ${files.map((file) => this.fileRowHTML(file)).join("")}
            </tbody>
          </table>
        </div>
      </section>`
  }

  fileRowHTML(file) {
    const name = escapeHtml(file.original_name)
    const resolution = formatResolution(file.width, file.height) || t("assets-none")
    const added = formatRelativeTime(file.created_at)
    const addedTitle = formatDate(file.created_at)

    return `
      <tr class="transition-colors hover:bg-muted" data-testid="asset-file-row" data-asset-file-name="${name}">
        <td class="px-6 py-4 text-sm text-foreground">
          <a href="${escapeHtml(file.content_url)}" target="_blank" rel="noopener" class="cursor-pointer font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">${name}</a>
        </td>
        <td class="whitespace-nowrap px-6 py-4 text-sm text-muted-foreground">${escapeHtml(file.content_type)}</td>
        <td class="whitespace-nowrap px-6 py-4 text-sm tabular-nums text-foreground">${escapeHtml(formatBytes(file.byte_size))}</td>
        <td class="whitespace-nowrap px-6 py-4 text-sm tabular-nums text-foreground">${escapeHtml(resolution)}</td>
        <td class="whitespace-nowrap px-6 py-4 text-sm text-muted-foreground" title="${escapeHtml(addedTitle)}">${escapeHtml(added)}</td>
      </tr>`
  }

  emptyFolderHTML() {
    return `
      <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="assets-empty-folder">
        <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
          <path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 0 1 4.5 9.75h15A2.25 2.25 0 0 1 21.75 12v.75m-8.69-6.44-2.12-2.12a1.5 1.5 0 0 0-1.061-.44H4.5A2.25 2.25 0 0 0 2.25 6v12a2.25 2.25 0 0 0 2.25 2.25h15A2.25 2.25 0 0 0 21.75 18V9a2.25 2.25 0 0 0-2.25-2.25h-5.379a1.5 1.5 0 0 1-1.06-.44Z" />
        </svg>
        <h2 class="text-lg font-bold text-foreground">${escapeHtml(t("assets-folder-empty"))}</h2>
        <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("assets-folder-empty-body"))}</p>
      </div>`
  }

  noFilesHTML() {
    return `
      <div class="rounded-xl border border-dashed border-line bg-card px-6 py-8 text-center" data-testid="assets-no-files">
        <p class="text-sm text-muted-foreground">${escapeHtml(t("assets-no-files"))}</p>
      </div>`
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
          <button type="button" class="${buttonClasses}" data-action="click->assets--folder#previousPage" ${previousDisabled ? "disabled" : ""}>
            ${escapeHtml(t("assets-previous"))}
          </button>
          <button type="button" class="${buttonClasses}" data-action="click->assets--folder#nextPage" ${nextDisabled ? "disabled" : ""}>
            ${escapeHtml(t("assets-next"))}
          </button>
        </div>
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

  updateActions() {
    const ready = Boolean(this.currentFolder) && !this.uploading
    if (this.hasNewFolderButtonTarget) this.newFolderButtonTarget.disabled = !ready
    if (this.hasUploadButtonTarget) this.uploadButtonTarget.disabled = !ready
    if (this.hasUploadStatusTarget) {
      this.uploadStatusTarget.classList.toggle("hidden", !this.uploading)
      this.uploadStatusTarget.textContent = this.uploading ? t("assets-uploading") : ""
    }
  }

  chooseFiles() {
    if (!this.uploading && this.hasFileInputTarget) this.fileInputTarget.click()
  }

  uploadSelected(event) {
    const files = Array.from(event.currentTarget.files ?? [])
    event.currentTarget.value = ""
    this.uploadFiles(files)
  }

  async uploadFiles(fileList) {
    const files = Array.from(fileList ?? [])
    if (files.length === 0 || !this.currentFolder || this.uploading) return

    this.uploading = true
    this.updateActions()
    this.uploadAbort?.abort()
    this.uploadAbort = new AbortController()

    const body = new FormData()
    for (const file of files) body.append("file", file)

    try {
      const result = await fetchJson(this.filesUrl(), {
        method: "POST",
        body,
        signal: this.uploadAbort.signal,
      })
      showToast(t(result.message, result.message))
      await this.load(1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 401) {
        await this.load(this.page ?? 1)
        return
      }
      showToast(t("assets-toast-upload-error"), "danger")
    } finally {
      this.uploading = false
      this.updateActions()
    }
  }

  openFolderDialog() {
    if (!this.currentFolder) return
    this.folderFormTarget.reset()
    this.clearFolderErrors()
    if (!this.folderDialogTarget.open) this.folderDialogTarget.showModal()
    this.folderNameInputTarget.focus()
  }

  async saveFolder(event) {
    event.preventDefault()
    if (!this.currentFolder || !this.folderFormTarget.reportValidity()) return

    this.clearFolderErrors()
    this.folderSaveButtonTarget.disabled = true

    try {
      const result = await fetchJson(this.foldersUrl(), {
        method: "POST",
        body: JSON.stringify({ name: this.folderNameInputTarget.value.trim() }),
        signal: this.mutationSignal(),
      })
      this.closeFolderDialog()
      showToast(t(result.message, result.message))
      await this.load(this.page ?? 1)
    } catch (error) {
      if (error.name === "AbortError") return
      if (error instanceof ApiError && error.status === 422) {
        this.showFolderErrors(error.payload?.errors ?? [])
        return
      }
      if (error instanceof ApiError && error.status === 401) {
        this.closeFolderDialog()
        await this.load(this.page ?? 1)
        return
      }
      this.showFolderErrors([{ field: "base", code: "save_failed" }])
    } finally {
      this.folderSaveButtonTarget.disabled = false
    }
  }

  closeFolderDialog() {
    if (this.hasFolderDialogTarget && this.folderDialogTarget.open) {
      this.folderDialogTarget.close()
    }
  }

  dragEnter(event) {
    event.preventDefault()
    this.dragDepth += 1
    this.setDropActive(true)
  }

  dragOver(event) {
    event.preventDefault()
    if (event.dataTransfer) event.dataTransfer.dropEffect = "copy"
  }

  dragLeave(event) {
    event.preventDefault()
    this.dragDepth = Math.max(0, this.dragDepth - 1)
    if (this.dragDepth === 0) this.setDropActive(false)
  }

  drop(event) {
    event.preventDefault()
    this.dragDepth = 0
    this.setDropActive(false)
    this.uploadFiles(event.dataTransfer?.files)
  }

  setDropActive(active) {
    if (!this.hasContentTarget) return
    for (const className of DROP_ACTIVE_CLASSES) {
      this.contentTarget.classList.toggle(className, active)
    }
    if (active) {
      this.contentTarget.setAttribute("aria-label", t("assets-drop-active"))
    } else {
      this.contentTarget.removeAttribute("aria-label")
    }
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

  folderUrl(uid) {
    return this.folderUrlTemplateValue.replace("{folder_uid}", encodeURIComponent(uid))
  }

  filesUrl() {
    return this.filesUrlTemplateValue.replace(
      "{folder_uid}",
      encodeURIComponent(this.currentFolder?.uid ?? ""),
    )
  }

  foldersUrl() {
    return this.foldersUrlTemplateValue.replace(
      "{folder_uid}",
      encodeURIComponent(this.currentFolder?.uid ?? ""),
    )
  }

  mutationSignal() {
    this.mutationAbort?.abort()
    this.mutationAbort = new AbortController()
    return this.mutationAbort.signal
  }

  showFolderErrors(errors) {
    const messages = errors.length
      ? errors.map((error) => this.errorMessage(error)).join("")
      : `<li>${escapeHtml(t("assets-errors-generic"))}</li>`

    this.folderFormErrorsTarget.innerHTML = `<ul class="list-disc space-y-1 pl-5">${messages}</ul>`
    this.folderFormErrorsTarget.classList.remove("hidden")
  }

  errorMessage(error) {
    const specific = `assets-errors-${error.field}-${error.code}`
    const generic = `assets-errors-${error.code}`
    return `<li>${escapeHtml(t(specific, t(generic, t("assets-errors-generic"))))}</li>`
  }

  clearFolderErrors() {
    this.folderFormErrorsTarget.innerHTML = ""
    this.folderFormErrorsTarget.classList.add("hidden")
  }
}
