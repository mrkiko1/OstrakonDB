// Sample data until the API exists.

export type QueueItem = {
  id: string
  title: string
  from: string
  hoursLeft?: number
  /** Present for image items: what was read from the picture. */
  image?: { text: string; qr: string; sha: string; dhash: string }
}

export const queue: QueueItem[] = [
  {
    id: "1",
    title: "Image with a QR code",
    from: "From Keroku",
    hoursLeft: 9,
    image: {
      text: "A free gift is waiting. Scan with your Discord app to claim it.",
      qr: "hxxps://discord-gift[.]example/ra/9f31",
      sha: "9f2c41d7a0be",
      dhash: "c3a1f0e4b2d09817",
    },
  },
  {
    id: "2",
    title: "Casino promo image",
    from: "From Keroku",
    hoursLeft: 22,
    image: { text: "Claim your $2,500 bonus with the code below.", qr: "No QR code", sha: "4b7d0a91c2ef", dhash: "91be02d47a5c3f10" },
  },
  { id: "3", title: "steamcornmunity.example", from: "From a partner" },
  { id: "4", title: "dlscord-gifts.example/claim", from: "From Keroku" },
  { id: "5", title: "airdrop-wallet.example", from: "Imported, seen today" },
]

export const waiting = 14
export const firstDay = new Date(Date.UTC(2026, 10, 20))
export const decisions = [14, 18, 22, 9, 7, 31, 28, 35, 40, 26, 12, 10, 38, 44, 37, 29, 33, 11, 8, 41, 36, 30, 27, 34, 13, 9, 45, 39, 42, 37]

export const recent = [
  { id: "1", entry: "steamcommunnity-trade.example", type: "Domain", confirmed: true, when: "4 minutes ago" },
  { id: "2", entry: "nitro-drop.example/claim", type: "Link", confirmed: true, when: "11 minutes ago" },
  { id: "3", entry: "docs-share.example", type: "Domain", confirmed: false, when: "18 minutes ago" },
]
