import { buttonVariants, Chip } from "@heroui/react"
import { messageOf, must, staff } from "@ostrakondb/client"
import { ago, ColumnChart, Empty, Failed, Pending, Section, SimpleTable, StatStrip, TitleRow, useLoad } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"

const verdicts = {
  confirm: ["Confirmed scam", "danger"],
  reject: ["Rejected", "default"],
  purge: ["Deleted as explicit", "default"],
  revoke: ["Revoked", "default"],
} as const
const kinds = { domain: "Domain", url: "Link", image: "Image" } as const

export function Review() {
  const overview = useLoad(() => must(staff.GET("/staff/overview")), [])
  const queue = useLoad(() => must(staff.GET("/staff/queue")), [])
  const urgent = (queue.data ?? []).filter((item) => item.hours_left !== null && item.hours_left !== undefined && item.hours_left <= 24)
  const first = new Date()
  first.setUTCDate(first.getUTCDate() - 29)
  return (
    <>
      <TitleRow
        title="Review"
        action={
          <Link to="/queue" className={buttonVariants()}>
            Start reviewing
          </Link>
        }
      />
      {overview.error ? (
        <Failed message={messageOf(overview.error)} onRetry={overview.reload} />
      ) : !overview.data ? (
        <Pending height={330} />
      ) : (
        <>
          <StatStrip
            stats={[
              ["Waiting for review", String(overview.data.waiting)],
              ["Deleting within a day", String(overview.data.deleting_within_a_day)],
              ["Open appeals", String(overview.data.open_appeals)],
              ["Decided today", String(overview.data.decisions.at(-1) ?? 0)],
            ]}
          />
          <ColumnChart title="Last 30 days" data={overview.data.decisions} first={first} unit="decisions" />
        </>
      )}
      <Section title="Do these first">
        {urgent.length === 0 ? (
          <Empty title="Nothing is close to its deadline">Images waiting less than two days before deletion show here.</Empty>
        ) : (
          <SimpleTable
            label="Do these first"
            columns={["Item", "From", "Time left"]}
            rows={urgent.map((item) => ({
              id: item.id,
              cells: [
                item.title,
                item.sent_by,
                <Chip key="left" variant="soft" color="warning">
                  {`${item.hours_left} hours`}
                </Chip>,
              ],
            }))}
          />
        )}
      </Section>
      <Section title="Recent decisions">
        {!overview.data?.recent.length ? (
          <Empty title="No decisions yet" />
        ) : (
          <SimpleTable
            label="Recent decisions"
            columns={["Entry", "Type", "Decision", "When"]}
            rows={overview.data.recent.map((r) => ({
              id: r.id,
              cells: [
                r.title,
                kinds[r.type],
                <Chip key="decision" variant="soft" color={verdicts[r.verdict][1]}>
                  {verdicts[r.verdict][0]}
                </Chip>,
                ago(r.at),
              ],
            }))}
          />
        )}
      </Section>
    </>
  )
}
