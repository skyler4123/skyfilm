import BasePageController from "lib/page_controller.js"

import { fetchJson } from "lib/api.js"
import { escapeHtml } from "lib/html.js"
import { t } from "lib/i18n.js"

/**
 * @typedef {import("../../types/ProjectEnvelope").ProjectEnvelope} ProjectEnvelope
 * @typedef {import("../../types/SceneDashboardSummary").SceneDashboardSummary} SceneDashboardSummary
 * @typedef {import("../../types/ShotDashboardSummary").ShotDashboardSummary} ShotDashboardSummary
 * @typedef {import("../../types/ShotVersionDashboardSummary").ShotVersionDashboardSummary} ShotVersionDashboardSummary
 * @typedef {import("../../types/ShotVersionOutputSummary").ShotVersionOutputSummary} ShotVersionOutputSummary
 */

const PROJECT_STATUS_STYLES = {
  draft: "border-line bg-muted text-muted-foreground",
  active: "border-info/20 bg-info/10 text-info",
  archived: "border-line bg-muted text-muted-foreground",
}

const VERSION_STATUS_STYLES = {
  pending: {
    classes: "border-line bg-muted text-muted-foreground",
    dot: "bg-muted-foreground",
  },
  queued: {
    classes: "border-info/20 bg-info/10 text-info",
    dot: "bg-info",
  },
  rendering: {
    classes: "border-info/20 bg-info/10 text-info",
    dot: "bg-info",
  },
  completed: {
    classes: "border-success/20 bg-success/10 text-success",
    dot: "bg-success",
  },
  failed: {
    classes: "border-danger/20 bg-danger/10 text-danger",
    dot: "bg-danger",
  },
}

/**
 * Shell-First project dashboard.
 *
 * Depends on BE: projects::show — GET /projects/{uid}.json
 *
 * This controller only composes the page from its JSON contract. Mutations are
 * native form posts: the browser reloads the shell after every action and this
 * controller fetches the fresh page data. Do not turn the forms into fetch
 * mutations.
 */
export default class extends BasePageController {
  static values = {
    ...BasePageController.values,
    sceneUrlTemplate: String,
    versionCreateUrlTemplate: String,
    versionUrlTemplate: String,
    versionRenderUrlTemplate: String,
    assetsUrlTemplate: String,
    showError: Boolean,
    renderPollInterval: { type: Number, default: 3000 },
  }

  // The page URL is the record URL; the shell only carries this template, so
  // no record UID is embedded in the HTML.
  projectUid() {
    const segments = window.location.pathname.split("/").filter(Boolean)
    return decodeURIComponent(segments[segments.length - 1] ?? "")
  }

  fetchUrl() {
    const template = this.jsonUrlValue || "/projects/{uid}.json"
    return new URL(
      template.replace("{uid}", encodeURIComponent(this.projectUid())),
      window.location.origin,
    )
  }

  contentHTML() {
    const project = this.pageData?.project
    if (!project) return ""

    const scenes = this.pageData.scenes ?? []
    return `
      ${this.renderActivityHTML()}
      ${this.showErrorHTML()}
      ${this.projectHeaderHTML(project)}
      ${this.newSceneHTML()}
      ${this.scenesHTML(scenes)}`
  }

  disconnect() {
    this.stopRenderPolling()
    super.disconnect()
  }

  afterRender() {
    this.renderPollFailures = 0
    this.scrollToHash()
    this.scheduleRenderPoll()
  }

  scrollToHash() {
    const hash = window.location.hash.slice(1)
    if (!hash) return

    document.getElementById(hash)?.scrollIntoView({ block: "start" })
  }

  renderActivityHTML() {
    return `
      <div
        data-render-activity
        role="status"
        hidden
        data-testid="render-activity"
        class="rounded-lg border border-info/20 bg-info/10 px-4 py-3 text-sm text-info"
      >
        <div class="flex items-center gap-2">
          <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4 animate-spin" aria-hidden="true">
            <path stroke-linecap="round" stroke-linejoin="round" d="M16.023 9.348h4.992v-.001M2.985 19.644v-4.992m0 0h4.992m-4.993 0 3.181 3.183a8.25 8.25 0 0 0 13.803-3.7M4.031 9.865a8.25 8.25 0 0 1 13.803-3.7l3.181 3.182m0-4.991v4.99" />
          </svg>
          <span data-render-activity-text></span>
        </div>
      </div>`
  }

