import { Button, Input, Label, TextField, toast } from "@heroui/react"
import { messageOf, must, staff } from "@ostrakondb/client"
import { Failed, Pending, Section, SimpleTable, useLoad } from "@ostrakondb/ui"
import { useState } from "react"
import { Ask } from "./Ask"

type List = "never" | "shared"

const lists: [List, string, string][] = [
  ["never", "Never listed", "Nothing on or under these domains is listed."],
  ["shared", "Shared hosts", "Many people publish here, so only full links are listed, never the host."],
]

function HostList({ list, title, note }: { list: List; title: string; note: string }) {
  const hosts = useLoad(() => must(staff.GET("/staff/hosts/{list}", { params: { path: { list } } })), [list])
  const [host, setHost] = useState("")
  const [reason, setReason] = useState("")
  const [removing, setRemoving] = useState<string | null>(null)
  const add = async () => {
    try {
      await must(staff.POST("/staff/hosts/{list}", { params: { path: { list } }, body: { host, reason } }))
      setHost("")
      setReason("")
      hosts.reload()
    } catch (failure) {
      toast.danger(messageOf(failure))
    }
  }
  const remove = async () => {
    if (!removing) return
    await must(staff.DELETE("/staff/hosts/{list}/{host}", { params: { path: { list, host: removing } } }))
    setRemoving(null)
    hosts.reload()
  }
  return (
    <Section title={title}>
      <p className="text-muted">{note}</p>
      <div className="flex flex-wrap items-end gap-2">
        <TextField value={host} onChange={setHost} className="min-w-48 flex-1">
          <Label>Host</Label>
          <Input />
        </TextField>
        <TextField value={reason} onChange={setReason} className="min-w-48 flex-1">
          <Label>Reason</Label>
          <Input maxLength={200} />
        </TextField>
        <Button variant="secondary" isDisabled={!host.trim() || !reason.trim()} onPress={add}>
          Add
        </Button>
      </div>
      {hosts.error ? (
        <Failed message={messageOf(hosts.error)} onRetry={hosts.reload} />
      ) : !hosts.data ? (
        <Pending height={160} />
      ) : (
        <SimpleTable
          label={title}
          columns={["Host", "Reason", "Actions"]}
          rows={hosts.data.map((h) => ({
            id: h.host,
            cells: [
              h.host,
              h.reason,
              <Button key="remove" size="sm" variant="danger-soft" onPress={() => setRemoving(h.host)}>
                Remove
              </Button>,
            ],
          }))}
        />
      )}
      <Ask
        open={removing !== null}
        onClose={() => setRemoving(null)}
        title={`Remove ${removing ?? ""}?`}
        warning={list === "never" ? "Domains under it can be listed again." : "The host itself can then be listed as a whole domain."}
        action="Remove"
        onSubmit={remove}
        noReason
      />
    </Section>
  )
}

export function Hosts() {
  return (
    <>
      {lists.map(([list, title, note]) => (
        <HostList key={list} list={list} title={title} note={note} />
      ))}
    </>
  )
}
