// Sample data until the API exists. Nothing outside this file invents a value.
import type { Entry } from "./lookup"

export const entries: Entry[] = [
  {
    value: "free-nitro-gift.example",
    tier: "confirmed",
    category: "Gift phishing",
    firstSeen: "12 December 2026",
    lastSeen: "18 December 2026",
    expires: "18 March 2027",
  },
]

export const counts = { domains: 1204, links: 388, images: 96 }

/** The one address the sign in page treats as already registered. */
export const member = "member@example.com"

export const account = { email: "dev@example.com", monthlyLimit: 300_000 }

export const keys = [
  { id: "1", name: "Night Shift bot", key: "ost_live_...4f2a", created: "2 December", used: "4 minutes ago" },
  { id: "2", name: "Testing", key: "ost_live_...9b10", created: "14 December", used: "Yesterday" },
]

export const firstDay = new Date(Date.UTC(2026, 10, 20))
export const requests = [
  820, 960, 1100, 640, 590, 1310, 1420, 1380, 1510, 1290, 700, 660, 1600, 1720, 1680, 1830, 1540, 880, 790, 1910, 2040, 1980, 2110, 1760, 940, 870, 2200, 2350,
  2280, 2420,
]

export const appeals = [
  { id: "1", entry: "free-gift-shop.example", sent: "14 December", status: "Waiting" as const },
  { id: "2", entry: "nitro-events.example", sent: "2 December", status: "Removed" as const },
  { id: "3", entry: "claim-drop.example/a", sent: "28 November", status: "Kept" as const },
]
