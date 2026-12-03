let dictionary = null

function loadDictionary() {
  if (dictionary) return dictionary

  const element = document.getElementById("client-i18n")
  if (!element) {
    dictionary = {}
    return dictionary
  }

  try {
    dictionary = JSON.parse(element.textContent)
  } catch (error) {
    console.error("Could not parse the client i18n dictionary", error)
    dictionary = {}
  }

  return dictionary
}

export function t(key, fallback = key) {
  const value = loadDictionary()[key]
  return typeof value === "string" ? value : fallback
}