  scheduleRenderPoll() {
    this.stopRenderPolling()
    this.updateRenderActivity()

    if (this.activeVersionCards().length === 0) return

    this.renderPollTimer = window.setTimeout(
      () => this.pollActiveRenders(),
      this.renderPollIntervalValue,
    )
  }

  stopRenderPolling() {
    if (!this.renderPollTimer) return

    window.clearTimeout(this.renderPollTimer)
    this.renderPollTimer = null
  }

  async pollActiveRenders() {
    this.renderPollTimer = null
    const cards = this.activeVersionCards()
    if (cards.length === 0) {
      this.updateRenderActivity()
      return
    }

    // A hidden tab should not keep hitting the local server.
    if (document.hidden) {
      this.scheduleRenderPoll()
      return
    }

    await Promise.all(cards.map((card) => this.pollVersionCard(card)))
    if (!this.element.isConnected) return

    this.updateRenderActivity()
    if (this.renderPollFailures >= 3) {
      console.error("Could not refresh the render status")
      return
    }

    this.scheduleRenderPoll()
  }

  async pollVersionCard(card) {
    const versionUid = card.dataset.versionUid
    const shotUid = card.dataset.shotUid
    if (!versionUid || !shotUid) return

    try {
      const data = await fetchJson(this.versionUrl(shotUid, versionUid))
      if (!this.element.isConnected || !card.isConnected) return

      this.renderPollFailures = 0
      this.applyVersionUpdate(card, data.shot_version)
    } catch (error) {
      if (error.name === "AbortError") return

      this.renderPollFailures = (this.renderPollFailures ?? 0) + 1
    }
  }

  applyVersionUpdate(card, version) {
    if (!version) return

    if (version.status === "queued" || version.status === "rendering") {
      card.dataset.versionStatus = version.status

      const badge = card.querySelector('[data-testid="version-status"]')
      if (badge) badge.outerHTML = this.versionStatusBadge(version.status).trim()

      const progress = card.querySelector('[data-testid="version-progress"]')
      if (progress) {
        progress.outerHTML = this.progressHTML(version.status, version.progress).trim()
      }
      return
    }

    // The job is terminal: replace only this card so other forms keep their
    // unsaved input. The JSON summary has the same fields the card renders.
    card.outerHTML = this.versionHTML({ uid: version.shot_uid }, version).trim()
  }

  activeVersionCards() {
    return Array.from(this.element.querySelectorAll("[data-version-card]")).filter((card) =>
      ["queued", "rendering"].includes(card.dataset.versionStatus),
    )
  }

  updateRenderActivity() {
    const activity = this.element.querySelector("[data-render-activity]")
    if (!activity) return

    const active = this.activeVersionCards().length > 0
    activity.hidden = !active
    if (!active) return

    const label = activity.querySelector("[data-render-activity-text]")
    if (label) label.textContent = t("project-dashboard-render-background")
  }

  showErrorHTML() {
    if (!this.showErrorValue) return ""

    return `
      <div class="rounded-lg border border-danger/20 bg-danger/10 px-4 py-3 text-sm text-danger" role="alert" data-testid="project-error">
        ${escapeHtml(t("common-error"))}
      </div>`
  }

