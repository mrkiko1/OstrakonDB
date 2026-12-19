import { createRootRoute, createRoute, createRouter, Outlet } from "@tanstack/react-router"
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
import { NotWritten } from "./pages/NotWritten"
import { Result } from "./pages/Result"
import { SignIn } from "./pages/SignIn"

const root = createRootRoute({ component: Outlet, notFoundComponent: () => <NotWritten title="Page not found" /> })
const page = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => root, path, component })

const result = createRoute({
  getParentRoute: () => root,
  path: "/result",
  validateSearch: (search): { q: string } => ({ q: typeof search.q === "string" ? search.q.slice(0, 2048) : "" }),
  component: Result,
})

const dashboard = createRoute({ getParentRoute: () => root, path: "/dashboard", component: DashboardLayout })
const inside = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => dashboard, path, component })

const tree = root.addChildren([
  page("/", Home),
  result,
  page("/signin", SignIn),
  page("/docs", () => <NotWritten title="Docs" />),
  page("/appeal", () => <NotWritten title="Appeal" />),
  page("/terms", () => <NotWritten title="Terms" />),
  page("/privacy", () => <NotWritten title="Privacy" />),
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
