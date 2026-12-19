// Ported from Keroku's lib/appleCorners.ts with its corners.css.
const MIN_RADIUS = 4.5
const MAX_RADIUS = 32
export const APPLE_CURVE_EXTENT = 1.52866483
// Longest wait for React to hydrate an element, after which one it never will (raw HTML) is drawn anyway.
const HYDRATION_WAIT_MS = 5000

type Edge = { color: string; width: number }
type Shadow = { blur: number; color: string; inset: boolean; spread: number; x: number; y: number }

function isVisible(color: string): boolean {
  return color !== "rgba(0, 0, 0, 0)" && color !== "transparent"
}

function splitShadows(value: string): string[] {
  const parts: string[] = []
  let depth = 0
  let start = 0
  for (let i = 0; i < value.length; i++) {
    if (value[i] === "(") depth++
    if (value[i] === ")") depth--
    if (value[i] === "," && depth === 0) {
      parts.push(value.slice(start, i).trim())
      start = i + 1
    }
  }
  if (start < value.length) parts.push(value.slice(start).trim())
  return parts
}

function readShadows(value: string): Shadow[] {
  if (value === "none") return []
  return splitShadows(value).flatMap((part) => {
    const color = part.match(/rgba?\([^)]*\)/)?.[0]
    const lengths = [...part.matchAll(/(-?\d+(?:\.\d+)?)px/g)].map((match) => Number(match[1]))
    if (!color || lengths.length < 2) return []
    return [{ color, inset: /\binset\b/.test(part), x: lengths[0] ?? 0, y: lengths[1] ?? 0, blur: lengths[2] ?? 0, spread: lengths[3] ?? 0 }]
  })
}

function isRing(shadow: Shadow): boolean {
  return shadow.x === 0 && shadow.y === 0 && shadow.blur === 0 && shadow.spread > 0 && shadow.spread <= 2
}

function edgeFor(style: CSSStyleDeclaration, shadows: Shadow[]): Edge | null {
  const widths = [style.borderTopWidth, style.borderRightWidth, style.borderBottomWidth, style.borderLeftWidth].map(Number.parseFloat)
  const styles = [style.borderTopStyle, style.borderRightStyle, style.borderBottomStyle, style.borderLeftStyle]
  const colors = [style.borderTopColor, style.borderRightColor, style.borderBottomColor, style.borderLeftColor]
  const uniform = widths.every((width) => width === widths[0]) && styles.every((kind) => kind === styles[0]) && colors.every((color) => color === colors[0])
  const [width = 0] = widths
  const [color = ""] = colors
  if (uniform && width > 0 && width <= 2 && isVisible(color)) return { color, width }

  const ring = shadows.find((shadow) => isRing(shadow) && isVisible(shadow.color))
  if (ring) return { color: ring.color, width: ring.spread }
  return null
}

function filterFor(style: CSSStyleDeclaration, shadows: Shadow[], native: boolean): string | null {
  if (native) return null
  const drops = shadows
    .filter((shadow) => !shadow.inset && !isRing(shadow) && isVisible(shadow.color))
    .map((shadow) => `drop-shadow(${shadow.x}px ${shadow.y}px ${Math.max(0, shadow.blur + shadow.spread)}px ${shadow.color})`)
  if (!drops.length) return null
  return style.filter === "none" ? drops.join(" ") : `${style.filter} ${drops.join(" ")}`
}

function pseudoIsFree(element: HTMLElement, pseudo: "before" | "after"): boolean {
  const content = getComputedStyle(element, `::${pseudo}`).content
  return content === "none" || content === "normal"
}

function clear(element: HTMLElement): void {
  delete element.dataset.appleCorner
  delete element.dataset.appleEdge
  delete element.dataset.applePosition
  delete element.dataset.appleShadow
  element.style.removeProperty("--apple-filter")
  element.style.removeProperty("--apple-edge")
  for (const name of ["tl", "tr", "br", "bl"]) element.style.removeProperty(`--corner-${name}`)
  element.style.removeProperty("--edge-width")
}

export function continuousRadii(values: string[], width: number, height: number): number[] | null {
  const radii = values.map(Number.parseFloat)
  if (!radii.every(Number.isFinite)) return null
  const active = radii.filter((radius) => radius > 0)
  if (!active.length || active.some((radius) => radius < MIN_RADIUS || radius > MAX_RADIUS)) return null

  const shortest = Math.min(width, height)
  if (shortest < 1 || Math.max(...active) >= shortest / 2 - 0.25) return null
  return radii
}

export function continuousExtents(radii: number[], width: number, height: number): number[] {
  const half = Math.min(width, height) / 2
  return radii.map((radius) => (radius ? Math.min(radius * APPLE_CURVE_EXTENT, half) : 0))
}

