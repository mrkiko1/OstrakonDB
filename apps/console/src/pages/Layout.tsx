import { ClockArrowRotateLeft, Database, House, ListCheck, Persons, ScalesBalanced } from "@gravity-ui/icons"
import { Avatar, toast } from "@heroui/react"
import { Failure, messageOf, must, staff } from "@ostrakondb/client"
import { Failed, type NavEntry, Pending, Shell, useLoad } from "@ostrakondb/ui"
import { Navigate, Outlet, useNavigate } from "@tanstack/react-router"
import { useCallback } from "react"
import { MeContext } from "../me"

export function Layout() {
  const navigate = useNavigate()
  const search = useCallback(() => navigate({ to: "/entries" }), [navigate])
  const me = useLoad(() => must(staff.GET("/staff/me")), [])
  const overview = useLoad(() => (me.data?.second_factor ? must(staff.GET("/staff/overview")) : Promise.resolve(undefined)), [me.data?.second_factor])
  if ((me.error instanceof Failure && me.error.status === 401) || (me.data && !me.data.second_factor)) return <Navigate to="/signin" />
  const counts = { waiting: overview.data?.waiting, appeals: overview.data?.open_appeals }
  const nav: NavEntry[] = [
    { to: "/", label: "Review", icon: House },
    { to: "/queue", label: "Queue", icon: ListCheck, count: counts.waiting },
    { to: "/appeals", label: "Appeals", icon: ScalesBalanced, count: counts.appeals },
    { to: "/entries", label: "Entries", icon: Database },
    null,
    { to: "/submitters", label: "Submitters", icon: Persons },
    { to: "/audit", label: "Audit log", icon: ClockArrowRotateLeft },
  ]
  const signOut = async () => {
    await staff.POST("/staff/logout")
    toast("Signed out.")
    navigate({ to: "/signin" })
  }
  return (
    <Shell
      area="Staff"
      nav={nav}
      docs="/docs"
      onSearch={search}
      account={
        <button type="button" className="dash-user-row" onClick={signOut} title="Sign out">
          <Avatar className="size-5">
            <Avatar.Fallback className="bg-accent text-xs text-accent-foreground">{me.data?.email[0]?.toUpperCase() ?? ""}</Avatar.Fallback>
          </Avatar>
          <span className="truncate">{me.data ? `${me.data.email}, ${me.data.role}` : ""}</span>
        </button>
      }
    >
      {me.data ? (
        <MeContext value={{ me: me.data, counts, refresh: overview.reload }}>
          <Outlet />
        </MeContext>
      ) : me.error ? (
        <Failed message={messageOf(me.error)} onRetry={me.reload} />
      ) : (
        <Pending height={240} />
      )}
    </Shell>
  )
}
