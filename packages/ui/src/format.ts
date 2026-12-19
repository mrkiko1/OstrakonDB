/** "12 December 2026", in UTC like the server's dates. */
export function day(iso: string): string {
  const date = new Date(iso.length === 10 ? `${iso}T00:00:00Z` : iso)
  return date.toLocaleDateString("en-GB", { day: "numeric", month: "long", year: "numeric", timeZone: "UTC" })
}

/** "4 minutes ago", "Yesterday", or the date for anything older than a week. */
export function ago(iso: string | null | undefined, now = Date.now()): string {
  if (!iso) return "Never"
  const minutes = Math.round((now - new Date(iso).getTime()) / 60_000)
  if (minutes < 1) return "Just now"
  if (minutes < 60) return `${minutes} minute${minutes === 1 ? "" : "s"} ago`
  const hours = Math.round(minutes / 60)
  if (hours < 24) return `${hours} hour${hours === 1 ? "" : "s"} ago`
  const days = Math.round(hours / 24)
  if (days === 1) return "Yesterday"
  if (days < 7) return `${days} days ago`
  return day(iso)
}

/** `ago` for the middle of a sentence: "yesterday", while dates and "4 minutes ago" stay as they are. */
export function agoInSentence(iso: string | null | undefined, now = Date.now()): string {
  const when = ago(iso, now)
  return /^(Just|Yesterday|Never)/.test(when) ? when.toLowerCase() : when
}

export const count = (n: number) => n.toLocaleString("en-US")

/** Category labels as people read them: "gift-phishing" is "Gift phishing". */
export function category(label: string): string {
  const words = label.replace("qr-", "QR ").replaceAll("-", " ")
  return words.charAt(0).toUpperCase() + words.slice(1)
}
