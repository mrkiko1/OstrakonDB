import { describe, expect, test } from "bun:test"

// the design document is kept out of the repository, so these run only where it is
const file = Bun.file(new URL("../../../DESIGN.md", import.meta.url))
const present = await file.exists()
const design = present ? await file.text() : ""
const css = await Bun.file(new URL("./theme.css", import.meta.url)).text()

// the value of `key: "#..."` inside a top level block of DESIGN.md's token list
const token = (block: string, key: string) => {
  const body = design.split(`\n${block}:`)[1]?.split(/\n(?=\S)/)[0] ?? ""
  return body.match(new RegExp(`\\n\\s+${key}: "(#[0-9a-f]{6}|rgb\\([^)]*\\))"`))?.[1]
}
const variable = (selector: string, name: string) => {
  const body = css.split(`\n${selector} {`)[1]?.split("\n}")[0] ?? ""
  return body.match(new RegExp(`--${name}: (#[0-9a-f]{6}|rgb\\([^)]*\\));`))?.[1]
}

const light: [string, string, string][] = [
  ["colour", "brand-500", "accent"],
  ["colour", "brand-hover", "accent-hover"],
  ["colour", "control", "default"],
  ["colour", "selection", "selection"],
  ["colour", "page", "background"],
  ["colour", "fill", "surface-secondary"],
  ["colour", "border", "border"],
  ["colour", "divider", "separator"],
  ["colour", "field-border", "field-border"],
  ["colour", "text", "foreground"],
  ["colour", "text-muted", "muted"],
  ["status", "danger", "danger"],
  ["status", "warning", "warning"],
  ["status", "success", "success"],
]
const dark: [string, string][] = [
  ["page", "background"],
  ["surface", "surface"],
  ["fill", "surface-secondary"],
  ["text", "foreground"],
  ["text-muted", "muted"],
  ["link", "link"],
  ["danger", "danger"],
  ["warning", "warning"],
  ["success", "success"],
]

describe.skipIf(!present)("theme matches DESIGN.md", () => {
  test.each(light)("light %s.%s", (block, key, name) => {
    const want = token(block, key)
    expect(want).toBeDefined()
    expect(variable(":root", name)).toBe(want as string)
  })
  test.each(dark)("dark %s", (key, name) => {
    const want = token("dark", key)
    expect(want).toBeDefined()
    expect(variable(':root[data-theme="dark"]', name)).toBe(want as string)
  })
})
