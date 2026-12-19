import { buttonVariants, Chip } from "@heroui/react"
import { SimpleTable, TitleRow } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { appeals } from "../../lib/sample"

const tone = { Waiting: "warning", Removed: "success", Kept: "default" } as const

export function Appeals() {
  return (
    <>
      <TitleRow
        title="Appeals"
        action={
          <Link to="/appeal" className={buttonVariants()}>
            New appeal
          </Link>
        }
      />
      <SimpleTable
        label="Your appeals"
        columns={["Entry", "Sent", "Status"]}
        rows={appeals.map((a) => ({
          id: a.id,
          cells: [
            a.entry,
            a.sent,
            <Chip key="status" variant="soft" color={tone[a.status]}>
              {a.status}
            </Chip>,
          ],
        }))}
      />
    </>
  )
}
