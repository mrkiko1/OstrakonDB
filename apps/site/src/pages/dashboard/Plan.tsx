import { Button, Card, Chip, toast } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { count, day, TitleRow } from "@ostrakondb/ui"
import { useEffect, useState } from "react"
import { useMe } from "../../lib/me"

function lines(l: { per_second: number; per_minute: number; per_month: number; per_batch: number; stream: boolean }) {
  return [
    `${count(l.per_second)} lookups a second, ${count(l.per_minute)} a minute`,
    `${count(l.per_month)} lookups a month`,
    `${count(l.per_batch)} lookups in one batch`,
    l.stream ? "The full feed and the live stream" : "The full feed",
  ]
}

const FREE = { per_second: 5, per_minute: 120, per_month: 300_000, per_batch: 50, stream: false }
const PARTNER = { per_second: 50, per_minute: 2_000, per_month: 10_000_000, per_batch: 500, stream: true }

export function Plan() {
  const { me, reload } = useMe()
  const [busy, setBusy] = useState<string | null>(null)
  const partner = me.plan === "partner"
  const sub = me.subscription

  useEffect(() => {
    if (new URLSearchParams(location.search).get("checkout") === "done") {
      toast.success("Thanks. Partner turns on as soon as Polar confirms the payment.")
      reload()
    }
  }, [reload])

  const go = async (what: "month" | "year" | "portal") => {
    setBusy(what)
    try {
      const { url } = await must(what === "portal" ? site.POST("/site/portal") : site.POST("/site/checkout", { body: { interval: what } }))
      location.assign(url)
    } catch (failure) {
      toast.danger(messageOf(failure))
      setBusy(null)
    }
  }

  const renewal = sub?.current_period_end ? `${sub.cancel_at_period_end ? "Ends" : "Renews"} on ${day(sub.current_period_end)}` : ""
  const plans = [
    { name: "Free", price: "0 EUR", note: "", current: !partner, limits: FREE },
    { name: "Partner", price: "0.99 EUR a month", note: "or 9.90 EUR a year", current: partner, limits: PARTNER },
  ]
  return (
    <>
      <TitleRow title="Plan" />
      <div className="grid gap-2 md:grid-cols-2">
        {plans.map((plan) => (
          <Card key={plan.name} className="gap-4 p-5">
            <div className="flex items-center justify-between gap-2">
              <h2 className="text-[1.0625rem] font-medium">{plan.name}</h2>
              {plan.current && <Chip variant="soft">Your plan</Chip>}
            </div>
            <div>
              <p className="text-[1.75rem] leading-[35px] font-medium">{plan.price}</p>
              <p className="min-h-6 text-muted">{plan.current && partner ? renewal || "Granted by OstrakonDB" : plan.note}</p>
            </div>
            <ul className="flex flex-col gap-2 text-muted">
              {lines(plan.limits).map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
            {plan.name === "Partner" && !partner && (
              <div className="mt-auto flex flex-col gap-2">
                <div className="flex flex-wrap gap-2">
                  <Button isDisabled={!me.payments} isPending={busy === "month"} onPress={() => go("month")}>
                    Get Partner
                  </Button>
                  <Button variant="secondary" isDisabled={!me.payments} isPending={busy === "year"} onPress={() => go("year")}>
                    Pay yearly
                  </Button>
                </div>
                {!me.payments && <p className="text-sm text-muted">Payments are not connected yet.</p>}
              </div>
            )}
            {plan.name === "Partner" && partner && sub && (
              <Button className="mt-auto" variant="secondary" isPending={busy === "portal"} onPress={() => go("portal")}>
                Manage billing
              </Button>
            )}
          </Card>
        ))}
      </div>
    </>
  )
}
