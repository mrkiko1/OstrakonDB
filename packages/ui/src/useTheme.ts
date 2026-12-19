import { useEffect, useState } from "react"
import { flushSync } from "react-dom"

const KEY = "ostrakonTheme"

/** Dark belongs to the dashboard alone: it is taken off again when the dashboard is left. */
export function useTheme() {
  const [dark, setDark] = useState(() => localStorage.getItem(KEY) === "dark")
  useEffect(() => {
    const root = document.documentElement
    root.dataset.theme = dark ? "dark" : "light"
    root.classList.toggle("dark", dark)
    localStorage.setItem(KEY, dark ? "dark" : "light")
    return () => {
      root.dataset.theme = "light"
      root.classList.remove("dark")
    }
  }, [dark])

  const toggle = () => {
    const flip = () => flushSync(() => setDark((d) => !d))
    if (document.startViewTransition) document.startViewTransition(flip)
    else flip()
  }
  return [dark, toggle] as const
}
