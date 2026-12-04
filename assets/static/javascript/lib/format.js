const language = document.documentElement.lang || "en"

const dateFormatter = new Intl.DateTimeFormat(language, {
  dateStyle: "medium",
})

const numberFormatter = new Intl.NumberFormat(language)

const relativeFormatter = new Intl.RelativeTimeFormat(language, {
  numeric: "auto",
})

const COMMON_ASPECT_RATIOS = [
  [2.39, "2.39:1"],
  [2.35, "2.35:1"],
  [2.2, "2.2:1"],
  [2, "2:1"],
  [1.85, "1.85:1"],
  [16 / 9, "16:9"],
  [3 / 2, "3:2"],
  [4 / 3, "4:3"],
  [1, "1:1"],
  [4 / 5, "4:5"],
  [9 / 16, "9:16"],
]

export function formatDate(value) {
  const date = new Date(value)
  return Number.isNaN(date.getTime()) ? "" : dateFormatter.format(date)
}

export function formatNumber(value) {
  const number = Number(value)
  return Number.isFinite(number) ? numberFormatter.format(number) : ""
}

export function formatRelativeTime(value) {
  const date = new Date(value)
  if (Number.isNaN(date.getTime())) return ""

  const diff = date.getTime() - Date.now()
  const absolute = Math.abs(diff)
  const minute = 60_000
  const hour = 60 * minute
  const day = 24 * hour
  const week = 7 * day

  if (absolute < minute) return relativeFormatter.format(Math.round(diff / 1000), "second")
  if (absolute < hour) return relativeFormatter.format(Math.round(diff / minute), "minute")
  if (absolute < day) return relativeFormatter.format(Math.round(diff / hour), "hour")
  if (absolute < week) return relativeFormatter.format(Math.round(diff / day), "day")
  return formatDate(value)
}

export function formatAspectRatio(width, height) {
  const aspectWidth = Number(width)
  const aspectHeight = Number(height)
  if (!aspectWidth || !aspectHeight) return ""

  const ratio = aspectWidth / aspectHeight
  const common = COMMON_ASPECT_RATIOS.find(([value]) => Math.abs(ratio - value) < 0.01)
  if (common) return common[1]

  const divisor = greatestCommonDivisor(aspectWidth, aspectHeight)
  if (divisor > 1) {
    const reducedWidth = aspectWidth / divisor
    const reducedHeight = aspectHeight / divisor
    if (reducedWidth <= 50 && reducedHeight <= 50) {
      return `${reducedWidth}:${reducedHeight}`
    }
  }

  return `${ratio.toFixed(2)}:1`
}

export function formatFps(value) {
  const fps = Number(value)
  if (!Number.isFinite(fps) || fps <= 0) return ""
  return `${numberFormatter.format(fps)} fps`
}

export function formatBytes(value) {
  const bytes = Number(value)
  if (!Number.isFinite(bytes) || bytes < 0) return ""

  const units = ["B", "KB", "MB", "GB", "TB"]
  let scaled = bytes
  let unit = 0
  while (scaled >= 1024 && unit < units.length - 1) {
    scaled /= 1024
    unit += 1
  }

  const digits = unit === 0 || scaled >= 10 ? 0 : 1
  return `${numberFormatter.format(Number(scaled.toFixed(digits)))} ${units[unit]}`
}

export function formatResolution(width, height) {
  const pixelWidth = Number(width)
  const pixelHeight = Number(height)
  if (!pixelWidth || !pixelHeight) return ""
  return `${formatNumber(pixelWidth)} × ${formatNumber(pixelHeight)}`
}

function greatestCommonDivisor(left, right) {
  let a = Math.abs(Math.round(left))
  let b = Math.abs(Math.round(right))

  while (b) {
    const remainder = a % b
    a = b
    b = remainder
  }

  return a
}
