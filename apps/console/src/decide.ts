import type { Staff } from "@ostrakondb/client"

export type Category = Staff.Category

/** Number keys pick these in order; adult bait is last and takes domains and links only. */
const all: [Category, string][] = [
  ["casino", "Casino"],
  ["crypto", "Crypto"],
  ["gift-phishing", "Gift phishing"],
  ["qr-login", "QR login"],
  ["fake-staff", "Fake staff"],
  ["investment", "Investment"],
  ["job-offer", "Job offer"],
  ["malware", "Malware"],
  ["spam", "Spam"],
  ["adult-bait", "Adult bait"],
]

/** Images never go in as adult bait: that category takes domains and links only. */
export const categories = (isImage: boolean) => (isImage ? all.slice(0, 9) : all)

export const categoryName = (value: Category) => all.find(([v]) => v === value)?.[1] ?? value

/** The category a number key picks: 1 to 9, then 0 for the tenth. */
export function categoryFor(key: string, isImage: boolean): Category | undefined {
  if (!/^[0-9]$/.test(key)) return undefined
  return categories(isImage)[key === "0" ? 9 : Number(key) - 1]?.[0]
}
