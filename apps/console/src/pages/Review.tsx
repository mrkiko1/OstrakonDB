import { buttonVariants, Chip } from "@heroui/react"
import { ColumnChart, Section, SimpleTable, StatStrip, TitleRow } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { decisions, firstDay, queue, recent, waiting } from "../sample"

export function Review() {
  const urgent = queue.filter((item) => item.hoursLeft !== undefined)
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
      <StatStrip
        stats={[
          ["Waiting for review", String(waiting)],
          ["Deleting within a day", String(urgent.filter((item) => (item.hoursLeft ?? 0) <= 24).length)],
          ["Open appeals", "2"],
          ["Decided today", String(decisions.at(-1) ?? 0)],
        ]}
      />
      <ColumnChart title="Last 30 days" data={decisions} first={firstDay} unit="decisions" />
      <Section title="Do these first">
        <SimpleTable
          label="Do these first"
          columns={["Item", "From", "Time left"]}
          rows={urgent.map((item) => ({
            id: item.id,
            cells: [
              item.title,
              item.from,
              <Chip key="left" variant="soft" color="warning">
                {`${item.hoursLeft} hours`}
              </Chip>,
            ],
          }))}
        />
      </Section>
      <Section title="Recent decisions">
        <SimpleTable
          label="Recent decisions"
          columns={["Entry", "Type", "Decision", "When"]}
          rows={recent.map((r) => ({
            id: r.id,
            cells: [
              r.entry,
              r.type,
              <Chip key="decision" variant="soft" color={r.confirmed ? "danger" : "default"}>
                {r.confirmed ? "Confirmed scam" : "Rejected"}
              </Chip>,
              r.when,
            ],
          }))}
        />
      </Section>
    </>
  )
}
