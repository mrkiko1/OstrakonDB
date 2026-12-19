import { Button, Chip, Input, Label, TextField, toast } from "@heroui/react"
import { messageOf, must, type Staff, staff } from "@ostrakondb/client"
import { ago, Empty, Failed, Pending, Section, SimpleTable, TitleRow, useLoad } from "@ostrakondb/ui"
import { type FormEvent, useState } from "react"
import { categoryName } from "../decide"
import { useMe } from "../me"
import { Ask } from "./Ask"
import { Hosts } from "./Hosts"

const kinds = { domain: "Domain", url: "Link", image: "Image" } as const

export function Entries() {
  const { me } = useMe()
  const admin = me.role === "admin"
  const [q, setQ] = useState("")
  const [searched, setSearched] = useState("")
  const found = useLoad(() => (searched ? must(staff.GET("/staff/entries", { params: { query: { q: searched } } })) : Promise.resolve(null)), [searched])
  const [revoking, setRevoking] = useState<Staff.EntryItem | null>(null)

  const search = (e: FormEvent) => {
    e.preventDefault()
    setSearched(q.trim())
  }
  const revoke = async (reason: string) => {
    if (!revoking) return
    await must(staff.POST("/staff/entries/{id}/revoke", { params: { path: { id: revoking.id } }, body: { reason } }))
    toast.success("Revoked. The removal goes out with the next feed number.")
    setRevoking(null)
    found.reload()
  }

  return (
    <>
      <TitleRow title="Entries" />
      <form onSubmit={search} className="flex gap-2 max-sm:flex-col">
        <TextField value={q} onChange={setQ} className="flex-1" aria-label="Search entries">
          <Input placeholder="The start of a domain or link, or a whole SHA-256" maxLength={2048} />
        </TextField>
        <Button type="submit">Search</Button>
      </form>
      {found.error ? (
        <Failed message={messageOf(found.error)} />
      ) : searched && !found.data ? (
        <Pending height={160} />
      ) : found.data && found.data.length === 0 ? (
        <Empty title="Nothing matches">Any status is searched, candidates included.</Empty>
      ) : found.data ? (
        <SimpleTable
          label="Entries found"
          columns={["Entry", "Type", "Category", "Status", "Last seen", "Actions"]}
          rows={found.data.map((e) => ({
            id: e.id,
            cells: [
              e.title,
              kinds[e.type],
              categoryName(e.category),
              <Chip key="status" variant="soft" color={e.status === "confirmed" || e.status === "verified" ? "danger" : "default"}>
                {e.status}
              </Chip>,
              ago(e.last_seen),
              admin && (e.status === "confirmed" || e.status === "verified") ? (
                <Button key="revoke" size="sm" variant="danger-soft" onPress={() => setRevoking(e)}>
                  Revoke
                </Button>
              ) : (
                ""
              ),
            ],
          }))}
        />
      ) : null}
      <Ask
        open={revoking !== null}
        onClose={() => setRevoking(null)}
        title={`Revoke ${revoking?.title ?? ""}?`}
        warning="A removal goes out to every consumer. Listing it again needs a new review."
        action="Revoke"
        onSubmit={revoke}
      />
      {admin && <Hosts />}
      {admin && <Partner />}
    </>
  )
}

function Partner() {
  const [email, setEmail] = useState("")
  const [granting, setGranting] = useState<boolean | null>(null)
  const grant = async (reason: string) => {
    if (granting === null) return
    await must(staff.POST("/staff/partner", { body: { email: email.trim(), granted: granting, reason } }))
    toast.success(granting ? "Partner granted." : "The grant is removed.")
    setGranting(null)
  }
  return (
    <Section title="Partner by hand">
      <div className="flex flex-wrap items-end gap-2">
        <TextField value={email} onChange={setEmail} type="email" className="min-w-60 flex-1">
          <Label>Account email</Label>
          <Input />
        </TextField>
        <Button variant="secondary" isDisabled={!email.trim()} onPress={() => setGranting(true)}>
          Grant
        </Button>
        <Button variant="secondary" isDisabled={!email.trim()} onPress={() => setGranting(false)}>
          Remove grant
        </Button>
      </div>
      <Ask
        open={granting !== null}
        onClose={() => setGranting(null)}
        title={granting ? "Grant Partner?" : "Remove the Partner grant?"}
        warning={granting ? "The account gets Partner limits until the grant is removed, without paying." : "A paying subscription is not affected."}
        action={granting ? "Grant" : "Remove"}
        onSubmit={grant}
      />
    </Section>
  )
}
