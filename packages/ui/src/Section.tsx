import type { ReactNode } from "react"

/** The page's title row. `action` is the one primary action a view may have. */
export function TitleRow({ title, action }: { title: string; action?: ReactNode }) {
  return (
    <div className="page-header flex flex-wrap items-center gap-3">
      <h1 className="page-title flex min-h-8 items-center">{title}</h1>
      {action && <div className="ml-auto flex shrink-0 items-center gap-2">{action}</div>}
    </div>
  )
}

export function Section({ title, action, children }: { title: string; action?: ReactNode; children: ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      <header className="flex items-center justify-between gap-3">
        <h2 className="section-title">{title}</h2>
        {action}
      </header>
      {children}
    </section>
  )
}
