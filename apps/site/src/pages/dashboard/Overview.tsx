import { buttonVariants, Card, Chip } from "@heroui/react"
import { ColumnChart, Section, StatStrip, TitleRow } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { account, firstDay, keys, requests } from "../../lib/sample"
import { monthSoFar } from "../../lib/usage"
import { KeyTable } from "./KeyTable"
import { NewKey } from "./NewKey"

const steps = [
  { to: "/dashboard/keys", label: "API key", done: true, value: `${keys.length} keys active` },
  { to: "/dashboard/usage", label: "First lookup", done: true, value: "Sent 2 December" },
  { to: "/dashboard/feed", label: "Feed sync", done: false, value: "Never synced" },
]

export function Overview() {
  const used = monthSoFar(requests, firstDay)
  return (
    <>
      <TitleRow title="Overview" action={<NewKey />} />
      <StatStrip
        stats={[
          ["Requests this month", used.toLocaleString("en-US")],
          ["Left this month", (account.monthlyLimit - used).toLocaleString("en-US")],
          ["Active keys", String(keys.length)],
          ["Entries in the feed", "1,688"],
        ]}
      />
      <ColumnChart title="Last 30 days" data={requests} first={firstDay} unit="requests" />
      <Section title="Get started">
        <Card className="dash-stagger card-flush grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3">
          {steps.map((step) => (
            <Link key={step.to} to={step.to} className="dash-tile flex flex-col gap-1.5 px-4 py-3.5">
              <span className="flex items-center justify-between gap-2 text-sm text-muted">
                {step.label}
                <Chip size="sm" variant="soft" color={step.done ? "success" : "default"}>
                  {step.done ? "Done" : "To do"}
                </Chip>
              </span>
              <span className="truncate text-[0.9375rem] font-medium">{step.value}</span>
            </Link>
          ))}
        </Card>
      </Section>
      <Section
        title="API keys"
        action={
          <Link to="/dashboard/keys" className={buttonVariants({ variant: "secondary", size: "sm" })}>
            All keys
          </Link>
        }
      >
        <KeyTable />
      </Section>
    </>
  )
}
