export class ApiError extends Error {
  constructor(status, payload) {
    super(`Request failed with status ${status}`)
    this.name = "ApiError"
    this.status = status
    this.payload = payload
  }
}

export async function fetchJson(url, options = {}) {
  const headers = new Headers(options.headers)
  headers.set("Accept", "application/json")
  const isFormData = options.body instanceof FormData
  if (options.body != null && !isFormData && !headers.has("Content-Type")) {
    headers.set("Content-Type", "application/json")
  }

  const response = await fetch(url, {
    credentials: "same-origin",
    ...options,
    headers,
  })
  const payload = await response.json().catch(() => null)

  if (!response.ok) throw new ApiError(response.status, payload)
  return payload
}
