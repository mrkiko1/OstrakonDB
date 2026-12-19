import { Chip } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { ago, Empty, Failed, Pending, SimpleTable, TitleRow, useLoad } from "@ostrakondb/ui"

const shown = {
  candidate: ["Waiting for review", "warning"],
  confirmed: ["Confirmed", "danger"],
  verified: ["Verified", "danger"],
  rejected: ["Rejected", "default"],
  revoked: ["Removed", "default"],
  expired: ["Expired", "default"],
} as const

export function Submissions() {
  const subs = useLoad(() => must(site.GET("/site/submissions")), [])
  return (
    <>
      <TitleRow title="Submissions" />
      {subs.error ? (
        <Failed message={messageOf(subs.error)} onRetry={subs.reload} />
      ) : !subs.data ? (
        <Pending height={160} />
      ) : !subs.data.approved ? (
        <Empty title="Your account can't send entries yet">We approve each app and bot by hand, so nobody can fill the database with junk.</Empty>
      ) : subs.data.recent.length === 0 ? (
        <Empty title="Nothing sent yet">Send domains and links to /v1/submissions, and images to /v1/submissions/image.</Empty>
      ) : (
        <SimpleTable
          label="Your submissions"
          columns={["Entry", "Sent", "Status"]}
          rows={subs.data.recent.map((s, i) => {
            const [label, color] = shown[s.status]
            return {
              id: `${s.sent_at}-${i}`,
              cells: [
                s.value ?? "Image",
                ago(s.sent_at),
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
