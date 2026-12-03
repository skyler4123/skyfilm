import { Controller } from "@hotwired/stimulus"

import { fetchJson } from "../lib/api.js"

export default class extends Controller {
  async signOut() {
    try {
      await fetchJson("/logout", { method: "POST" })
    } finally {
      window.location.assign("/login")
    }
  }
}
