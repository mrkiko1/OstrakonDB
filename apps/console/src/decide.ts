const image = ["Casino", "Crypto", "Gift phishing", "QR login", "Fake staff", "Investment", "Job offer", "Malware", "Spam"]

/** Images never go in as adult bait: that category takes domains and links only. */
export const categories = (isImage: boolean) => (isImage ? image : [...image, "Adult bait"])

/** The category a number key picks: 1 to 9, then 0 for the tenth. */
export function categoryFor(key: string, isImage: boolean): string | undefined {
  if (!/^[0-9]$/.test(key)) return undefined
  return categories(isImage)[key === "0" ? 9 : Number(key) - 1]
}
