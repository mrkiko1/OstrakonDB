import { Button, Card, Chip, Kbd, Modal, toast } from "@heroui/react"
import { messageOf, must, type Staff, staff } from "@ostrakondb/client"
import { Empty, Failed, Pending, TitleRow, useLoad } from "@ostrakondb/ui"
import { useCallback, useEffect, useState } from "react"
import { type Category, categories, categoryFor, categoryName } from "../decide"
import { useMe } from "../me"
import { Evidence } from "./Evidence"

type Item = Staff.Item
type Final = "explicit" | "illegal"

const head = "flex h-13 items-center justify-between gap-2 border-b border-separator px-4 font-medium"
const row = "flex w-full items-center gap-2 text-left hover:bg-(--side-hover) aria-pressed:bg-surface-secondary cursor-pointer"
const warning = {
  explicit: "The image is deleted at once and the entry rejected. This cannot be undone.",
  illegal: "The image and the entry are deleted at once, and only an audit line without the hash is kept. This cannot be undone.",
}

export function Queue() {
  const { refresh } = useMe()
  const queue = useLoad(() => must(staff.GET("/staff/queue")), [])
  const [items, setItems] = useState<Item[]>([])
  const [id, setId] = useState<string>()
  const [picked, setPicked] = useState<Category>()
  const [held, setHeld] = useState(false)
  const [busy, setBusy] = useState(false)
  const [asking, setAsking] = useState<Final | null>(null)

  useEffect(() => setItems(queue.data ?? []), [queue.data])
  const item = items.find((q) => q.id === id) ?? items.find((q) => !q.held)
  const isImage = item?.type === "image"

  // opening an item holds it for ten minutes, so nobody else decides it meanwhile
  useEffect(() => {
    setHeld(false)
    setPicked(item?.second_look ? item.category : undefined)
    if (!item) return
    must(staff.POST("/staff/queue/{id}/claim", { params: { path: { id: item.id } } })).then(
      () => setHeld(true),
      (e) => toast.danger(messageOf(e)),
    )
  }, [item])

  const decide = useCallback(
    async (decision: Staff.DecisionIn) => {
      if (!item || busy) return
      setBusy(true)
      try {
        const done = await must(staff.POST("/staff/queue/{id}/decide", { params: { path: { id: item.id } }, body: decision }))
        if (done.report) toast.danger(done.report)
        else toast.success(decision.decision === "confirm" ? `Confirmed as ${categoryName(decision.category)}.` : "Decided.")
        setItems((all) => all.filter((q) => q.id !== item.id))
        setId(undefined)
        setAsking(null)
        refresh()
      } catch (failure) {
        toast.danger(messageOf(failure))
      } finally {
        setBusy(false)
      }
    },
    [item, busy, refresh],
  )
  const confirm = useCallback(() => {
    if (!picked) return toast("Pick a category first.")
    decide({ decision: "confirm", category: picked })
  }, [picked, decide])

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey || asking) return
      const target = e.target as HTMLElement
      if (target.closest("input, textarea")) return
      const category = categoryFor(e.key, isImage)
      if (category) setPicked(category)
      if (e.key === "Enter" && !target.closest("button, a")) confirm()
    }
    addEventListener("keydown", onKey)
    return () => removeEventListener("keydown", onKey)
  }, [isImage, confirm, asking])

  if (queue.error) return <Failed message={messageOf(queue.error)} onRetry={queue.reload} />
  if (!queue.data) return <Pending height={400} />
  if (!item)
    return (
      <>
        <TitleRow title="Queue" />
        <Empty title="Nothing waits for review">New submissions show here as they arrive. Imported domains wait until a submitter sends one.</Empty>
      </>
    )

  return (
    <>
      <TitleRow title="Queue" action={<span className="text-muted">{`${items.length} waiting`}</span>} />
      <div className="grid items-start gap-2 md:grid-cols-[minmax(0,1fr)_232px] xl:grid-cols-[248px_minmax(0,1fr)_232px]">
        <Card className="gap-0 overflow-hidden p-0 max-xl:order-1 md:max-xl:col-span-2">
          <h2 className={head}>Next in line</h2>
          {items.map((q) => (
            <button
              key={q.id}
              type="button"
              aria-pressed={q.id === item.id}
              disabled={q.held}
              onClick={() => setId(q.id)}
              className={`${row} flex-col items-start gap-0 border-b border-separator px-4 py-3 last:border-b-0 disabled:cursor-not-allowed`}
            >
              <span className="w-full truncate text-[0.9375rem] font-medium">{q.second_look ? `Second look: ${q.title}` : q.title}</span>
              <span className="text-sm text-muted">
                {q.held ? "Another reviewer has it open" : q.hours_left != null ? `From ${q.sent_by}, ${q.hours_left} hours left` : `From ${q.sent_by}`}
              </span>
            </button>
          ))}
        </Card>

        <Card className="min-w-0 gap-0 overflow-hidden p-0">
          <div className={head}>
            <h2 className="truncate">{item.title}</h2>
            {item.hours_left != null && (
              <Chip variant="soft" color="warning">
                {`${item.hours_left} hours left`}
              </Chip>
            )}
          </div>
          {isImage ? (
            <Evidence key={item.id} item={item} ready={held} />
          ) : (
            <div className="flex flex-col gap-2 p-4 text-muted">
              <p>
                {item.second_look
                  ? "Another reviewer confirmed this. A second confirmation makes it verified."
                  : "A domain or link. It is never opened from here."}
              </p>
              {item.lookalike_of && <p className="text-foreground">{`The name is disguised as ${item.lookalike_of} with look-alike characters.`}</p>}
              {item.needs_care && (
                <p className="text-foreground">The link holds something that looks like a Discord ID or a token. Check it does not point at a person.</p>
              )}
            </div>
          )}
        </Card>

        <Card className="gap-0 overflow-hidden p-0">
          <h2 className={head}>Category</h2>
          <div className="flex flex-col gap-0.5 p-2">
            {categories(isImage).map(([value, name], i) => (
              <button
                key={value}
                type="button"
                aria-pressed={picked === value}
                onClick={() => setPicked(value)}
                className={`${row} h-8 rounded-(--dash-corner) px-2`}
              >
                <Kbd>{i === 9 ? 0 : i + 1}</Kbd>
                {name}
              </button>
            ))}
          </div>
          <div className="flex flex-col gap-2 border-t border-separator p-3">
            <Button fullWidth className="justify-between" isDisabled={!held} isPending={busy} onPress={confirm}>
              Confirm scam <Kbd>Enter</Kbd>
            </Button>
            <Button fullWidth variant="secondary" className="justify-start" isDisabled={!held} onPress={() => decide({ decision: "reject" })}>
              Reject
            </Button>
            {isImage && (
              <>
                <Button fullWidth variant="secondary" className="justify-start" isDisabled={!held} onPress={() => setAsking("explicit")}>
                  Delete as explicit
                </Button>
                <Button fullWidth variant="danger-soft" className="justify-start" isDisabled={!held} onPress={() => setAsking("illegal")}>
                  Illegal content
                </Button>
              </>
            )}
          </div>
        </Card>
      </div>
      <Modal.Backdrop isOpen={asking !== null} onOpenChange={(open) => !open && setAsking(null)}>
        <Modal.Container>
          <Modal.Dialog className="dash-edit">
            <Modal.Header>
              <Modal.Heading>{asking === "illegal" ? "Mark as illegal content?" : "Delete as explicit?"}</Modal.Heading>
            </Modal.Header>
            <Modal.Body>
              <p className="text-muted">{asking ? warning[asking] : ""}</p>
            </Modal.Body>
            <Modal.Footer>
              <Button variant="secondary" onPress={() => setAsking(null)}>
                Cancel
              </Button>
              <Button variant="danger" isPending={busy} onPress={() => asking && decide({ decision: asking })}>
                Delete
              </Button>
            </Modal.Footer>
          </Modal.Dialog>
        </Modal.Container>
      </Modal.Backdrop>
    </>
  )
}