function cornerFor(element: HTMLElement, style: CSSStyleDeclaration, native: boolean): string | null {
  const radii = continuousRadii(
    [style.borderTopLeftRadius, style.borderTopRightRadius, style.borderBottomRightRadius, style.borderBottomLeftRadius],
    element.offsetWidth,
    element.offsetHeight,
  )
  if (!radii) return null
  const shadows = readShadows(style.boxShadow)
  const edge = native ? null : edgeFor(style, shadows)
  const filter = filterFor(style, shadows, native)
  const before = edge && pseudoIsFree(element, "before")
  const after = edge && !before && pseudoIsFree(element, "after")
  const pseudo = before ? "before" : after ? "after" : null
  return [...radii, pseudo ?? "", edge?.color ?? "", edge?.width ?? "", filter ?? ""].join("|")
}

function isApplied(element: HTMLElement, signature: string | null, native: boolean): boolean {
  if (!signature) return false
  if (!element.hasAttribute("data-apple-corner") || !element.style.getPropertyValue("--corner-tl")) return false
  if (native) return true
  const [, , , , , pseudo, , , filter] = signature.split("|")
  return (!pseudo || Boolean(element.style.getPropertyValue("--apple-edge"))) && (!filter || Boolean(element.style.getPropertyValue("--apple-filter")))
}

// Changing server rendered markup before React has claimed it is a hydration mismatch.
export function unclaimed(element: object): boolean {
  return !Object.keys(element).some((key) => key.startsWith("__reactFiber$"))
}

export function observeAppleCorners(): () => void {
  if (!CSS.supports("clip-path", "shape(from 0px 0px, close)")) return () => {}
  const native = CSS.supports("border-shape", "shape(from 0px 0px, close)")
  const seen = new WeakMap<HTMLElement, string>()
  const resize = new ResizeObserver(schedule)
  let frame = 0
  let observer: MutationObserver | null = null
  const deadline = performance.now() + HYDRATION_WAIT_MS
  let waiting = false
  let retry: ReturnType<typeof setTimeout> | undefined

  function update(element: HTMLElement): void {
    if (performance.now() < deadline && unclaimed(element)) {
      waiting = true
      return
    }
    const style = getComputedStyle(element)
    const signature = cornerFor(element, style, native)
    if (!signature) {
      if (seen.has(element)) {
        clear(element)
        seen.delete(element)
        resize.unobserve(element)
      }
      return
    }
    if (seen.get(element) === signature && isApplied(element, signature, native)) return
    seen.set(element, signature)
    const radii = signature.split("|").slice(0, 4).map(Number)
    const extents = continuousExtents(radii, element.offsetWidth, element.offsetHeight)
    const [tl = "0px", tr = "0px", br = "0px", bl = "0px"] = extents.map((extent) => `${extent}px`)
    element.dataset.appleCorner = ""
    element.style.setProperty("--corner-tl", tl)
    element.style.setProperty("--corner-tr", tr)
    element.style.setProperty("--corner-br", br)
    element.style.setProperty("--corner-bl", bl)
    resize.observe(element)

    if (native) return
    const shadows = readShadows(style.boxShadow)
    const edge = edgeFor(style, shadows)
    const filter = filterFor(style, shadows, false)
    const before = edge && pseudoIsFree(element, "before")
    const after = edge && !before && pseudoIsFree(element, "after")
    if (before || after) {
      element.dataset.appleEdge = before ? "before" : "after"
      element.style.setProperty("--apple-edge", edge.color)
      element.style.setProperty("--edge-width", `${edge.width}px`)
      if (style.position === "static") element.dataset.applePosition = ""
    }
    if (filter) {
      element.dataset.appleShadow = ""
      element.style.setProperty("--apple-filter", filter)
    }
  }

  function scan(root: ParentNode): void {
    if (root instanceof HTMLElement) update(root)
    for (const element of root.querySelectorAll<HTMLElement>("*")) update(element)
  }

  function flush(): void {
    frame = 0
    observer?.disconnect()
    observer?.takeRecords()
    waiting = false
    scan(document.body)
    // Hydrating changes no markup, so the observer alone would never come back for what was skipped.
    clearTimeout(retry)
    if (waiting) retry = setTimeout(schedule, 250)
    observer?.observe(document.documentElement, { attributes: true, attributeFilter: ["class", "style", "data-theme"], childList: true, subtree: true })
  }

  function schedule(): void {
    if (!frame) frame = requestAnimationFrame(flush)
  }

  observer = new MutationObserver(schedule)
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ["class", "style", "data-theme"], childList: true, subtree: true })
  window.addEventListener("resize", schedule, { passive: true })
  flush()
  return () => {
    cancelAnimationFrame(frame)
    clearTimeout(retry)
    observer?.disconnect()
    resize.disconnect()
    window.removeEventListener("resize", schedule)
  }
}
