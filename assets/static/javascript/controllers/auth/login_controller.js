import { Controller } from "@hotwired/stimulus"

import { ApiError, fetchJson } from "../../lib/api.js"

export default class extends Controller {
  static targets = ["email", "password", "submit", "error"]
  static values = { returnTo: String, invalid: String, networkError: String }

  connect() {
    this.element.setAttribute("data-auth--login-ready", "true")
  }

  async submit(event) {
    event.preventDefault()
    this.hideError()
    this.submitTarget.disabled = true

    try {
      await fetchJson("/api/auth/login", {
        method: "POST",
        body: JSON.stringify({
          email: this.emailTarget.value.trim(),
          password: this.passwordTarget.value,
        }),
      })
      window.location.assign(this.returnToValue || "/projects")
    } catch (error) {
      const message =
        error instanceof ApiError && error.status === 401
          ? this.invalidValue
          : this.networkErrorValue
      this.showError(message)
    } finally {
      this.submitTarget.disabled = false
    }
  }

  showError(message) {
    this.errorTarget.textContent = message
    this.errorTarget.classList.remove("hidden")
  }

  hideError() {
    this.errorTarget.textContent = ""
    this.errorTarget.classList.add("hidden")
  }
}
