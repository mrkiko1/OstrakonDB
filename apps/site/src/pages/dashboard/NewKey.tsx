import { Button, FieldError, Input, Label, Modal, TextField, toast } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { useState } from "react"

/** The key is shown once, straight after it is made. */
export function NewKey({ onMade }: { onMade: () => void }) {
  const [open, setOpen] = useState(false)
  const [name, setName] = useState("")
  const [made, setMade] = useState<{ name: string; key: string } | null>(null)
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)
  const change = (next: boolean) => {
    setOpen(next)
    if (!next) {
      setName("")
      setMade(null)
      setError("")
    }
  }
  const create = async () => {
    setBusy(true)
    try {
      const { key } = await must(site.POST("/site/keys", { body: { name: name.trim() } }))
      setMade({ name: name.trim(), key })
      onMade()
    } catch (failure) {
      setError(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }
  const copy = (key: string) =>
    navigator.clipboard.writeText(key).then(
      () => toast.success("Copied"),
      () => toast.danger("Your browser blocked copying. Select the key and copy it by hand."),
    )
  return (
    <>
      <Button onPress={() => setOpen(true)}>New key</Button>
      <Modal.Backdrop isOpen={open} onOpenChange={change}>
        <Modal.Container>
          <Modal.Dialog className="dash-edit">
            <form
              className="flex flex-col"
              onSubmit={(e) => {
                e.preventDefault()
                if (made) change(false)
                else if (name.trim()) create()
              }}
            >
              <Modal.Header>
                <Modal.Heading>{made?.name ?? "New key"}</Modal.Heading>
              </Modal.Header>
              <Modal.Body>
                {made ? (
                  <>
                    <p className="text-muted">Copy it now. It is shown only once.</p>
                    <p className="mt-3 rounded-(--dash-corner) bg-default p-3 text-foreground [overflow-wrap:anywhere]">{made.key}</p>
                    <Button className="mt-3" variant="secondary" onPress={() => copy(made.key)}>
                      Copy
                    </Button>
                  </>
                ) : (
                  <>
                    <p className="mb-3 text-muted">Name it after the app or bot that will use it, so you know which one to revoke.</p>
                    <TextField value={name} onChange={setName} maxLength={40} isRequired autoFocus isInvalid={error !== ""}>
                      <Label>Name</Label>
                      <Input placeholder="My app" />
                      <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
                    </TextField>
                  </>
                )}
              </Modal.Body>
              <Modal.Footer>
                {!made && (
                  <Button variant="secondary" onPress={() => change(false)}>
                    Cancel
                  </Button>
                )}
                <Button type="submit" isPending={busy}>
                  {made ? "Done" : "Create key"}
                </Button>
              </Modal.Footer>
            </form>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </>
  )
}
