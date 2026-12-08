import BasePageController from "lib/page_controller.js"

import { fetchJson } from "lib/api.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"
import { showToast } from "lib/ui.js"

const FIELD_CLASS =
  "w-full rounded-lg border border-line bg-background px-3 py-2 text-sm text-foreground placeholder:text-muted-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"

const POOLS = [
  { kind: "characters", title: "scene-version-characters" },
  { kind: "locations", title: "scene-version-locations" },
  { kind: "images", title: "scene-version-images" },
  { kind: "audio_tracks", title: "scene-version-audio" },
]

/**
 * Shell-First scene version pool editor.
 *
 * Depends on BE: scene_versions::show — GET /projects/{p}/scenes/{s}/versions/{v}
 */
export default class extends BasePageController {
  static values = {
    ...BasePageController.values,
    libraryUrl: String,
    charactersUrl: String,
    locationsUrl: String,
    imagesUrl: String,
    audioTracksUrl: String,
    spawnUrl: String,
    createUrl: String,
  }

  async load(page = 1) {
    if (!this.library) {
      try {
        this.library = await fetchJson(this.libraryUrlValue)
      } catch (error) {
        this.library = null
      }
    }
    await super.load(page)
  }

  contentHTML() {
    const sceneVersion = this.pageData?.scene_version
    if (!sceneVersion) return ""

    return `
      ${this.versionHTML(sceneVersion)}
      <div class="grid grid-cols-1 gap-6 xl:grid-cols-2">
        ${POOLS.map((pool) => this.poolHTML(pool, sceneVersion)).join("")}
      </div>`
  }

