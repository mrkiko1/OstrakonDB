import { Link } from "@tanstack/react-router"
import type { ReactNode } from "react"

/** The narrow centred page for signing in and the links mail opens. */
export function AuthFrame({ title, children }: { title: string; children: ReactNode }) {
  return (
    <main className="public flex min-h-dvh items-center justify-center px-4 py-6">
      <div className="w-full max-w-100">
        <Link to="/" className="mb-8 block text-center text-xl font-medium tracking-[-0.015em] text-link">
          OstrakonDB
        </Link>
        <h1 className="mb-4 text-center text-2xl leading-tight font-medium">{title}</h1>
        {children}
      </div>
    </main>
  )
}
