import { Magnifier } from "@gravity-ui/icons"
import { Button, Input } from "@heroui/react"
import { useNavigate } from "@tanstack/react-router"
import { useState } from "react"

export function Lookup({ start = "" }: { start?: string }) {
  const [q, setQ] = useState(start)
  const navigate = useNavigate()
  return (
    <form
      className="flex gap-2 max-sm:flex-col"
      onSubmit={(e) => {
        e.preventDefault()
        if (q.trim()) navigate({ to: "/result", search: { q: q.trim() } })
      }}
    >
      <div className="relative flex-1">
        <Magnifier aria-hidden className="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-muted" />
        <Input
          className="w-full pl-10"
          aria-label="Domain, link or SHA-256 hash"
          placeholder="Paste a domain, link or hash"
          maxLength={2048}
          value={q}
          onChange={(e) => setQ(e.target.value)}
        />
      </div>
      <Button type="submit">Check</Button>
    </form>
  )
}
