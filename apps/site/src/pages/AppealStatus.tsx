import { Button, Card, Chip, toast } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { day, Failed, Pending, useLoad } from "@ostrakondb/ui"
import { useSearch } from "@tanstack/react-router"
import { useState } from "react"
import { PublicPage } from "../PublicPage"

const shown = {
  open: ["Waiting for an answer", "warning"],
  upheld: ["Removed: the entry was wrong", "success"],
  denied: ["Kept: the entry stands", "default"],
} as const

/** Read through the private link. The secret is the fragment, so it never reaches a server log. */
export function AppealStatus() {
  const secret = location.hash.slice(1)
  const { new: isNew } = useSearch({ from: "/appeal/status" })
  const appeal = useLoad(() => must(site.POST("/site/appeals/status", { body: { secret } })), [secret])
  const [checking, setChecking] = useState(false)

  const check = async () => {
    setChecking(true)
    try {
      const after = await must(site.POST("/site/appeals/dns", { body: { secret } }))
      if (after.dns?.verified) toast.success("The record is there. Thanks.")
      else toast("The record is not visible yet. DNS changes can take an hour; check again later.")
      appeal.reload()
    } catch (failure) {
      toast.danger(messageOf(failure))
    } finally {
      setChecking(false)
    }
  }
  const copy = () =>
    navigator.clipboard.writeText(location.href).then(
      () => toast.success("Copied"),
      () => toast.danger("Your browser blocked copying. Copy the address from the address bar."),
    )

  return (
    <PublicPage>
      <div className="flex flex-col gap-4 pt-16">
        <h1 className="text-[clamp(1.75rem,4vw,2.25rem)] leading-tight font-medium">Your appeal</h1>
        {isNew && (
          <Card className="flex-row flex-wrap items-center justify-between gap-3 border border-accent px-4 py-3.5">
            <p>Keep this page's address. It is the only way to read our answer, and we cannot send it again.</p>
            <Button variant="secondary" onPress={copy}>
              Copy the link
            </Button>
          </Card>
        )}
        {!secret ? (
          <Failed message="This link is missing its secret part. Open the whole link you saved." />
        ) : appeal.error ? (
          <Failed message={messageOf(appeal.error)} onRetry={appeal.reload} />
        ) : !appeal.data ? (
          <Pending height={200} />
        ) : (
          <>
            <div className="flex flex-wrap items-center gap-2">
              <Chip variant="soft" color={shown[appeal.data.status][1]}>
                {shown[appeal.data.status][0]}
              </Chip>
              <span className="text-muted">{`Sent ${day(appeal.data.created_at)}`}</span>
            </div>
            <p className="text-lg [overflow-wrap:anywhere]">{appeal.data.entry}</p>
            {appeal.data.reply && (
              <Card className="px-4 py-3.5">
                <p className="text-sm text-muted">Our answer</p>
                <p className="mt-1 whitespace-pre-line">{appeal.data.reply}</p>
              </Card>
            )}
            {appeal.data.status === "open" && <p className="text-muted">{`We aim to answer within ${appeal.data.answer_days} days.`}</p>}
            {appeal.data.dns && appeal.data.status === "open" && (
              <Card className="gap-2 px-4 py-3.5">
                <p className="font-medium">{appeal.data.dns.verified ? "You proved you own the domain" : "Prove you own the domain"}</p>
                {!appeal.data.dns.verified && (
                  <>
                    <p className="text-muted">Add this TXT record in your DNS, then check it here. Without it, we judge the appeal on its reason alone.</p>
                    <dl className="grid grid-cols-[80px_minmax(0,1fr)] gap-x-3 gap-y-1">
                      <dt className="text-muted">Name</dt>
                      <dd className="[overflow-wrap:anywhere]">{appeal.data.dns.name}</dd>
                      <dt className="text-muted">Value</dt>
                      <dd className="[overflow-wrap:anywhere]">{appeal.data.dns.value}</dd>
                    </dl>
                    <Button className="self-start" variant="secondary" isPending={checking} onPress={check}>
                      Check the record
                    </Button>
                  </>
                )}
              </Card>
            )}
          </>
        )}
      </div>
    </PublicPage>
  )
}
