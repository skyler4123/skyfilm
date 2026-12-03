import { Controller } from "@hotwired/stimulus"

const STORAGE_KEY = "skyfilm-theme"

export default class extends Controller {
  static targets = ["button"]

  connect() {
    this.media = window.matchMedia("(prefers-color-scheme: dark)")
    this.onSystemChange = this.onSystemChange.bind(this)
    this.media.addEventListener("change", this.onSystemChange)
    this.syncButton()
    this.element.setAttribute("data-darkmode-ready", "true")
  }

  disconnect() {
    this.media.removeEventListener("change", this.onSystemChange)
  }

  toggle() {
    const dark = !document.documentElement.classList.contains("dark")
    this.apply(dark)

    try {
      localStorage.setItem(STORAGE_KEY, dark ? "dark" : "light")
    } catch (_) {
      // Storage can be unavailable in private browsing; the toggle still works.
    }

    this.syncButton()
  }

  onSystemChange(event) {
    if (this.storedTheme() !== null) return

    this.apply(event.matches)
    this.syncButton()
  }

  apply(dark) {
    document.documentElement.classList.toggle("dark", dark)
  }

  storedTheme() {
    try {
      const value = localStorage.getItem(STORAGE_KEY)
      return value === "dark" || value === "light" ? value : null
    } catch (_) {
      return null
    }
  }

  syncButton() {
    if (!this.hasButtonTarget) return

    const dark = document.documentElement.classList.contains("dark")
    this.buttonTarget.setAttribute("aria-pressed", String(dark))
    this.buttonTarget.setAttribute(
      "aria-label",
      dark ? "Switch to light mode" : "Switch to dark mode"
    )
  }
}
