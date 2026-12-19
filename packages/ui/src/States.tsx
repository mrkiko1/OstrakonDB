import { Button, Card } from "@heroui/react"

/** Holds the place of what is loading, at its height, so nothing moves when it arrives. */
export function Pending({ height, label = "Loading" }: { height: number; label?: string }) {
  return <div role="status" aria-label={label} className="pending rounded-(--dash-card) bg-default" style={{ height }} />
}

/** What failed and the way forward. */
export function Failed({ message, onRetry }: { message: string; onRetry?: () => void }) {
  return (
    <Card role="alert" className="flex-row flex-wrap items-center justify-between gap-3 px-4 py-3.5">
      <p>{message}</p>
      {onRetry && (
        <Button variant="secondary" onPress={onRetry}>
          Try again
        </Button>
      )}
    </Card>
  )
}

/** An empty list: what it will hold and how to fill it. */
export function Empty({ title, children }: { title: string; children?: React.ReactNode }) {
  return (
    <Card className="items-center gap-2 px-4 py-12 text-center">
      <h2 className="text-[1.0625rem] font-medium">{title}</h2>
      {children && <div className="text-muted">{children}</div>}
    </Card>
  )
}
