import { Controller } from "@hotwired/stimulus"
import dayjs from "dayjs"

export default class extends Controller {
  static targets = ["output"]

  connect() {
    this.outputTarget.textContent = dayjs().format("dddd, D MMMM YYYY")
  }
}
