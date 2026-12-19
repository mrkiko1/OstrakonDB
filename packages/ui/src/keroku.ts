import { observeAppleCorners } from "./appleCorners"

/** What Keroku sets up once for every page: continuous corners, and focus rings only for the keyboard. */
export function startPage(): void {
  observeAppleCorners()
  const root = document.documentElement
  const pointer = () => {
    root.dataset.modality = "pointer"
  }
  pointer()
  document.addEventListener("pointerdown", pointer, true)
  document.addEventListener(
    "keydown",
    (e) => {
      if (e.key === "Tab") root.dataset.modality = "keyboard"
    },
    true,
  )
}
