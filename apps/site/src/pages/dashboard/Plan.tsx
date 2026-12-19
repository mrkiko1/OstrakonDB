import { Button, Card, Chip, toast } from "@heroui/react"
import { TitleRow } from "@ostrakondb/ui"

const plans = [
  {
    name: "Free",
    price: "0 EUR",
    note: "",
    current: true,
    lines: ["5 lookups a second, 120 a minute", "300,000 lookups a month", "50 lookups in one batch", "The full feed"],
  },
  {
    name: "Partner",
    price: "0.99 EUR a month",
    note: "or 9.90 EUR a year",
    current: false,
    lines: ["50 lookups a second, 2,000 a minute", "10,000,000 lookups a month", "500 lookups in one batch", "The full feed and the live stream"],
  },
]

export function Plan() {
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
              <p className="min-h-6 text-muted">{plan.note}</p>
            </div>
            <ul className="flex flex-col gap-2 text-muted">
              {plan.lines.map((line) => (
                <li key={line}>{line}</li>
              ))}
            </ul>
            {!plan.current && (
              <Button className="mt-auto" onPress={() => toast("Payments are not connected yet.")}>
                Get Partner
              </Button>
            )}
          </Card>
        ))}
      </div>
    </>
  )
}
