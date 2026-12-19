import { ColumnChart, StatStrip, TitleRow } from "@ostrakondb/ui"
import { account, firstDay, requests } from "../../lib/sample"
import { monthSoFar } from "../../lib/usage"

export function Usage() {
  return (
    <>
      <TitleRow title="Usage" />
      <StatStrip
        stats={[
          ["Per second", "5"],
          ["Per minute", "120"],
          ["Per month", account.monthlyLimit.toLocaleString("en-US")],
          ["Used this month", monthSoFar(requests, firstDay).toLocaleString("en-US")],
        ]}
      />
      <ColumnChart title="Last 30 days" data={requests} first={firstDay} unit="requests" />
    </>
  )
}
