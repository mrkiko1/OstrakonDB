import { buttonVariants, Chip } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { day, Empty, Failed, Pending, SimpleTable, TitleRow, useLoad } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"

const shown = { open: ["Waiting", "warning"], upheld: ["Removed", "success"], denied: ["Kept", "default"] } as const

export function Appeals() {
  const appeals = useLoad(() => must(site.GET("/site/appeals")), [])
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
      {appeals.error ? (
        <Failed message={messageOf(appeals.error)} onRetry={appeals.reload} />
      ) : !appeals.data ? (
        <Pending height={160} />
      ) : appeals.data.length === 0 ? (
        <Empty title="No appeals">Appeals you file while signed in show here. Search for the entry first, then appeal it from its page.</Empty>
      ) : (
        <SimpleTable
          label="Your appeals"
          columns={["Entry", "Sent", "Status"]}
          rows={appeals.data.map((a) => {
            const [label, color] = shown[a.status]
            return {
              id: a.id,
              cells: [
                a.entry,
                day(a.created_at),
                <Chip key="status" variant="soft" color={color}>
                  {label}
                </Chip>,
              ],
            }
          })}
        />
      )}
    </>
  )
}
