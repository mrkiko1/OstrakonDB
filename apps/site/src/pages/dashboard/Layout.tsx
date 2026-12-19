import { ArrowsRotateLeft, ArrowUpFromLine, ChartColumn, ChevronDown, CreditCard, Gear, House, Key, ScalesBalanced, Xmark } from "@gravity-ui/icons"
import { Avatar, Button, buttonVariants, Card, toast } from "@heroui/react"
import { type NavEntry, Shell } from "@ostrakondb/ui"
import { Link, Outlet } from "@tanstack/react-router"
import { useCallback, useState } from "react"
import { account } from "../../lib/sample"

const nav: NavEntry[] = [
  { to: "/dashboard", label: "Overview", icon: House },
  { to: "/dashboard/keys", label: "API keys", icon: Key },
  { to: "/dashboard/usage", label: "Usage", icon: ChartColumn },
  { to: "/dashboard/feed", label: "Feed", icon: ArrowsRotateLeft },
  null,
  { to: "/dashboard/appeals", label: "Appeals", icon: ScalesBalanced },
  { to: "/dashboard/submissions", label: "Submissions", icon: ArrowUpFromLine },
  null,
  { to: "/dashboard/plan", label: "Plan", icon: CreditCard },
  { to: "/dashboard/settings", label: "Settings", icon: Gear },
]

const HIDDEN = "ostrakonUpgrade"

function Upgrade() {
  const [hidden, setHidden] = useState(() => localStorage.getItem(HIDDEN) === "hidden")
  if (hidden) return null
  return (
    <Card className="relative border border-accent text-sm">
      <p className="pr-7">Partner gives you 50 lookups a second and a live stream.</p>
      <Link to="/dashboard/plan" className={buttonVariants({ fullWidth: true })}>
        See plans
      </Link>
      <Button
        isIconOnly
        variant="ghost"
        size="sm"
        aria-label="Hide"
        className="absolute top-1.5 right-1.5"
        onPress={() => {
          localStorage.setItem(HIDDEN, "hidden")
          setHidden(true)
        }}
      >
        <Xmark />
      </Button>
    </Card>
  )
}

export function DashboardLayout() {
  const search = useCallback(() => toast("Search is not built yet."), [])
  return (
    <Shell
      area="by Keroku"
      back="/"
      nav={nav}
      docs="/docs"
      onSearch={search}
      extra={<Upgrade />}
      account={
        <Link to="/dashboard/settings" className="dash-user-row">
          <Avatar className="size-5">
            <Avatar.Fallback className="bg-accent text-xs text-accent-foreground">{account.email[0]?.toUpperCase()}</Avatar.Fallback>
          </Avatar>
          <span className="truncate">{account.email}</span>
          <ChevronDown aria-hidden className="ml-auto size-4 shrink-0" />
        </Link>
      }
    >
      <Outlet />
    </Shell>
  )
}
