import { messageOf, must, site } from "@ostrakondb/client"
import { ColumnChart, count, Failed, Pending, StatStrip, TitleRow, useLoad } from "@ostrakondb/ui"
import { useMe } from "../../lib/me"

export function Usage() {
  const { me } = useMe()
  const usage = useLoad(() => must(site.GET("/site/usage")), [])
  return (
    <>
      <TitleRow title="Usage" />
      <StatStrip
        stats={[
          ["Per second", count(me.limits.per_second)],
          ["Per minute", count(me.limits.per_minute)],
          ["Per month", count(me.limits.per_month)],
          ["Used this month", usage.data ? count(usage.data.month) : ""],
        ]}
      />
      {usage.error ? (
        <Failed message={messageOf(usage.error)} onRetry={usage.reload} />
      ) : !usage.data ? (
        <Pending height={240} />
      ) : (
        <ColumnChart title="Last 30 days" data={usage.data.daily} first={new Date(`${usage.data.first_day}T00:00:00Z`)} unit="requests" />
      )}
    </>
  )
}
