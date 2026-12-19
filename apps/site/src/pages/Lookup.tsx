import { Magnifier, Picture } from "@gravity-ui/icons"
import { Button, Input, toast } from "@heroui/react"
import { useNavigate } from "@tanstack/react-router"
import { useRef, useState } from "react"
import { hashImage } from "../lib/hashImage"

/** The one search box: a domain, a link or a hash, typed; or an image, dropped or chosen. */
export function Lookup({ start = "" }: { start?: string }) {
  const [q, setQ] = useState(start)
  const [busy, setBusy] = useState(false)
  const picker = useRef<HTMLInputElement>(null)
  const navigate = useNavigate()

  const check = async (file: File | undefined) => {
    if (!file) return
    setBusy(true)
    try {
      const { sha256, dhash } = await hashImage(file)
      navigate({ to: "/result", search: { q: sha256, dhash } })
    } catch (failure) {
      toast.danger(failure instanceof Error ? failure.message : "The image could not be read.")
    } finally {
      setBusy(false)
    }
  }

  return (
    <form
      className="flex gap-2 max-sm:flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (q.trim()) navigate({ to: "/result", search: { q: q.trim() } })
      }}
      onDragOver={(e) => e.preventDefault()}
      onDrop={(e) => {
        e.preventDefault()
        check(e.dataTransfer.files[0])
      }}
    >
      <div className="relative flex-1">
        <Magnifier aria-hidden className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted" />
        <Input
          className="w-full pl-10"
          aria-label="Domain, link or SHA-256 hash"
          placeholder="Paste a domain, link or hash, or drop an image"
          maxLength={2048}
          value={q}
          onChange={(e) => setQ(e.target.value)}
        />
      </div>
      <input ref={picker} type="file" accept="image/png,image/jpeg,image/webp,image/gif" hidden onChange={(e) => check(e.target.files?.[0])} />
      <div className="flex gap-2">
        <span title="Check an image" className="flex">
          <Button isIconOnly variant="secondary" aria-label="Check an image" isPending={busy} onPress={() => picker.current?.click()}>
            <Picture />
          </Button>
        </span>
        <Button type="submit" className="max-sm:flex-1">
          Check
        </Button>
      </div>
    </form>
  )
}
