// Adapted from hotwired/stimulus-rails (MIT):
// https://github.com/hotwired/stimulus-rails/blob/main/app/assets/javascripts/stimulus-loading.js
//
// This app serves controller files directly from assets/static instead of an
// asset pipeline, so the dynamic import appends the ".js" extension.

const controllerAttribute = "data-controller"
const pending = new Set()

export function lazyLoadControllersFrom(under, application, element = document) {
  lazyLoadExistingControllers(under, application, element)
  lazyLoadNewControllers(under, application, element)
}

function lazyLoadExistingControllers(under, application, element) {
  queryControllerNamesWithin(element).forEach((controllerName) =>
    loadController(controllerName, under, application)
  )
}

function lazyLoadNewControllers(under, application, element) {
  new MutationObserver((mutationsList) => {
    for (const { attributeName, target, type } of mutationsList) {
      switch (type) {
        case "attributes":
          if (attributeName === controllerAttribute && target.getAttribute(controllerAttribute)) {
            extractControllerNamesFrom(target).forEach((controllerName) =>
              loadController(controllerName, under, application)
            )
          }
          break
        case "childList":
          lazyLoadExistingControllers(under, application, target)
          break
      }
    }
  }).observe(element, {
    attributeFilter: [controllerAttribute],
    subtree: true,
    childList: true,
  })
}

function queryControllerNamesWithin(element) {
  return Array.from(element.querySelectorAll(`[${controllerAttribute}]`))
    .map(extractControllerNamesFrom)
    .flat()
}

function extractControllerNamesFrom(element) {
  return element
    .getAttribute(controllerAttribute)
    .split(/\s+/)
    .filter((content) => content.length)
}

function loadController(name, under, application) {
  if (!canRegisterController(name, application) || pending.has(name)) return

  pending.add(name)
  import(controllerFilename(name, under))
    .then((module) => registerController(name, module, application))
    .catch((error) => console.error(`Failed to autoload controller: ${name}`, error))
    .finally(() => pending.delete(name))
}

function controllerFilename(name, under) {
  return `${under}/${name.replace(/--/g, "/").replace(/-/g, "_")}_controller.js`
}

function registerController(name, module, application) {
  if (canRegisterController(name, application)) {
    application.register(name, module.default)
  }
}

function canRegisterController(name, application) {
  return !application.router.modulesByIdentifier.has(name)
}
