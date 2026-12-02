import { Controller } from "@hotwired/stimulus"

export default class extends Controller {
  static targets = ["count"]
  static values = { count: { type: Number, default: 0 } }

  increment() {
    this.countValue = this.countValue + 1
    this.countTarget.textContent = this.countValue
  }
}
