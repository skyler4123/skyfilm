import { Application } from "@hotwired/stimulus"
import { lazyLoadControllersFrom } from "./stimulus-loading.js"

const application = Application.start()
application.debug = false
window.Stimulus = application

lazyLoadControllersFrom("controllers", application)
