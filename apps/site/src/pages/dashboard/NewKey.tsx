import { Button, Input, Label, Modal, TextField } from "@heroui/react"
import { useState } from "react"

/** The key is shown once, straight after it is made. */
export function NewKey() {
  const [open, setOpen] = useState(false)
  const [name, setName] = useState("")
  const [made, setMade] = useState<string | null>(null)
  const change = (next: boolean) => {
    setOpen(next)
    if (!next) {
      setName("")
      setMade(null)
    }
  }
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
                else if (name.trim()) setMade(name.trim())
              }}
            >
              <Modal.Header>
                <Modal.Heading>{made ?? "New key"}</Modal.Heading>
              </Modal.Header>
              <Modal.Body>
                {made ? (
                  <>
                    <p className="text-muted">Copy it now. It is shown only once.</p>
                    <p className="mt-3 rounded-(--dash-corner) bg-default p-3 text-foreground [overflow-wrap:anywhere]">ost_example_not_a_real_key</p>
                  </>
                ) : (
                  <TextField value={name} onChange={setName} maxLength={40} isRequired autoFocus>
                    <Label>Name</Label>
                    <Input placeholder="My bot" />
                  </TextField>
                )}
              </Modal.Body>
              <Modal.Footer>
                {!made && (
                  <Button variant="secondary" onPress={() => change(false)}>
                    Cancel
                  </Button>
                )}
                <Button type="submit">{made ? "Done" : "Create key"}</Button>
              </Modal.Footer>
            </form>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </>
  )
}
