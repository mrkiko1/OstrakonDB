import { PublicPage } from "../PublicPage"

export function NotWritten({ title }: { title: string }) {
  return (
    <PublicPage>
      <div className="pt-16 text-center">
        <h1 className="text-2xl font-medium">{title}</h1>
        <p className="mt-2 text-muted">This page isn't written yet.</p>
      </div>
    </PublicPage>
  )
}
