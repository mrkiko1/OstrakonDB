import { Button, Spinner, toast } from "@heroui/react"
import type { Staff } from "@ostrakondb/client"
import { useEffect, useState } from "react"

/** The image stays hidden until the reviewer asks to see it; only then is it fetched, and that
 *  view is in the audit log. */
export function Evidence({ item, ready }: { item: Staff.Item; ready: boolean }) {
  const [url, setUrl] = useState<string>()
  const [loading, setLoading] = useState(false)
  useEffect(
    () => () => {
      if (url) URL.revokeObjectURL(url)
    },
    [url],
  )

  const show = async () => {
    setLoading(true)
    try {
      const response = await fetch(`/staff/queue/${item.id}/image`, { credentials: "same-origin" })
      if (!response.ok) {
        const problem = await response.json().catch(() => null)
        throw new Error(problem?.detail ?? "The image could not be loaded.")
      }
      setUrl(URL.createObjectURL(await response.blob()))
    } catch (failure) {
      toast.danger(failure instanceof Error ? failure.message : "The image could not be loaded.")
    } finally {
      setLoading(false)
    }
  }

  const facts: [string, string | null | undefined][] = [
    ["Text read", item.text_read || "None sent"],
    ["QR leads to", item.qr_target || "No QR code sent"],
    ["SHA-256", item.sha256],
    ["dHash", item.dhash ?? "None: one colour"],
  ]
  return (
    <>
      <div className="relative m-4 flex h-75 items-center justify-center overflow-hidden rounded-(--dash-corner) bg-default">
        {url ? (
          <img src={url} alt="What the submitter sent" className="max-h-full max-w-full object-contain" />
        ) : (
          <Button variant="secondary" isDisabled={!ready} isPending={loading} onPress={show}>
            {loading ? <Spinner size="sm" /> : null}
            Show image
          </Button>
        )}
        {url && (
          <Button variant="secondary" className="absolute bottom-3 bg-surface" onPress={() => setUrl(undefined)}>
            Hide image
          </Button>
        )}
      </div>
      <dl className="px-4 pb-2">
        {facts.map(([term, value]) => (
          <div key={term} className="grid grid-cols-[96px_minmax(0,1fr)] gap-3 border-t border-separator py-2.5">
            <dt className="text-muted">{term}</dt>
            <dd className="[overflow-wrap:anywhere]">{value}</dd>
          </div>
        ))}
      </dl>
    </>
  )
}
