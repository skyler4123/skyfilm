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

/**
 * Resolve a plural label stored as `<key>-one` / `<key>-other`.
 *
 * The dictionary intentionally has no interpolation; callers render the
 * number separately and use this for the following noun.
 */
export function tPlural(key, count, fallback = null) {
  const category = new Intl.PluralRules(document.documentElement.lang || "en").select(Number(count))
  const other = fallback ?? t(`${key}-other`, key)
  return t(`${key}-${category}`, other)
}
