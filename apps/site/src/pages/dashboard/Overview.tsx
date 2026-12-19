import { buttonVariants, Card, Chip } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { ColumnChart, count, Failed, Pending, Section, StatStrip, TitleRow, useLoad } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { useMe } from "../../lib/me"
import { KeyTable } from "./KeyTable"
import { NewKey } from "./NewKey"

export function Overview() {
  const { me } = useMe()
  const usage = useLoad(() => must(site.GET("/site/usage")), [])
  const keys = useLoad(() => must(site.GET("/site/keys")), [])
  const used = usage.data?.month ?? 0
  const looked = (usage.data?.daily ?? []).some((n) => n > 0) || used > 0
  const steps = [
    { to: "/dashboard/settings", label: "Email", done: me.confirmed, value: me.confirmed ? "Confirmed" : "Open the link we mailed you" },
    { to: "/dashboard/keys", label: "API key", done: (keys.data?.length ?? 0) > 0, value: `${keys.data?.length ?? 0} keys active` },
    { to: "/docs", label: "First lookup", done: looked, value: looked ? "Lookups are arriving" : "No lookups yet" },
  ]
  return (
    <>
      <TitleRow title="Overview" action={<NewKey onMade={keys.reload} />} />
      {usage.error ? (
        <Failed message={messageOf(usage.error)} onRetry={usage.reload} />
      ) : !usage.data ? (
        <Pending height={330} />
      ) : (
        <>
          <StatStrip
            stats={[
              ["Requests this month", count(used)],
              ["Left this month", count(Math.max(0, me.limits.per_month - used))],
              ["Active keys", String(keys.data?.length ?? 0)],
              ["Entries in the feed", count(usage.data.entries_in_feed)],
            ]}
          />
          <ColumnChart title="Last 30 days" data={usage.data.daily} first={new Date(`${usage.data.first_day}T00:00:00Z`)} unit="requests" />
        </>
      )}
      <Section title="Get started">
        <Card className="dash-stagger card-flush grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-3">
          {steps.map((step) => (
            <Link key={step.label} to={step.to} className="dash-tile flex flex-col gap-1.5 px-4 py-3.5">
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
        <KeyTable keys={keys} />
      </Section>
    </>
  )
}
