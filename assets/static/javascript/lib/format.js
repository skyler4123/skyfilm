const dateFormatter = new Intl.DateTimeFormat(document.documentElement.lang || "en", {
  dateStyle: "medium",
})

export function formatDate(value) {
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? "" : dateFormatter.format(date)
}
