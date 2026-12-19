import { Brand } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import type { ReactNode } from "react"

const links = [
  ["/docs", "Docs"],
  ["/appeal", "Appeal"],
  ["/signin", "Sign in"],
] as const

export function PublicPage({ children }: { children: ReactNode }) {
  return (
    <div className="public min-h-dvh">
      <header className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 px-6 py-4 max-sm:px-4">
        <Brand />
        <nav className="flex gap-1">
          {links.map(([to, label]) => (
            <Link
              key={to}
              to={to}
              className="flex h-10 items-center rounded-(--dash-corner) px-3 text-[0.9375rem] font-medium hover:bg-default max-[400px]:px-1.5"
            >
              {label}
            </Link>
          ))}
        </nav>
      </header>
      <main className="mx-auto max-w-192 px-6 pb-10 max-sm:px-4">{children}</main>
    </div>
  )
}
