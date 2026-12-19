import { Button, Card, Chip, Kbd, toast } from "@heroui/react"
import { TitleRow } from "@ostrakondb/ui"
import { useCallback, useEffect, useState } from "react"
import { categories, categoryFor } from "../decide"
import { queue, waiting } from "../sample"

const head = "flex h-13 items-center justify-between gap-2 border-b border-separator px-4 font-medium"
const row = "flex w-full items-center gap-2 text-left hover:bg-(--side-hover) aria-pressed:bg-surface-secondary cursor-pointer"

export function Queue() {
  const [id, setId] = useState(queue[0]?.id)
  const [picked, setPicked] = useState<string>()
  const [shown, setShown] = useState(false)
  const item = queue.find((q) => q.id === id) ?? queue[0]
  const isImage = item?.image !== undefined

  const choose = (next: string) => {
    setId(next)
    setPicked(undefined)
    setShown(false)
  }
  const confirm = useCallback(() => {
    if (!picked) return toast("Pick a category first.")
    toast("Deciding needs the API, which is not built yet.")
  }, [picked])

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey) return
      const target = e.target as HTMLElement
      const category = categoryFor(e.key, isImage)
      if (category) setPicked(category)
      if (e.key === "Enter" && !target.closest("button, a, input")) confirm()
    }
    addEventListener("keydown", onKey)
    return () => removeEventListener("keydown", onKey)
  }, [isImage, confirm])

  if (!item) return <TitleRow title="Queue" />

  return (
    <>
      <TitleRow title="Queue" action={<span className="text-muted">{`${waiting} waiting`}</span>} />
      <div className="grid items-start gap-2 md:grid-cols-[minmax(0,1fr)_232px] xl:grid-cols-[248px_minmax(0,1fr)_232px]">
        <Card className="gap-0 overflow-hidden p-0 max-xl:order-1 md:max-xl:col-span-2">
          <h2 className={head}>Next in line</h2>
          {queue.map((q) => (
            <button
              key={q.id}
              type="button"
              aria-pressed={q.id === item.id}
              onClick={() => choose(q.id)}
              className={`${row} flex-col items-start gap-0 border-b border-separator px-4 py-3 last:border-b-0`}
            >
              <span className="w-full truncate text-[0.9375rem] font-medium">{q.title}</span>
              <span className="text-sm text-muted">{q.hoursLeft ? `${q.from}, ${q.hoursLeft} hours left` : q.from}</span>
            </button>
          ))}
        </Card>

        <Card className="min-w-0 gap-0 overflow-hidden p-0">
          <div className={head}>
            <h2 className="truncate">{item.title}</h2>
            {item.hoursLeft && (
              <Chip variant="soft" color="warning">
                {`${item.hoursLeft} hours left`}
              </Chip>
            )}
          </div>
          {item.image ? (
            <>
              <div className="relative m-4 flex h-75 items-center justify-center overflow-hidden rounded-(--dash-corner) bg-default">
                {/* a stand in: real images arrive with the review API */}
                <div aria-hidden className={`w-55 rounded-xl bg-white p-5 text-center text-black ${shown ? "" : "blur-[14px]"}`}>
                  <p className="font-medium">Sample scam image</p>
                  <div className="mx-auto my-3 size-26 bg-[conic-gradient(#111_25%,#fff_0_50%,#111_0_75%,#fff_0)] bg-size-[16px_16px]" />
                  <p className="text-sm">{item.image.text}</p>
                </div>
                <Button variant="secondary" className="absolute bottom-3 bg-surface" onPress={() => setShown(!shown)}>
                  {shown ? "Blur image" : "Show image"}
                </Button>
              </div>
              <dl className="px-4 pb-2">
                {[
                  ["Text read", item.image.text],
                  ["QR leads to", item.image.qr],
                  ["SHA-256", `Starts ${item.image.sha}`],
                  ["dHash", item.image.dhash],
                ].map(([term, value]) => (
                  <div key={term} className="grid grid-cols-[96px_minmax(0,1fr)] gap-3 border-t border-separator py-2.5">
                    <dt className="text-muted">{term}</dt>
                    <dd className="[overflow-wrap:anywhere]">{value}</dd>
                  </div>
                ))}
              </dl>
            </>
          ) : (
            <p className="p-4 text-muted">A domain or link. It is never opened from here.</p>
          )}
        </Card>

        <Card className="gap-0 overflow-hidden p-0">
          <h2 className={head}>Category</h2>
          <div className="flex flex-col gap-0.5 p-2">
            {categories(isImage).map((name, i) => (
              <button
                key={name}
                type="button"
                aria-pressed={picked === name}
                onClick={() => setPicked(name)}
                className={`${row} h-8 rounded-(--dash-corner) px-2`}
              >
                <Kbd>{i === 9 ? 0 : i + 1}</Kbd>
                {name}
              </button>
            ))}
          </div>
          <div className="flex flex-col gap-2 border-t border-separator p-3">
            <Button fullWidth className="justify-between" onPress={confirm}>
              Confirm scam <Kbd>Enter</Kbd>
            </Button>
            {["Reject", "Delete as explicit"].map((label) => (
              <Button
                key={label}
                fullWidth
                variant="secondary"
                className="justify-start"
                onPress={() => toast("Deciding needs the API, which is not built yet.")}
              >
                {label}
              </Button>
            ))}
            <Button fullWidth variant="danger-soft" className="justify-start" onPress={() => toast("Reporting needs the API, which is not built yet.")}>
              Illegal content
            </Button>
          </div>
        </Card>
      </div>
    </>
  )
}
