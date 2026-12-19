import { createRootRoute, createRoute, createRouter } from "@tanstack/react-router"
import { Layout } from "./pages/Layout"
import { NotBuilt } from "./pages/NotBuilt"
import { Queue } from "./pages/Queue"
import { Review } from "./pages/Review"

const root = createRootRoute({ component: Layout, notFoundComponent: () => <NotBuilt title="Page not found" /> })
const page = <Path extends string>(path: Path, component: () => React.ReactNode) => createRoute({ getParentRoute: () => root, path, component })

export const router = createRouter({
  routeTree: root.addChildren([
    page("/", Review),
    page("/queue", Queue),
    page("/appeals", () => <NotBuilt title="Appeals" />),
    page("/entries", () => <NotBuilt title="Entries" />),
    page("/submitters", () => <NotBuilt title="Submitters" />),
    page("/audit", () => <NotBuilt title="Audit log" />),
    page("/docs", () => <NotBuilt title="Docs" />),
  ]),
})

declare module "@tanstack/react-router" {
  interface Register {
    router: typeof router
  }
}
