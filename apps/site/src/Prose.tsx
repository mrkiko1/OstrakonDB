import type { ReactNode } from "react"

/** Long text: docs and legal pages. */
export function Prose({ children }: { children: ReactNode }) {
  return <article className="prose-page flex flex-col gap-4 pt-16 pb-6">{children}</article>
}

export function H1({ children }: { children: ReactNode }) {
  return <h1 className="text-[clamp(1.75rem,4vw,2.25rem)] leading-tight font-medium text-balance">{children}</h1>
}

export function H2({ id, children }: { id?: string; children: ReactNode }) {
  return (
    <h2 id={id} className="mt-6 text-lg font-medium">
      {children}
    </h2>
  )
}

export function Code({ children }: { children: string }) {
  return <pre className="rounded-(--dash-card) bg-default p-4 font-sans text-sm whitespace-pre-wrap [overflow-wrap:anywhere]">{children}</pre>
}

/** Two columns of plain facts, such as routes and what they do. */
export function Facts({ rows }: { rows: [string, string][] }) {
  return (
    <dl className="border-y border-separator">
      {rows.map(([term, value]) => (
        <div key={term} className="grid grid-cols-[220px_1fr] gap-4 border-b border-separator py-3 last:border-b-0 max-sm:grid-cols-1 max-sm:gap-0.5">
          <dt className="font-medium [overflow-wrap:anywhere]">{term}</dt>
          <dd className="text-muted">{value}</dd>
        </div>
      ))}
    </dl>
  )
}
