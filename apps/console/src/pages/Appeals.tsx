import { Button, Card, Chip, FieldError, Label, Modal, TextArea, TextField, toast } from "@heroui/react"
import { messageOf, must, type Staff, staff } from "@ostrakondb/client"
import { agoInSentence, Empty, Failed, Pending, TitleRow, useLoad } from "@ostrakondb/ui"
import { useState } from "react"
import { useMe } from "../me"

const kinds = { domain: "Domain", url: "Link", image: "Image" } as const

function Decide({ appeal, onDone }: { appeal: Staff.AppealItem; onDone: () => void }) {
  const [uphold, setUphold] = useState<boolean | null>(null)
  const [reply, setReply] = useState("")
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)
  const send = async () => {
    if (uphold === null) return
    setBusy(true)
    try {
      await must(staff.POST("/staff/appeals/{id}/decide", { params: { path: { id: appeal.id } }, body: { uphold, reply } }))
      toast.success(uphold ? "Upheld: the entry is revoked." : "Denied: the entry stays.")
      setUphold(null)
      onDone()
    } catch (failure) {
      setError(messageOf(failure))
    } finally {
      setBusy(false)
    }
  }
  return (
    <>
      <div className="flex flex-wrap gap-2">
        <Button variant="danger-soft" onPress={() => setUphold(true)}>
          Uphold and revoke
        </Button>
        <Button variant="secondary" onPress={() => setUphold(false)}>
          Deny
        </Button>
      </div>
      <Modal.Backdrop isOpen={uphold !== null} onOpenChange={(open) => !open && setUphold(null)}>
        <Modal.Container>
          <Modal.Dialog className="dash-edit">
            <Modal.Header>
              <Modal.Heading>{uphold ? "Uphold the appeal?" : "Deny the appeal?"}</Modal.Heading>
            </Modal.Header>
            <Modal.Body className="flex flex-col gap-2">
              <p className="text-muted">
                {uphold
                  ? "The entry is revoked, a removal goes out to every consumer, and it cannot be listed again for 90 days without an admin."
                  : "The entry stays listed."}
              </p>
              <TextField value={reply} onChange={setReply} isInvalid={error !== ""} maxLength={2000}>
                <Label>Reply to the appellant</Label>
                <TextArea rows={4} />
                <div className="min-h-5 text-sm">{error && <FieldError>{error}</FieldError>}</div>
              </TextField>
            </Modal.Body>
            <Modal.Footer>
              <Button variant="secondary" onPress={() => setUphold(null)}>
                Cancel
              </Button>
              <Button variant={uphold ? "danger" : "primary"} isPending={busy} onPress={send}>
                {uphold ? "Uphold and revoke" : "Deny"}
              </Button>
            </Modal.Footer>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </>
  )
}

export function Appeals() {
  const { refresh } = useMe()
  const appeals = useLoad(() => must(staff.GET("/staff/appeals")), [])
  const [images, setImages] = useState<Record<string, string>>({})
  const show = async (id: string) => {
    const response = await fetch(`/staff/appeals/${id}/image`, { credentials: "same-origin" })
    if (!response.ok) return toast.danger("The image is gone: it is kept at most 72 hours.")
    const url = URL.createObjectURL(await response.blob())
    setImages((all) => ({ ...all, [id]: url }))
  }
  return (
    <>
      <TitleRow title="Appeals" />
      {appeals.error ? (
        <Failed message={messageOf(appeals.error)} onRetry={appeals.reload} />
      ) : !appeals.data ? (
        <Pending height={200} />
      ) : appeals.data.length === 0 ? (
        <Empty title="No open appeals">Appeals arrive here, oldest first. Answer each within seven days.</Empty>
      ) : (
        appeals.data.map((a) => (
          <Card key={a.id} className="gap-3 p-4">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h2 className="font-medium [overflow-wrap:anywhere]">{a.title}</h2>
              <span className="flex gap-2">
                <Chip variant="soft">{kinds[a.type]}</Chip>
                {a.proof === "dns" && (
                  <Chip variant="soft" color={a.dns_verified ? "success" : "default"}>
                    {a.dns_verified ? "Owner proved by DNS" : "DNS not proved"}
                  </Chip>
                )}
              </span>
            </div>
            <p className="text-sm text-muted">{`Sent ${agoInSentence(a.created_at)}`}</p>
            <p className="whitespace-pre-line">{a.reason}</p>
            {a.has_image &&
              (images[a.id] ? (
                <img src={images[a.id]} alt="What the appellant sent" className="max-h-75 self-start rounded-(--dash-corner)" />
              ) : (
                <Button variant="secondary" className="self-start" onPress={() => show(a.id)}>
                  Show the attached image
                </Button>
              ))}
            <Decide
              appeal={a}
              onDone={() => {
                appeals.reload()
                refresh()
              }}
            />
          </Card>
        ))
      )}
    </>
  )
}
