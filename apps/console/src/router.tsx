import { createRootRoute, createRoute, createRouter, Outlet } from "@tanstack/react-router"
import { Appeals } from "./pages/Appeals"
import { Audit } from "./pages/Audit"
import { Entries } from "./pages/Entries"
import { Layout } from "./pages/Layout"
import { NotBuilt } from "./pages/NotBuilt"
import { Queue } from "./pages/Queue"
import { Review } from "./pages/Review"
import { SignIn } from "./pages/SignIn"
import { Submitters } from "./pages/Submitters"

const root = createRootRoute({ component: Outlet, notFoundComponent: () => <NotBuilt title="Page not found" /> })
const app = createRoute({ getParentRoute: () => root, id: "app", component: Layout })
const page = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => app, path, component })

export const router = createRouter({
  routeTree: root.addChildren([
    createRoute({ getParentRoute: () => root, path: "/signin", component: SignIn }),
    app.addChildren([
      page("/", Review),
      page("/queue", Queue),
      page("/appeals", Appeals),
      page("/entries", Entries),
      page("/submitters", Submitters),
      page("/audit", Audit),
      page("/docs", () => <NotBuilt title="Docs" />),
    ]),
  ]),
})

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router
  }
}
