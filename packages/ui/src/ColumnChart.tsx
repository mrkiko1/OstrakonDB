import { Card } from "@heroui/react"
import { useState } from "react"
import { dayName, niceTop, total } from "./chart"

const HEIGHT = 200

/** One series, one column per day. The figure above swaps to the pointed day. */
export function ColumnChart({ title, data, first, unit }: { title: string; data: number[]; first: Date; unit: string }) {
  const [at, setAt] = useState<number | null>(null)
  const top = niceTop(Math.max(0, ...data))
  const span = `the last ${data.length} days`
  return (
    <Card className="card-flush">
      <div className="px-4 pt-4">
        <h2 className="section-title">{title}</h2>
      </div>
      <div className="flex flex-col gap-3 px-4 pt-2 pb-3">
        <div className="flex h-8 items-baseline gap-2">
          <span className="text-2xl">{(at === null ? total(data) : (data[at] ?? 0)).toLocaleString("en-US")}</span>
          <span className="text-sm text-muted">{at === null ? `${unit} in ${span}` : `${unit} on ${dayName(first, at)}`}</span>
        </div>
        <div className="relative" style={{ height: HEIGHT }}>
          {[1, 0.5].map((f) => (
            <div key={f} aria-hidden className="dash-chart-guide" style={{ bottom: `${f * 100}%` }}>
              <span>{(top * f).toLocaleString("en-US")}</span>
            </div>
          ))}
          <div
            aria-hidden
            className="dash-chart relative flex h-full items-end border-b border-separator"
            data-hover={at === null ? undefined : ""}
            onPointerLeave={() => setAt(null)}
          >
            {data.map((n, i) => (
              <div key={dayName(first, i)} className="flex h-full min-w-0 flex-1 items-end justify-center" onPointerEnter={() => setAt(i)}>
                <div
                  className="dash-chart-bar"
                  data-on={at === i ? "" : undefined}
                  style={{ height: n ? `max(2px, ${(n / top) * 100}%)` : "2px", animationDelay: `${i * 8}ms` }}
                />
              </div>
            ))}
          </div>
        </div>
        <div aria-hidden className="flex h-4 justify-between text-xs leading-4 text-muted">
          <span>{dayName(first, 0)}</span>
          <span>{dayName(first, data.length - 1)}</span>
        </div>
      </div>
      <table className="sr-only">
        <caption>{`${title}: ${unit} per day`}</caption>
        <tbody>
          {data.map((n, i) => (
            <tr key={dayName(first, i)}>
              <th>{dayName(first, i)}</th>
              <td>{n}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </Card>
  )
}
