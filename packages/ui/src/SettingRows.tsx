import { Card } from "@heroui/react"
import type { ReactNode } from "react"

export function SettingRows({ rows }: { rows: { title: string; value: string; action?: ReactNode }[] }) {
  return (
    <Card className="card-flush">
      {rows.map((row) => (
        <div key={row.title} className="mx-3 flex flex-wrap items-center justify-between gap-3 border-b border-separator py-2.5 last:border-b-0">
          <div className="min-w-0">
            <p className="text-base font-medium">{row.title}</p>
            <p className="text-base text-muted [overflow-wrap:anywhere]">{row.value}</p>
          </div>
          {row.action && <div className="flex items-center gap-2">{row.action}</div>}
        </div>
      ))}
    </Card>
  )
}
