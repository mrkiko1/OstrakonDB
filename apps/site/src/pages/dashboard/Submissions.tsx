import { Card } from "@heroui/react"
import { TitleRow } from "@ostrakondb/ui"

export function Submissions() {
  return (
    <>
      <TitleRow title="Submissions" />
      <Card className="items-center gap-2 px-4 py-12 text-center">
        <h2 className="text-[1.0625rem] font-medium">Your account can't send entries yet</h2>
        <p className="text-muted">We approve each bot by hand, so nobody can fill the database with junk.</p>
      </Card>
    </>
  )
}
