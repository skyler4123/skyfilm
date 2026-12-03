const TOAST_TONES = {
  success: "border-success/20 bg-success/10 text-success",
  danger: "border-danger/20 bg-danger/10 text-danger",
  info: "border-info/20 bg-info/10 text-info",
}

export function showToast(message, tone = "success") {
  const root = document.getElementById("toast-root")
  if (!root) return

  const toast = document.createElement("div")
  toast.className = `pointer-events-auto rounded-lg border px-3 py-2 text-sm shadow-lg ${TOAST_TONES[tone] ?? TOAST_TONES.success}`
  toast.setAttribute("role", "status")
  toast.dataset.testid = "toast"
  toast.textContent = message
  root.append(toast)
  window.setTimeout(() => toast.remove(), 3500)
}
