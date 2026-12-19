import { Button, Chip, toast } from "@heroui/react"
import { messageOf, must, staff } from "@ostrakondb/client"
import { count, day, Empty, Failed, Pending, SimpleTable, TitleRow, useLoad } from "@ostrakondb/ui"
import { useMe } from "../me"

/** Keys and whether each may submit. Buying Partner never grants this: an admin approves each app or bot. */
export function Submitters() {
  const { me } = useMe()
  const keys = useLoad(() => must(staff.GET("/staff/submitters")), [])
  const set = async (key: string, approved: boolean) => {
    try {
      await must(staff.POST("/staff/submitters/{key}", { params: { path: { key } }, body: { approved } }))
      keys.reload()
    } catch (failure) {
      toast.danger(messageOf(failure))
    }
  }
  return (
    <>
      <TitleRow title="Submitters" />
      {keys.error ? (
        <Failed message={messageOf(keys.error)} onRetry={keys.reload} />
      ) : !keys.data ? (
        <Pending height={200} />
      ) : keys.data.length === 0 ? (
        <Empty title="No keys yet">Keys show here once accounts make them. Approve the ones whose apps or bots should send entries.</Empty>
      ) : (
        <SimpleTable
          label="Keys"
          columns={["Key", "Account", "Sent", "Made", "Submit", ...(me.role === "admin" ? ["Actions"] : [])]}
          rows={keys.data.map((k) => ({
            id: k.key_id,
            cells: [
              k.name,
              k.email,
              count(k.submissions),
              day(k.created_at),
              <Chip key="can" variant="soft" color={k.can_submit ? "success" : "default"}>
                {k.can_submit ? "Approved" : "Lookups only"}
              </Chip>,
              ...(me.role === "admin"
                ? [
                    <Button key="set" size="sm" variant="secondary" onPress={() => set(k.key_id, !k.can_submit)}>
                      {k.can_submit ? "Stop" : "Approve"}
                    </Button>,
                  ]
                : []),
            ],
          }))}
        />
      )}
    </>
  )
}
