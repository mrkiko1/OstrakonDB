import { createRootRoute, createRoute, createRouter, Outlet } from "@tanstack/react-router"
import { Appeal } from "./pages/Appeal"
import { AppealStatus } from "./pages/AppealStatus"
import { Confirm } from "./pages/Confirm"
import { Docs } from "./pages/Docs"
import { Appeals } from "./pages/dashboard/Appeals"
import { Feed } from "./pages/dashboard/Feed"
import { Keys } from "./pages/dashboard/Keys"
import { DashboardLayout } from "./pages/dashboard/Layout"
import { Overview } from "./pages/dashboard/Overview"
import { Plan } from "./pages/dashboard/Plan"
import { Settings } from "./pages/dashboard/Settings"
import { Submissions } from "./pages/dashboard/Submissions"
import { Usage } from "./pages/dashboard/Usage"
import { Home } from "./pages/Home"
import { Privacy, Terms } from "./pages/Legal"
import { NotWritten } from "./pages/NotWritten"
import { Reset } from "./pages/Reset"
import { Result } from "./pages/Result"
import { SignIn } from "./pages/SignIn"

const root = createRootRoute({ component: Outlet, notFoundComponent: () => <NotWritten title="Page not found" /> })
const page = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => root, path, component })

const result = createRoute({
  getParentRoute: () => root,
  path: "/result",
  validateSearch: (search): { q: string; dhash?: string } => ({
    q: typeof search.q === "string" ? search.q.slice(0, 2048) : "",
    dhash: typeof search.dhash === "string" && /^[0-9a-f]{16}$/.test(search.dhash) ? search.dhash : undefined,
  }),
  component: Result,
})

const text = (value: unknown, max: number) => (typeof value === "string" ? value.slice(0, max) : "")

const appeal = createRoute({
  getParentRoute: () => root,
  path: "/appeal",
  validateSearch: (search): { entry?: string; q?: string; type?: string } => ({
    entry: text(search.entry, 64) || undefined,
    q: text(search.q, 2048) || undefined,
    type: text(search.type, 16) || undefined,
  }),
  component: Appeal,
})

const appealStatus = createRoute({
  getParentRoute: () => root,
  path: "/appeal/status",
  validateSearch: (search): { new?: boolean } => (search.new === true || search.new === "true" ? { new: true } : {}),
  component: AppealStatus,
})

const dashboard = createRoute({ getParentRoute: () => root, path: "/dashboard", component: DashboardLayout })
const inside = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => dashboard, path, component })

const tree = root.addChildren([
  page("/", Home),
  result,
  page("/signin", SignIn),
  page("/confirm", Confirm),
  page("/reset", Reset),
  page("/docs", Docs),
  appeal,
  appealStatus,
  page("/terms", Terms),
  page("/privacy", Privacy),
  dashboard.addChildren([
    inside("/", Overview),
    inside("/keys", Keys),
    inside("/usage", Usage),
    inside("/feed", Feed),
    inside("/appeals", Appeals),
    inside("/submissions", Submissions),
    inside("/plan", Plan),
    inside("/settings", Settings),
  ]),
])

export const router = createRouter({ routeTree: tree })

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router
  }
}
