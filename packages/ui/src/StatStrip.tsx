import { Card } from "@heroui/react"

/** One card split by hairlines, a muted label over each figure. */
export function StatStrip({ stats }: { stats: [label: string, value: string][] }) {
  return (
    <Card className="dash-stagger card-flush grid grid-cols-2 xl:grid-cols-4">
      {stats.map(([label, value]) => (
        <div key={label} className="dash-stat flex flex-col gap-1 px-4 py-3.5">
          <span className="text-base text-muted">{label}</span>
          <span className="dash-figure">{value}</span>
        </div>
      ))}
    </Card>
  )
}
