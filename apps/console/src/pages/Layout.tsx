import { ClockArrowRotateLeft, Database, House, ListCheck, Persons, ScalesBalanced } from "@gravity-ui/icons"
import { Avatar, toast } from "@heroui/react"
import { type NavEntry, Shell } from "@ostrakondb/ui"
import { Outlet } from "@tanstack/react-router"
import { useCallback } from "react"
import { waiting } from "../sample"

const nav: NavEntry[] = [
  { to: "/", label: "Review", icon: House },
  { to: "/queue", label: "Queue", icon: ListCheck, count: waiting },
  { to: "/appeals", label: "Appeals", icon: ScalesBalanced, count: 2 },
  { to: "/entries", label: "Entries", icon: Database },
  null,
  { to: "/submitters", label: "Submitters", icon: Persons },
  { to: "/audit", label: "Audit log", icon: ClockArrowRotateLeft },
]

export function Layout() {
  const search = useCallback(() => toast("Search is not built yet."), [])
  return (
    <Shell
      area="Staff"
      nav={nav}
      docs="/docs"
      onSearch={search}
      account={
        <button type="button" className="dash-user-row">
          <Avatar className="size-5">
            <Avatar.Fallback className="bg-accent text-xs text-accent-foreground">R</Avatar.Fallback>
          </Avatar>
          <span className="truncate">Reviewer</span>
        </button>
      }
    >
      <Outlet />
    </Shell>
  )
}
