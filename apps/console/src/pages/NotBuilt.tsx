import { Card } from "@heroui/react"
import { TitleRow } from "@ostrakondb/ui"

export function NotBuilt({ title }: { title: string }) {
  return (
    <>
      <TitleRow title={title} />
      <Card className="px-4 py-12 text-center text-muted">This page isn't built yet.</Card>
    </>
  )
}