  versionHTML(sceneVersion) {
    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-6 shadow-sm" data-testid="scene-version-header">
        <div class="flex flex-col gap-2 sm:flex-row sm:items-start sm:justify-between">
          <div class="flex flex-col gap-1">
            <span class="inline-flex w-fit items-center rounded-full border border-primary/20 bg-primary/10 px-2.5 py-1 text-xs font-semibold text-primary">
              ${escapeHtml(t("scene-version-version"))} ${Number(sceneVersion.version_number)}
            </span>
            <h2 class="text-2xl font-bold text-foreground">${escapeHtml(sceneVersion.title)}</h2>
          </div>
          <div class="flex flex-wrap gap-2">
            <button type="button" class="inline-flex cursor-pointer items-center justify-center rounded-lg border border-line px-4 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->scene-versions--show#createVersion" data-testid="scene-version-new">
              ${escapeHtml(t("scene-version-new"))}
            </button>
            <button type="button" class="inline-flex cursor-pointer items-center justify-center rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-action="click->scene-versions--show#spawn" data-testid="scene-version-spawn">
              ${escapeHtml(t("scene-version-spawn"))}
            </button>
          </div>
        </div>
        <form class="flex flex-col gap-4" data-action="submit->scene-versions--show#saveVersion" data-testid="scene-version-form">
          <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t("scene-version-title-label"))}</span>
            <input name="title" value="${escapeHtml(sceneVersion.title)}" class="${FIELD_CLASS}">
          </label>
          <label class="flex flex-col gap-1.5">
            <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t("scene-version-shared-prompt"))}</span>
            <textarea name="shared_prompt" rows="3" placeholder="${escapeHtml(t("scene-version-shared-prompt-placeholder"))}" class="${FIELD_CLASS}" data-testid="scene-version-shared-prompt">${escapeHtml(sceneVersion.shared_prompt)}</textarea>
          </label>
          <div>
            <button type="submit" class="cursor-pointer rounded-lg border border-line px-4 py-2 text-sm font-medium text-foreground hover:bg-muted" data-testid="scene-version-save">${escapeHtml(t("scene-version-save"))}</button>
          </div>
        </form>
      </section>`
  }

  poolHTML(pool, sceneVersion) {
    const items = sceneVersion[pool.kind] ?? []
    const available = this.availableFor(pool.kind, items)
    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-5 shadow-sm" data-testid="scene-pool-${pool.kind}">
        <div class="flex items-center justify-between gap-2">
          <h2 class="text-lg font-bold text-foreground">${escapeHtml(t(pool.title))}</h2>
          <span class="rounded-full border border-line px-2 py-0.5 text-xs text-muted-foreground">${items.length}</span>
        </div>
        ${
          items.length
            ? `<div class="flex flex-col gap-3">${items.map((item) => this.poolItemHTML(pool.kind, item)).join("")}</div>`
            : `<p class="text-sm text-muted-foreground">${escapeHtml(t("scene-version-empty"))}</p>`
        }
        ${
          available.length
            ? `<div class="flex flex-col gap-2 border-t border-line pt-4 sm:flex-row sm:items-end">
                <label class="flex min-w-0 flex-1 flex-col gap-1.5">
                  <span class="text-xs font-medium text-muted-foreground">${escapeHtml(t("library-add"))}</span>
                  <select data-add-select="${pool.kind}" class="${FIELD_CLASS}">
                    ${available.map((item) => `<option value="${escapeHtml(item.uid)}">${escapeHtml(item.name)}</option>`).join("")}
                  </select>
                </label>
                <button type="button" class="cursor-pointer rounded-lg border border-line px-4 py-2 text-sm font-medium text-foreground hover:bg-muted" data-action="click->scene-versions--show#addMember" data-kind="${pool.kind}" data-testid="scene-pool-add-${pool.kind}">${escapeHtml(t("scene-version-add"))}</button>
              </div>`
            : `<p class="text-xs text-muted-foreground">${escapeHtml(t("scene-version-no-available"))}</p>`
        }
      </section>`
  }

  poolItemHTML(kind, item) {
    const uid = this.itemUid(kind, item)
    const name = item.name
    const meta =
      kind === "characters"
        ? `<span class="font-mono text-xs text-muted-foreground">@${escapeHtml(item.alias)}</span>`
        : kind === "locations" && item.is_primary
          ? `<span class="rounded-full border border-primary/20 bg-primary/10 px-2 py-0.5 text-[10px] font-semibold text-primary">${escapeHtml(t("scene-version-primary"))}</span>`
          : kind === "images" || kind === "audio_tracks"
            ? `<span class="text-xs text-muted-foreground">${escapeHtml(item.role_label)}</span>`
            : ""

    return `
      <form class="flex flex-col gap-2 rounded-lg border border-line bg-background p-3" data-action="submit->scene-versions--show#updateMember" data-kind="${kind}" data-uid="${escapeHtml(uid)}" data-testid="scene-pool-item-${escapeHtml(uid)}">
        <div class="flex items-center justify-between gap-2">
          <div class="flex min-w-0 items-center gap-2">
            <p class="truncate text-sm font-medium text-foreground">${escapeHtml(name)}</p>
            ${meta}
          </div>
          <button type="button" class="cursor-pointer rounded-lg border border-danger/20 px-2 py-1 text-xs font-medium text-danger hover:bg-danger/10" data-action="click->scene-versions--show#removeMember" data-kind="${kind}" data-uid="${escapeHtml(uid)}" data-testid="scene-pool-remove-${escapeHtml(uid)}">${escapeHtml(t("scene-version-remove"))}</button>
        </div>
        ${this.memberFields(kind, item)}
      </form>`
  }

  memberFields(kind, item) {
    if (kind === "characters") {
      return `<div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label class="flex flex-col gap-1"><span class="text-[10px] uppercase tracking-wide text-muted-foreground">${escapeHtml(t("scene-version-alias"))}</span><input name="alias" value="${escapeHtml(item.alias)}" class="${FIELD_CLASS}"></label>
        <label class="flex flex-col gap-1"><span class="text-[10px] uppercase tracking-wide text-muted-foreground">${escapeHtml(t("scene-version-override"))}</span><input name="prompt_override" value="${escapeHtml(item.prompt_override ?? "")}" class="${FIELD_CLASS}"></label>
      </div>`
    }
    if (kind === "locations") {
      return `<div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
        <label class="flex flex-col gap-1"><span class="text-[10px] uppercase tracking-wide text-muted-foreground">${escapeHtml(t("scene-version-override"))}</span><input name="prompt_override" value="${escapeHtml(item.prompt_override ?? "")}" class="${FIELD_CLASS}"></label>
        <label class="flex items-center gap-2 pt-4 text-xs text-muted-foreground"><input type="checkbox" name="is_primary" ${item.is_primary ? "checked" : ""}> ${escapeHtml(t("scene-version-primary"))}</label>
      </div>`
    }
    return `<label class="flex flex-col gap-1"><span class="text-[10px] uppercase tracking-wide text-muted-foreground">${escapeHtml(t("scene-version-alias"))}</span><input name="role_label" value="${escapeHtml(item.role_label)}" class="${FIELD_CLASS}"></label>`
  }

  availableFor(kind, items) {
    if (!this.library) return []
    const used = new Set(items.map((item) => this.itemUid(kind, item)))
    return (this.library[kind] ?? []).filter((item) => !used.has(item.uid))
  }

  itemUid(kind, item) {
    if (kind === "characters") return item.character_uid
    if (kind === "locations") return item.location_uid
    if (kind === "images") return item.image_uid
    return item.audio_track_uid
  }

  async saveVersion(event) {
    event.preventDefault()
    const form = event.currentTarget
    try {
      const response = await fetchJson(this.jsonUrlValue, {
        method: "PATCH",
        body: JSON.stringify({
          title: form.elements.namedItem("title").value.trim(),
          shared_prompt: form.elements.namedItem("shared_prompt").value.trim(),
        }),
      })
      this.pageData = { scene_version: response.scene_version }
      showToast(t("scene-version-toast-saved"))
      this.renderContent()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async addMember(event) {
    const kind = event.currentTarget.dataset.kind
    const select = this.element.querySelector(`[data-add-select="${kind}"]`)
    const uid = select?.value
    if (!uid) return
    const field =
      kind === "characters"
        ? "character_uid"
        : kind === "locations"
          ? "location_uid"
          : kind === "images"
            ? "image_uid"
            : "audio_track_uid"
    try {
      const response = await fetchJson(this.endpoint(kind), {
        method: "POST",
        body: JSON.stringify({ [field]: uid }),
      })
      this.pageData = { scene_version: response.scene_version }
      this.renderContent()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async updateMember(event) {
    event.preventDefault()
    const form = event.currentTarget
    const kind = form.dataset.kind
    const uid = form.dataset.uid
    const body = {}
    for (const name of ["alias", "prompt_override", "role_label"]) {
      const field = form.elements.namedItem(name)
      if (field) {
        body[name] =
          name === "prompt_override" ? field.value.trim() : field.value.trim() || null
      }
    }
    const primary = form.elements.namedItem("is_primary")
    if (primary) body.is_primary = primary.checked
    try {
      const response = await fetchJson(`${this.endpoint(kind)}/${uid}`, {
        method: "PATCH",
        body: JSON.stringify(body),
      })
      this.pageData = { scene_version: response.scene_version }
      this.renderContent()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async removeMember(event) {
    const kind = event.currentTarget.dataset.kind
    const uid = event.currentTarget.dataset.uid
    try {
      const response = await fetchJson(`${this.endpoint(kind)}/${uid}`, {
        method: "DELETE",
      })
      this.pageData = { scene_version: response.scene_version }
      this.renderContent()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async createVersion() {
    try {
      const response = await fetchJson(this.createUrlValue, {
        method: "POST",
        body: JSON.stringify({}),
      })
      const target = window.location.pathname.replace(
        /\/versions\/[^/]+$/,
        `/versions/${encodeURIComponent(response.scene_version.uid)}`,
      )
      window.location.href = target
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  async spawn() {
    try {
      const response = await fetchJson(this.spawnUrlValue, {
        method: "POST",
        body: JSON.stringify({}),
      })
      showToast(
        response.created.length
          ? `${t("scene-version-toast-spawned")} (${response.created.length})`
          : t("scene-version-toast-spawned-none"),
      )
      await this.load()
    } catch (error) {
      showToast(this.errorMessage(error), "danger")
    }
  }

  endpoint(kind) {
    if (kind === "characters") return this.charactersUrlValue
    if (kind === "locations") return this.locationsUrlValue
    if (kind === "images") return this.imagesUrlValue
    return this.audioTracksUrlValue
  }

  errorMessage(error) {
    const errors = error?.payload?.errors
    if (Array.isArray(errors) && errors.length > 0) {
      if (errors.some((item) => item.code === "in_use")) {
        return t("scene-version-errors-in_use")
      }
      return errors.map((item) => item.message || item.code).join("; ")
    }
    return t("scene-version-errors-generic")
  }
}