  projectHeaderHTML(project) {
    const name = escapeHtml(project.name)
    const logline = project.logline
      ? `<p class="max-w-3xl text-sm text-muted-foreground">${escapeHtml(project.logline)}</p>`
      : `<p class="text-sm text-muted-foreground">${escapeHtml(t("projects-no-logline"))}</p>`
    const statusClasses =
      PROJECT_STATUS_STYLES[project.status] ?? PROJECT_STATUS_STYLES.draft
    const sceneCount = Number(this.pageData?.scenes?.length ?? 0)

    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-card p-6 shadow-sm lg:flex-row lg:items-start lg:justify-between" data-testid="project-header">
        <div class="flex min-w-0 flex-col gap-2">
          <div class="flex flex-wrap items-center gap-3">
            <h2 class="text-3xl font-bold text-foreground" data-testid="project-name">${name}</h2>
            <span class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${statusClasses}">
              ${escapeHtml(t(`projects-status-${project.status}`, project.status))}
            </span>
          </div>
          ${logline}
        </div>

        <div class="flex shrink-0 flex-wrap items-center gap-3">
          <div class="rounded-lg border border-line bg-muted px-3 py-2 text-center">
            <p class="text-[10px] font-bold uppercase tracking-wide text-muted-foreground">${escapeHtml(t("project-dashboard-scenes"))}</p>
            <p class="text-lg font-black tabular-nums text-foreground">${sceneCount}</p>
          </div>
          <a href="${escapeHtml(this.assetsUrl())}" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="project-assets">
            ${escapeHtml(t("projects-assets"))}
          </a>
        </div>
      </section>`
  }

  newSceneHTML() {
    return `
      <section id="new-scene" class="rounded-xl border border-line bg-card p-6 shadow-sm" aria-labelledby="new-scene-title">
        <div class="flex flex-col gap-1">
          <h2 id="new-scene-title" class="text-lg font-bold text-foreground">${escapeHtml(t("project-dashboard-new-scene-title"))}</h2>
          <p class="text-sm text-muted-foreground">${escapeHtml(t("project-dashboard-new-scene-body"))}</p>
        </div>

        <form method="post" action="${escapeHtml(this.sceneUrl())}" class="mt-4 grid grid-cols-1 gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_auto] lg:items-end">
          <div class="flex flex-col gap-1.5">
            <label for="scene-slugline" class="text-sm font-medium text-foreground">${escapeHtml(t("project-dashboard-slugline"))}</label>
            <input
              id="scene-slugline"
              name="slugline"
              type="text"
              required
              maxlength="200"
              autocomplete="off"
              placeholder="${escapeHtml(t("project-dashboard-slugline-placeholder"))}"
              class="w-full rounded-lg border border-line bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-primary"
              data-testid="scene-slugline"
            >
          </div>

          <div class="flex flex-col gap-1.5">
            <label for="scene-summary" class="text-sm font-medium text-foreground">${escapeHtml(t("project-dashboard-summary"))}</label>
            <textarea
              id="scene-summary"
              name="summary"
              rows="2"
              maxlength="2000"
              placeholder="${escapeHtml(t("project-dashboard-summary-placeholder"))}"
              class="min-h-20 w-full rounded-lg border border-line bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-primary"
              data-testid="scene-summary"
            ></textarea>
          </div>

          <button type="submit" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="scene-create">
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
              <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
            </svg>
            <span>${escapeHtml(t("project-dashboard-create-scene"))}</span>
          </button>
        </form>
      </section>`
  }

  scenesHTML(scenes) {
    if (scenes.length === 0) {
      return `
        <section class="flex flex-col gap-4" aria-labelledby="scenes-title">
          <h2 id="scenes-title" class="text-xl font-bold text-foreground">${escapeHtml(t("project-dashboard-scenes-title"))}</h2>
          <div class="flex flex-col items-center justify-center rounded-xl border border-dashed border-line bg-card px-6 py-12 text-center" data-testid="scenes-empty">
            <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="mb-2 size-8 text-muted-foreground" aria-hidden="true">
              <path stroke-linecap="round" stroke-linejoin="round" d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5" />
            </svg>
            <h3 class="text-lg font-bold text-foreground">${escapeHtml(t("project-dashboard-empty-title"))}</h3>
            <p class="mt-1 max-w-md text-sm text-muted-foreground">${escapeHtml(t("project-dashboard-empty-body"))}</p>
          </div>
        </section>`
    }

    return `
      <section class="flex flex-col gap-4" aria-labelledby="scenes-title">
        <h2 id="scenes-title" class="text-xl font-bold text-foreground">${escapeHtml(t("project-dashboard-scenes-title"))}</h2>
        <div class="flex flex-col gap-6">
          ${scenes.map((scene) => this.sceneHTML(scene)).join("")}
        </div>
      </section>`
  }

  sceneHTML(scene) {
    const uid = escapeHtml(scene.uid)
    const summary = scene.summary
      ? `<p class="max-w-3xl text-sm text-muted-foreground">${escapeHtml(scene.summary)}</p>`
      : ""
    const shots = scene.shots ?? []

    return `
      <article id="scene-${uid}" class="flex flex-col gap-4 rounded-xl border border-line bg-card p-4 shadow-sm sm:p-6" data-testid="project-scene">
        <header class="flex flex-col gap-2 border-b border-line pb-4">
          <span class="inline-flex w-fit items-center rounded-full border border-primary/20 bg-primary/10 px-2.5 py-1 text-xs font-semibold text-primary">
            ${escapeHtml(t("project-dashboard-scene"))} ${Number(scene.scene_number)}
          </span>
          <h3 class="text-lg font-bold text-foreground">${escapeHtml(scene.slugline)}</h3>
          ${summary}
        </header>

        ${
          shots.length === 0
            ? `<p class="text-sm text-muted-foreground">${escapeHtml(t("project-dashboard-no-shot"))}</p>`
            : `<div class="flex flex-col gap-5">${shots.map((shot) => this.shotHTML(shot)).join("")}</div>`
        }
      </article>`
  }

  shotHTML(shot) {
    const uid = escapeHtml(shot.uid)
    const versions = shot.versions ?? []

    return `
      <section class="flex flex-col gap-4 rounded-xl border border-line bg-background p-4" data-testid="shot-card" data-shot-uid="${uid}">
        <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div class="flex min-w-0 flex-col gap-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="rounded-md border border-line bg-muted px-2 py-1 font-mono text-xs font-semibold text-foreground">${escapeHtml(shot.code)}</span>
              <span class="text-xs text-muted-foreground">${escapeHtml(t("project-dashboard-shot"))}</span>
            </div>
            <h4 class="truncate text-base font-semibold text-foreground">${escapeHtml(shot.title)}</h4>
          </div>

          <form method="post" action="${escapeHtml(this.versionCreateUrl(shot.uid))}">
            <button type="submit" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-3 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="version-new">
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
                <path stroke-linecap="round" stroke-linejoin="round" d="M12 4.5v15m7.5-7.5h-15" />
              </svg>
              <span>${escapeHtml(t("project-dashboard-new-version"))}</span>
            </button>
          </form>
        </div>

        <div class="flex flex-col gap-4">
          ${versions.map((version) => this.versionHTML(shot, version)).join("")}
        </div>
      </section>`
  }

  versionHTML(shot, version) {
    const editable = version.status === "pending" || version.status === "failed"
    const inProgress =
      version.status === "queued" || version.status === "rendering"

    return `
      <section
        id="version-${escapeHtml(version.uid)}"
        class="flex flex-col gap-4 rounded-lg border border-line bg-card p-4"
        data-testid="version-card"
        data-version-card
        data-version-uid="${escapeHtml(version.uid)}"
        data-version-status="${escapeHtml(version.status)}"
        data-shot-uid="${escapeHtml(shot.uid)}"
      >
        <header class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
          <div class="flex flex-wrap items-center gap-2">
            <span class="inline-flex items-center rounded-md border border-line bg-muted px-2 py-1 text-xs font-semibold text-foreground">
              ${escapeHtml(t("project-dashboard-version"))} ${Number(version.version_number)}
            </span>
            ${this.versionStatusBadge(version.status)}
          </div>

          ${
            editable
              ? `<form method="post" action="${escapeHtml(this.versionRenderUrl(shot.uid, version.uid))}">
                  <button type="submit" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="version-render">
                    <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" class="size-4" aria-hidden="true">
                      <path stroke-linecap="round" stroke-linejoin="round" d="M5.25 5.653c0-.856.917-1.398 1.667-.986l11.54 6.347a1.125 1.125 0 0 1 0 1.972l-11.54 6.347a1.125 1.125 0 0 1-1.667-.986V5.653Z" />
                    </svg>
                    <span>${escapeHtml(t("project-dashboard-render"))}</span>
                  </button>
                </form>`
              : ""
          }
        </header>

        ${inProgress ? this.progressHTML(version.status, version.progress) : ""}
        ${version.status === "failed" ? this.failedHTML(version.error_message) : ""}
        ${version.status === "completed" ? this.completedHTML() : ""}
        ${editable ? this.versionFormHTML(shot, version) : this.promptReadonlyHTML(version)}
        ${this.outputsHTML(version.outputs ?? [])}
      </section>`
  }

  versionStatusBadge(status) {
    const style = VERSION_STATUS_STYLES[status] ?? VERSION_STATUS_STYLES.pending
    return `
      <span class="inline-flex items-center gap-1.5 rounded-full border px-2.5 py-1 text-xs font-medium ${style.classes}" data-testid="version-status">
        <span class="h-1.5 w-1.5 rounded-full ${style.dot}"></span>
        ${escapeHtml(t(`render-status-${status}`, status))}
      </span>`
  }

  progressHTML(status, progress) {
    const percent = Math.max(0, Math.min(100, Number(progress) || 0))
    const label =
      status === "queued" ? t("render-status-queued") : t("project-dashboard-rendering")
    return `
      <div class="flex flex-col gap-1.5" role="status" data-testid="version-progress">
        <div class="flex items-center justify-between gap-2 text-xs text-muted-foreground">
          <span>${escapeHtml(label)}</span>
          <span class="tabular-nums text-foreground">${percent}%</span>
        </div>
        <div class="h-1.5 w-full overflow-hidden rounded-full bg-muted" aria-hidden="true">
          <div class="h-full rounded-full bg-info" style="width: ${percent}%"></div>
        </div>
      </div>`
  }

  failedHTML(message) {
    return `
      <div class="rounded-lg border border-danger/20 bg-danger/10 px-3 py-2 text-sm text-danger" role="alert">
        <span class="font-medium">${escapeHtml(t("project-dashboard-failed"))}</span>${message ? `: ${escapeHtml(message)}` : ""}
      </div>`
  }

  completedHTML() {
    return `
      <p class="rounded-lg border border-success/20 bg-success/10 px-3 py-2 text-sm text-success">
        ${escapeHtml(t("project-dashboard-completed-hint"))}
      </p>`
  }

  versionFormHTML(shot, version) {
    return `
      <form method="post" action="${escapeHtml(this.versionUrl(shot.uid, version.uid))}" class="flex flex-col gap-3">
        <div class="flex flex-col gap-1.5">
          <label for="director-prompt-${escapeHtml(version.uid)}" class="text-sm font-medium text-foreground">${escapeHtml(t("project-dashboard-prompt"))}</label>
          <textarea
            id="director-prompt-${escapeHtml(version.uid)}"
            name="director_prompt"
            rows="4"
            maxlength="8000"
            placeholder="${escapeHtml(t("project-dashboard-prompt-placeholder"))}"
            class="min-h-28 w-full rounded-lg border border-line bg-card px-3 py-2 text-sm text-foreground outline-none placeholder:text-muted-foreground focus:ring-2 focus:ring-primary"
            data-testid="version-prompt"
          >${escapeHtml(version.director_prompt ?? "")}</textarea>
        </div>

        <div class="flex flex-col gap-3 sm:flex-row sm:items-end sm:justify-between">
          <div class="flex flex-col gap-1.5 sm:w-64">
            <label for="adapter-key-${escapeHtml(version.uid)}" class="text-sm font-medium text-foreground">${escapeHtml(t("project-dashboard-renderer"))}</label>
            <select
              id="adapter-key-${escapeHtml(version.uid)}"
              name="adapter_key"
              class="w-full cursor-pointer rounded-lg border border-line bg-card py-2 pl-3 pr-10 text-sm text-foreground outline-none focus:ring-2 focus:ring-primary"
              data-testid="version-renderer"
            >
              ${this.rendererOptionsHTML(version)}
            </select>
          </div>

          <button type="submit" class="inline-flex cursor-pointer items-center justify-center gap-2 rounded-lg border border-line bg-card px-4 py-2 text-sm font-medium text-foreground hover:bg-muted focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary" data-testid="version-save">
            ${escapeHtml(t("project-dashboard-save"))}
          </button>
        </div>
      </form>`
  }

  promptReadonlyHTML(version) {
    const prompt = version.director_prompt
      ? `<p class="whitespace-pre-wrap rounded-lg border border-line bg-muted px-3 py-2 text-sm text-muted-foreground">${escapeHtml(version.director_prompt)}</p>`
      : `<p class="text-sm text-muted-foreground">${escapeHtml(t("project-dashboard-no-prompt"))}</p>`
    const rendererKey = version.adapter_key ?? "mock"

    return `
      <div class="flex flex-col gap-1.5">
        <p class="text-sm font-medium text-foreground">${escapeHtml(t("project-dashboard-prompt"))}</p>
        ${prompt}
        <p class="text-xs text-muted-foreground">${escapeHtml(t("project-dashboard-renderer"))}: ${escapeHtml(t(`renderer-${rendererKey}`, rendererKey))}</p>
      </div>`
  }

  rendererOptionsHTML(version) {
    const keys = this.pageData?.renderer_keys ?? []
    return keys
      .map((key) => {
        const selected = version.adapter_key === key ? "selected" : ""
        return `<option value="${escapeHtml(key)}" ${selected}>${escapeHtml(t(`renderer-${key}`, key))}</option>`
      })
      .join("")
  }

  outputsHTML(outputs) {
    return `
      <div class="flex flex-col gap-2 border-t border-line pt-3">
        <p class="text-xs font-bold uppercase tracking-wide text-muted-foreground">${escapeHtml(t("project-dashboard-outputs"))}</p>
        ${
          outputs.length === 0
            ? `<p class="text-sm text-muted-foreground">${escapeHtml(t("project-dashboard-no-outputs"))}</p>`
            : `<div class="grid grid-cols-1 gap-4 md:grid-cols-2 xl:grid-cols-3" data-testid="version-outputs">
                ${outputs.map((output) => this.outputHTML(output)).join("")}
              </div>`
        }
      </div>`
  }

  outputHTML(output) {
    const file = output.file
    const contentUrl = file?.content_url
    const name = file?.original_name ?? ""
    const mediaType = output.media_type
    let media = ""

    if (contentUrl) {
      if (mediaType === "image") {
        media = `<img src="${escapeHtml(contentUrl)}" alt="${escapeHtml(name)}" class="h-40 w-full rounded-lg border border-line object-cover" loading="lazy">`
      } else if (mediaType === "video") {
        const type = output.mime_type ? ` type="${escapeHtml(output.mime_type)}"` : ""
        media = `<video controls preload="metadata" class="aspect-video w-full rounded-lg border border-line bg-muted">
          <source src="${escapeHtml(contentUrl)}"${type}>
        </video>`
      } else if (mediaType === "audio") {
        media = `<audio controls preload="metadata" class="w-full" src="${escapeHtml(contentUrl)}"></audio>`
      }
    } else {
      media = `<div class="flex h-24 items-center justify-center rounded-lg border border-dashed border-line bg-muted text-xs text-muted-foreground">
        ${escapeHtml(t("project-dashboard-file-unavailable"))}
      </div>`
    }

    return `
      <article class="flex flex-col gap-2 rounded-lg border border-line bg-card p-3" data-testid="version-output">
        ${media}
        <div class="flex flex-wrap items-center justify-between gap-2">
          <span class="min-w-0 truncate text-xs font-medium text-foreground">${escapeHtml(name)}</span>
          ${
            contentUrl
              ? `<a href="${escapeHtml(contentUrl)}" download class="inline-flex cursor-pointer items-center gap-1 text-xs font-medium text-primary underline-offset-4 hover:text-primary/80 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary">
                  ${escapeHtml(t("project-dashboard-download"))}
                </a>`
              : ""
          }
        </div>
      </article>`
  }

  sceneUrl() {
    return this.expand(this.sceneUrlTemplateValue, { uid: this.pageData.project.uid })
  }

  versionCreateUrl(shotUid) {
    return this.expand(this.versionCreateUrlTemplateValue, {
      uid: this.pageData.project.uid,
      shot_uid: shotUid,
    })
  }

  versionUrl(shotUid, versionUid) {
    return this.expand(this.versionUrlTemplateValue, {
      uid: this.pageData.project.uid,
      shot_uid: shotUid,
      version_uid: versionUid,
    })
  }

  versionRenderUrl(shotUid, versionUid) {
    return this.expand(this.versionRenderUrlTemplateValue, {
      uid: this.pageData.project.uid,
      shot_uid: shotUid,
      version_uid: versionUid,
    })
  }

  assetsUrl() {
    return this.expand(this.assetsUrlTemplateValue, { uid: this.pageData.project.uid })
  }

  expand(template, values) {
    return Object.entries(values).reduce(
      (url, [key, value]) => url.replace(`{${key}}`, encodeURIComponent(value)),
      template,
    )
  }
}
