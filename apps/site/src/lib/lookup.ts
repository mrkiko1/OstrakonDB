export type Entry = {
  value: string
  tier: "confirmed" | "verified"
  category: string
  firstSeen: string
  lastSeen: string
  expires: string
}

/** What a person pasted, as it is compared: no scheme, no query, no trailing slash, lowercase host. */
export function normalize(input: string): string {
  const bare =
    input
      .trim()
      .replace(/^[a-z][a-z0-9+.-]*:\/\//i, "")
      .split(/[?#]/)[0] ?? ""
  const [host = "", ...path] = bare.replace(/\/+$/, "").split("/")
  return [host.slice(host.lastIndexOf("@") + 1).toLowerCase(), ...path].join("/")
}

export const find = (entries: Entry[], input: string) => entries.find((entry) => entry.value === normalize(input))
