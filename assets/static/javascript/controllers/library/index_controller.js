import BasePageController from "lib/page_controller.js"

import { fetchJson } from "lib/api.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

/**
 * Shell-First project library.
 *
 * Depends on BE: library::index — GET /projects/{uid}/library.json
 */

const KINDS = [
  { key: "characters", label: "library-tab-characters" },
  { key: "locations", label: "library-tab-locations" },
  { key: "images", label: "library-tab-images" },
  { key: "audio_tracks", label: "library-tab-audio" },
]

const FIELD_CLASS =
  "w-full rounded-lg border border-line bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"

export default class extends BasePageController {
  static values = {
    ...BasePageController.values,
    charactersUrl: String,
    locationsUrl: String,
    imagesUrl: String,
    audioTracksUrl: String,
    uploadsUrlTemplate: String,
  }

  connect() {
    this.activeKind = "characters"
    this.formOpen = false
    this.editing = null
    super.connect()
  }

  contentHTML() {
    const data = this.pageData
    if (!data) return ""

    const tabs = KINDS.map((kind) => this.tabHTML(kind, data)).join("")
    const items = this.activeItems()
    const cards = items.length
      ? items.map((item) => this.cardHTML(this.activeKind, item)).join("")
      : this.emptyHTML()
    const form = this.formOpen ? this.formHTML(this.activeKind) : ""

    return `
      <section class="flex flex-col gap-4">
        <div class="flex flex-col gap-3 rounded-xl border border-line bg-card p-4 shadow-sm sm:flex-row sm:items-center sm:justify-between">
          <div class="flex flex-wrap gap-1" role="tablist" aria-label="${escapeHtml(t("library-title"))}">
            ${tabs}
          </div>
          <button type="button" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->library--index#add" data-testid="library-add">
            ${escapeHtml(t("library-add"))}
          </button>
        </div>
        ${form}
        ${
          items.length
            ? `<div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3" data-testid="library-list">${cards}</div>`
            : this.emptyHTML()
        }
      </section>`
  }

  tabHTML(kind, data) {
    const active = kind.key === this.activeKind
    const count = (data[kind.key] ?? []).length
    return `<button type="button" role="tab" aria-selected="${active}" class="inline-flex cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary ${
      active
        ? "bg-muted text-foreground"
        : "text-muted-foreground hover:bg-muted hover:text-foreground"
    }" data-action="click->library--index#selectTab" data-kind="${kind.key}" data-testid="library-tab-${kind.key}">
      ${escapeHtml(t(kind.label))}
      <span class="rounded-full border border-line px-1.5 py-0.5 text-[10px] font-semibold text-muted-foreground">${count}</span>
    </button>`
  }

  emptyHTML() {
    return `
      <div class="rounded-xl border border-line bg-card p-8 text-center shadow-sm">
        <h2 class="text-lg font-semibold text-foreground">${escapeHtml(t("library-empty-title"))}</h2>
        <p class="mx-auto mt-2 max-w-md text-sm text-muted-foreground">${escapeHtml(t("library-empty-body"))}</p>
      </div>`
  }

  cardHTML(kind, item) {
    const file = this.fileFor(kind, item)
    const secondary = this.secondaryFor(kind, item)
    return `
      <article class="flex flex-col justify-between gap-4 rounded-xl border border-line bg-card p-5 shadow-sm" data-testid="library-item-${escapeHtml(item.uid)}">
        <div class="flex flex-col gap-2">
          <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
              <h2 class="truncate font-display text-lg font-semibold text-foreground">${escapeHtml(item.name)}</h2>
              ${item.slug ? `<p class="text-xs text-muted-foreground">${escapeHtml(item.slug)}</p>` : ""}
            </div>
            <div class="flex shrink-0 gap-1">
              <button type="button" class="cursor-pointer rounded-lg border border-line px-2.5 py-1 text-xs font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->library--index#edit" data-uid="${escapeHtml(item.uid)}">${escapeHtml(t("library-edit"))}</button>
              <button type="button" class="cursor-pointer rounded-lg border border-danger/20 px-2.5 py-1 text-xs font-medium text-danger hover:bg-danger/10 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-danger" data-action="click->library--index#remove" data-uid="${escapeHtml(item.uid)}">${escapeHtml(t("library-delete"))}</button>
            </div>
          </div>
          ${secondary ? `<p class="line-clamp-3 text-sm text-muted-foreground">${escapeHtml(secondary)}</p>` : ""}
          ${file ? `<a href="${escapeHtml(file.content_url)}" target="_blank" rel="noreferrer" class="inline-flex w-fit items-center gap-1 text-xs font-medium text-primary underline-offset-4 hover:underline">${escapeHtml(file.original_name)}</a>` : ""}
        </div>
        <p class="text-xs text-muted-foreground">${escapeHtml(t("library-usage"))}: ${item.usage.scene_pools} ${escapeHtml(t("library-scene-pools"))}, ${item.usage.shot_bindings} ${escapeHtml(t("library-shot-bindings"))}</p>
      </article>`
  }

  fileFor(kind, item) {
    if (kind === "characters" || kind === "locations") return item.ref_file ?? null
    return item.file ?? null
  }

  secondaryFor(kind, item) {
    if (kind === "characters") return item.prompt
    if (kind === "locations") return item.prompt || item.lighting_notes
    if (kind === "images") return item.prompt_hint
    return item.transcript || item.prompt_hint
  }

  formHTML(kind) {
    const item = this.editing ? this.itemFor(kind, this.editing) : null
    const value = (field) => escapeHtml(item?.[field] ?? "")
    const folder = this.pageData.folders[kind]
    const files = this.pageData.files[kind] ?? []
    const fileUid = (field) => item?.[field]?.uid ?? ""

    const fields = []
    fields.push(this.inputHTML("name", "library-name", value("name"), true))
    if (kind === "characters" || kind === "locations") {
      fields.push(this.inputHTML("slug", "library-slug", value("slug")))
    }
    if (kind === "characters") {
      fields.push(this.textareaHTML("prompt", "library-prompt", value("prompt")))
      fields.push(this.textareaHTML("voice_notes", "library-voice-notes", value("voice_notes")))
      fields.push(this.fileSelectHTML("ref_file_uid", "library-reference-image", files, fileUid("ref_file")))
    }
    if (kind === "locations") {
      fields.push(this.textareaHTML("prompt", "library-prompt", value("prompt")))
      fields.push(this.textareaHTML("lighting_notes", "library-lighting-notes", value("lighting_notes")))
      fields.push(this.fileSelectHTML("ref_file_uid", "library-reference-image", files, fileUid("ref_file"), "image"))
      fields.push(this.fileSelectHTML("ambience_file_uid", "library-ambience-audio", files, fileUid("ambience_file"), "audio"))
    }
    if (kind === "images") {
      fields.push(this.textareaHTML("prompt_hint", "library-prompt-hint", value("prompt_hint")))
      fields.push(this.fileSelectHTML("file_uid", "library-file", files, fileUid("file")))
    }
    if (kind === "audio_tracks") {
      fields.push(this.textareaHTML("transcript", "library-transcript", value("transcript")))
      fields.push(this.textareaHTML("prompt_hint", "library-prompt-hint", value("prompt_hint")))
      fields.push(this.fileSelectHTML("file_uid", "library-file", files, fileUid("file")))
    }

    return `
      <form class="rounded-xl border border-line bg-card p-5 shadow-sm" data-action="submit->library--index#save" data-testid="library-form">
        <div class="grid grid-cols-1 gap-4 md:grid-cols-2">
          ${fields.join("")}
        </div>
        <div class="mt-4 flex flex-col gap-3 border-t border-line pt-4 sm:flex-row sm:items-center sm:justify-between">
          <label class="inline-flex cursor-pointer items-center gap-2 text-sm text-muted-foreground">
            <input type="file" class="sr-only" data-action="change->library--index#upload" data-folder-uid="${escapeHtml(folder.uid)}" data-testid="library-upload-input">
            <span class="rounded-lg border border-line px-3 py-2 text-sm font-medium text-foreground hover:bg-muted">${escapeHtml(t("library-upload"))}</span>
          </label>
          <div class="flex gap-2">
            <button type="button" class="cursor-pointer rounded-lg border border-line px-4 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->library--index#cancel">${escapeHtml(t("library-cancel"))}</button>
            <button type="submit" class="cursor-pointer rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90" data-testid="library-save">${escapeHtml(t("library-save"))}</button>
          </div>
        </div>
      </form>`
  }

  inputHTML(name, labelKey, value, required = false) {
    return `
      <label class="flex flex-col gap-1.5">
        <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t(labelKey))}</span>
        <input name="${name}" value="${value}" ${required ? "required" : ""} class="${FIELD_CLASS}">
      </label>`
  }

  textareaHTML(name, labelKey, value) {
    return `
      <label class="flex flex-col gap-1.5 md:col-span-2">
        <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t(labelKey))}</span>
        <textarea name="${name}" rows="3" class="${FIELD_CLASS}">${value}</textarea>
      </label>`
  }

  fileSelectHTML(name, labelKey, files, selected, expectedKind = null) {
    const options = [
      `<option value="">${escapeHtml(t("library-no-file"))}</option>`,
      ...files
        .filter((file) => !expectedKind || file.kind === expectedKind)
        .map(
          (file) =>
            `<option value="${escapeHtml(file.uid)}" ${file.uid === selected ? "selected" : ""}>${escapeHtml(file.original_name)}</option>`,
        ),
    ].join("")
    return `
      <label class="flex flex-col gap-1.5">
        <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t(labelKey))}</span>
        <select name="${name}" data-library-file-select="${escapeHtml(name)}" class="${FIELD_CLASS}">${options}</select>
      </label>`
  }

  afterRender() {
    if (this.formOpen) this.focusName()
  }

  selectTab(event) {
    const kind = event.currentTarget.dataset.kind
    if (!kind || kind === this.activeKind) return
    this.activeKind = kind
    this.formOpen = false
    this.editing = null
    this.renderContent()
  }

  add() {
    this.formOpen = true
    this.editing = null
    this.renderContent()
    this.focusName()
  }

  edit(event) {
    this.editing = event.currentTarget.dataset.uid
    this.formOpen = true
    this.renderContent()
    this.focusName()
  }

  cancel() {
    this.formOpen = false
    this.editing = null
    this.renderContent()
  }

  focusName() {
    this.element.querySelector('input[name="name"]')?.focus()
  }

  async save(event) {
    event.preventDefault()
    const form = event.currentTarget
    const kind = this.activeKind
    const payload = this.formPayload(kind, form)
    const base = this.endpoint(kind)
    const url = this.editing ? `${base}/${this.editing}` : base
    const method = this.editing ? "PATCH" : "POST"
    try {
      const response = await fetchJson(url, {
        method,
        body: JSON.stringify(payload),
      })
      showToast(t(response.message))
      this.formOpen = false
      this.editing = null
      await this.load()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  formPayload(kind, form) {
    const read = (name) => {
      const field = form.elements.namedItem(name)
      return field && "value" in field ? field.value.trim() : ""
    }
    const nullable = (name) => {
      const value = read(name)
      return value === "" ? null : value
    }
    if (kind === "characters") {
      return {
        name: read("name"),
        slug: nullable("slug"),
        prompt: read("prompt"),
        voice_notes: read("voice_notes"),
        ref_file_uid: nullable("ref_file_uid"),
      }
    }
    if (kind === "locations") {
      return {
        name: read("name"),
        slug: nullable("slug"),
        prompt: read("prompt"),
        lighting_notes: read("lighting_notes"),
        ref_file_uid: nullable("ref_file_uid"),
        ambience_file_uid: nullable("ambience_file_uid"),
      }
    }
    if (kind === "images") {
      return {
        name: read("name"),
        file_uid: nullable("file_uid"),
        prompt_hint: read("prompt_hint"),
      }
    }
    return {
      name: read("name"),
      file_uid: nullable("file_uid"),
      transcript: read("transcript"),
      prompt_hint: read("prompt_hint"),
    }
  }

  async remove(event) {
    const uid = event.currentTarget.dataset.uid
    if (!window.confirm(t("library-confirm-delete"))) return
    try {
      const response = await fetchJson(`${this.endpoint(this.activeKind)}/${uid}`, {
        method: "DELETE",
      })
      showToast(t(response.message))
      await this.load()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async upload(event) {
    const input = event.currentTarget
    const file = input.files?.[0]
    if (!file) return
    const folderUid = input.dataset.folderUid
    if (!folderUid) return
    const formData = new FormData()
    formData.append("file", file)
    try {
      const response = await fetchJson(
        this.uploadsUrlTemplateValue.replace("{folder_uid}", encodeURIComponent(folderUid)),
        { method: "POST", body: formData },
      )
      const uploaded = response.files?.[0]
      if (uploaded) {
        this.pageData.files[this.activeKind] ??= []
        this.pageData.files[this.activeKind].push(uploaded)
        const select = this.element.querySelector(
          `[data-library-file-select="${this.activeKind === "locations" ? "ref_file_uid" : "file_uid"}"]`,
        )
        if (select) {
          const option = document.createElement("option")
          option.value = uploaded.uid
          option.textContent = uploaded.original_name
          select.append(option)
          select.value = uploaded.uid
        }
      }
      showToast(t("library-toast-uploaded"))
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    } finally {
      input.value = ""
    }
  }

  endpoint(kind) {
    if (kind === "characters") return this.charactersUrlValue
    if (kind === "locations") return this.locationsUrlValue
    if (kind === "images") return this.imagesUrlValue
    return this.audioTracksUrlValue
  }

  activeItems() {
    return this.pageData?.[this.activeKind] ?? []
  }

  itemFor(kind, uid) {
    return (this.pageData?.[kind] ?? []).find((item) => item.uid === uid) ?? null
  }

  errorMessage(error) {
    const errors = error?.payload?.errors
    if (Array.isArray(errors) && errors.length > 0) {
      const codes = errors.map((item) => item.code)
      if (codes.includes("in_use")) return t("library-errors-in_use")
      return errors.map((item) => item.message || item.code).join("; ")
    }
    return t("library-errors-generic")
  }
}
