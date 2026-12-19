export const total = (data: number[]) => data.reduce((sum, n) => sum + n, 0)

/** The smallest of 2, 4, 10, 20, 40, 100 and so on that holds the highest column, so the middle guide is whole. */
export function niceTop(peak: number): number {
  for (let p = 1; ; p *= 10) {
    for (const m of [2, 4, 10]) if (m * p >= peak) return m * p
  }
}

/** The name of the day `offset` days after `first`, in UTC so it never shifts with the viewer. */
export const dayName = (first: Date, offset: number) =>
  new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth(), first.getUTCDate() + offset)).toLocaleDateString("en-GB", {
    day: "numeric",
    month: "short",
    timeZone: "UTC",
  })
