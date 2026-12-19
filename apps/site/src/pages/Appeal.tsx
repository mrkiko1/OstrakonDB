import { Button, FieldError, Label, TextArea, TextField } from "@heroui/react"
import { messageOf, site } from "@ostrakondb/client"
import { Link, useNavigate, useSearch } from "@tanstack/react-router"
import { type FormEvent, useState } from "react"
import { PublicPage } from "../PublicPage"
import { Lookup } from "./Lookup"

const MAX_REASON = 2000

/** Filing an appeal against one entry. Reached from the entry's result, which names it. */
export function Appeal() {
  const { entry, q, type } = useSearch({ from: "/appeal" })
  const navigate = useNavigate()
  const [reason, setReason] = useState("")
  const [file, setFile] = useState<File | null>(null)
  const [error, setError] = useState("")
  const [busy, setBusy] = useState(false)

  if (!entry) {
    return (
      <PublicPage>
        <div className="pt-16 pb-6">
          <h1 className="text-[clamp(1.75rem,4vw,2.25rem)] leading-tight font-medium">Appeal an entry</h1>
          <p className="mt-3 max-w-[60ch] text-muted">
            Find the entry first. Its page has the appeal button. Answers usually take up to seven days, and the entry stays listed while we look.
          </p>
        </div>
        <Lookup />
      </PublicPage>
    )
  }

  const submit = async (e: FormEvent) => {
    e.preventDefault()
    if (!reason.trim()) return setError("Explain why the entry is wrong.")
    setBusy(true)
    const form = new FormData()
    form.set("entry_id", entry)
    form.set("reason", reason.trim())
    if (file) form.set("file", file)
    try {
      const { data, error: problem, response } = await site.POST("/site/appeals", { body: form as never, bodySerializer: (b) => b as FormData })
      if (!response.ok || !data) throw new Error(problem?.detail ?? "The appeal was not sent. Try again.")
      navigate({ to: "/appeal/status", hash: data.secret, search: { new: true } })
    } catch (failure) {
      setError(failure instanceof Error ? failure.message : messageOf(failure))
      setBusy(false)
    }
  }

  return (
    <PublicPage>
      <form noValidate onSubmit={submit} className="flex flex-col gap-4 pt-16">
        <h1 className="text-[clamp(1.75rem,4vw,2.25rem)] leading-tight font-medium [overflow-wrap:anywhere]">{`Appeal ${q || "this entry"}`}</h1>
        <p className="max-w-[60ch] text-muted">
          Tell us why it is wrong. We do not ask for your email: you get a private link to read our answer. The entry stays listed until we decide.
        </p>
        <TextField value={reason} onChange={setReason} isInvalid={error !== ""} maxLength={MAX_REASON}>
          <Label>Why the entry is wrong</Label>
          <TextArea rows={6} />
          <div className="min-h-5 text-sm">
            {error ? <FieldError>{error}</FieldError> : <span className="text-muted">{`${reason.length} of ${MAX_REASON} characters`}</span>}
          </div>
        </TextField>
        {type === "image" && (
          <label className="flex flex-col gap-1">
            <span className="font-medium">The image, if you have it</span>
            <input type="file" accept="image/png,image/jpeg,image/webp,image/gif" onChange={(e) => setFile(e.target.files?.[0] ?? null)} />
            <span className="text-sm text-muted">Up to 10 MB. Reviewers see it for at most 72 hours, then it is deleted.</span>
          </label>
        )}
        <div className="flex flex-wrap gap-2">
          <Button type="submit" isPending={busy}>
            Send the appeal
          </Button>
          <Link to="/result" search={{ q: q ?? "" }} className="flex h-10 items-center px-3 text-link">
            Back to the entry
          </Link>
        </div>
      </form>
    </PublicPage>
  )
}
