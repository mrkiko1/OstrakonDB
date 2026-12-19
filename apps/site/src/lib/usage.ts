/** Requests in the calendar month of the last day in `daily`, which starts at `first` (UTC). */
export function monthSoFar(daily: number[], first: Date): number {
  const monthOf = (offset: number) => new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth(), first.getUTCDate() + offset)).getUTCMonth()
  const month = monthOf(daily.length - 1)
  return daily.reduce((sum, n, i) => (monthOf(i) === month ? sum + n : sum), 0)
}
