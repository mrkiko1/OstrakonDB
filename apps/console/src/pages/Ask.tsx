import { Button, FieldError, Input, Label, Modal, TextField } from "@heroui/react"
import { messageOf } from "@ostrakondb/client"
import { useState } from "react"

/** Asks before an admin action and, unless `noReason`, takes the reason the audit log keeps. */
export function Ask({
  open,
  onClose,
  title,
  warning,
  action,
  onSubmit,
  noReason,
}: {
  open: boolean
  onClose: () => void
  title: string
  warning: string
  action: string
  onSubmit: (reason: string) => Promise<void>
  noReason?: boolean
}) {
  const [reason, setReason] = useState("")
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)
  const submit = async () => {
    setBusy(true)
    setError("")
    try {
      await onSubmit(reason.trim())
      setReason("")
    } catch (failure) {
      setError(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }
  return (
    <Modal.Backdrop isOpen={open} onOpenChange={(next) => !next && onClose()}>
      <Modal.Container>
        <Modal.Dialog className="dash-edit">
          <form
            noValidate
            className="flex flex-col"
            onSubmit={(e) => {
              e.preventDefault()
              submit()
            }}
          >
            <Modal.Header>
              <Modal.Heading>{title}</Modal.Heading>
            </Modal.Header>
            <Modal.Body className="flex flex-col gap-2">
              <p className="text-muted">{warning}</p>
              {noReason ? (
                <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
              ) : (
                <TextField value={reason} onChange={setReason} isInvalid={error !== ""} maxLength={500} autoFocus>
                  <Label>Reason, for the audit log</Label>
                  <Input />
                  <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
                </TextField>
              )}
            </Modal.Body>
            <Modal.Footer>
              <Button variant="secondary" onPress={onClose}>
                Cancel
              </Button>
              <Button type="submit" variant="danger" isPending={busy}>
                {action}
              </Button>
            </Modal.Footer>
          </form>
        </Modal.Dialog>
      </Modal.Container>
    </Modal.Backdrop>
  )
}
