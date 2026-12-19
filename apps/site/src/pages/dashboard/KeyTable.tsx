import { Button, Modal, toast } from "@heroui/react"
import { messageOf, must, type Public, site } from "@ostrakondb/client"
import type { Loaded } from "@ostrakondb/ui"
import { ago, day, Empty, Failed, Pending, SimpleTable } from "@ostrakondb/ui"
import { useState } from "react"

type Key = Public.KeyOut

/** Revoking stops the key at once and cannot be undone, so it asks first. */
function Revoke({ item, onDone }: { item: Key; onDone: () => void }) {
  const [open, setOpen] = useState(false)
  const [busy, setBusy] = useState(false)
  const revoke = async () => {
    setBusy(true)
    try {
      await must(site.DELETE("/site/keys/{id}", { params: { path: { id: item.id } } }))
      toast.success(`${item.name} is revoked.`)
      setOpen(false)
      onDone()
    } catch (failure) {
      toast.danger(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }
  return (
    <>
      <Button size="sm" variant="danger-soft" onPress={() => setOpen(true)}>
        Revoke
      </Button>
      <Modal.Backdrop isOpen={open} onOpenChange={setOpen}>
        <Modal.Container>
          <Modal.Dialog className="dash-edit">
            <Modal.Header>
              <Modal.Heading>{`Revoke ${item.name}?`}</Modal.Heading>
            </Modal.Header>
            <Modal.Body>
              <p className="text-muted">Requests with this key fail from now on. This cannot be undone: an app or bot that uses it needs a new key.</p>
            </Modal.Body>
            <Modal.Footer>
              <Button variant="secondary" onPress={() => setOpen(false)}>
                Cancel
              </Button>
              <Button variant="danger" isPending={busy} onPress={revoke}>
                Revoke key
              </Button>
            </Modal.Footer>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </>
  )
}

export function KeyTable({ keys }: { keys: Loaded<Key[]> }) {
  if (keys.loading && !keys.data) return <Pending height={120} />
  if (keys.error) return <Failed message={messageOf(keys.error)} onRetry={keys.reload} />
  if (!keys.data?.length) return <Empty title="No keys yet">Make one with New key, then send it as Authorization: Bearer.</Empty>
  return (
    <SimpleTable
      label="API keys"
      columns={["Name", "Key", "Created", "Last used", "Actions"]}
      rows={keys.data.map((k) => ({
        id: k.id,
        cells: [k.name, k.shown, day(k.created_at), ago(k.last_used_at), <Revoke key="revoke" item={k} onDone={keys.reload} />],
      }))}
    />
  )
}
