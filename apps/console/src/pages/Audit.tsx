import { Button } from "@heroui/react"
import { messageOf, must, type Staff, staff } from "@ostrakondb/client"
import { ago, Empty, Failed, Pending, SimpleTable, TitleRow } from "@ostrakondb/ui"
import { useCallback, useEffect, useState } from "react"

/** Every staff and system action, newest first, a hundred at a time. */
export function Audit() {
  const [lines, setLines] = useState<Staff.AuditOut[]>([])
  const [state, setState] = useState<{ loading: boolean; error?: unknown; done: boolean }>({ loading: true, done: false })
  const more = useCallback(async (before?: number) => {
    setState((s) => ({ ...s, loading: true }))
    try {
      const page = await must(staff.GET("/staff/audit", { params: { query: { before } } }))
      setLines((all) => (before ? [...all, ...page] : page))
      setState({ loading: false, done: page.length < 100 })
    } catch (error) {
      setState({ loading: false, error, done: false })
    }
  }, [])
  useEffect(() => {
    more()
  }, [more])

  return (
    <>
      <TitleRow title="Audit log" />
      {state.error ? (
        <Failed message={messageOf(state.error)} onRetry={() => more(lines.at(-1)?.id)} />
      ) : state.loading && lines.length === 0 ? (
        <Pending height={240} />
      ) : lines.length === 0 ? (
        <Empty title="Nothing recorded yet" />
      ) : (
        <>
          <SimpleTable
            label="Audit log"
            columns={["When", "Who", "Action", "Target"]}
            rows={lines.map((l) => ({ id: String(l.id), cells: [ago(l.at), l.actor ?? "System", l.action, l.target ?? ""] }))}
          />
          {!state.done && (
            <Button variant="secondary" className="self-start" isPending={state.loading} onPress={() => more(lines.at(-1)?.id)}>
              Older
            </Button>
          )}
        </>
      )}
    </>
  )
}
