import { Bars, BookOpen, ChevronLeft, Magnifier, Moon, Sun } from "@gravity-ui/icons"
import { Button, buttonVariants, Drawer, Kbd } from "@heroui/react"
import { Link, useRouterState } from "@tanstack/react-router"
import { type ComponentType, type ReactNode, type SVGProps, useEffect, useState } from "react"
import { useTheme } from "./useTheme"

/** `null` is the hairline between two groups. */
export type NavEntry = { to: string; label: string; icon: ComponentType<SVGProps<SVGSVGElement>>; count?: number } | null

type Props = {
  /** The quiet line under the name. */
  area: string
  /** Where the button in the sidebar's head leads. None, no button. */
  back?: string
  nav: NavEntry[]
  /** Above the account row, such as the upgrade card. */
  extra?: ReactNode
  account: ReactNode
  onSearch: () => void
  docs: string
  children: ReactNode
}

type SideProps = Pick<Props, "area" | "back" | "nav" | "extra" | "account"> & { dark: boolean; toggle: () => void }

function Sidebar({ area, back, nav, extra, account, dark, toggle }: SideProps) {
  const theme = dark ? "Use light mode" : "Use dark mode"
  return (
    <div className="dash-side">
      <div className="dash-side-head">
        {back ? (
          <Link to={back} className="dash-head-back" aria-label="Back to the site">
            <ChevronLeft />
          </Link>
        ) : (
          <span />
        )}
        <Link to="/" className="dash-head-name">
          OstrakonDB
          <small>{area}</small>
        </Link>
      </div>
      <nav aria-label="Dashboard">
        {nav.map((entry, i) =>
          entry ? (
            // without exact, the first page of a section stays lit on all of its pages
            <Link key={entry.to} to={entry.to} activeOptions={{ exact: true, includeSearch: false }} className="dash-nav-row">
              <entry.icon aria-hidden />
              {entry.label}
              {entry.count !== undefined && <span className="ml-auto text-sm text-muted">{entry.count}</span>}
            </Link>
          ) : (
            // biome-ignore lint/suspicious/noArrayIndexKey: separators never move
            <hr key={i} className="dash-group-line" />
          ),
        )}
      </nav>
      {extra && <div className="dash-side-extra">{extra}</div>}
      <div className="dash-side-foot">
        {account}
        <button type="button" className="dash-top-icon" aria-label={theme} title={theme} onClick={toggle}>
          {dark ? <Sun /> : <Moon />}
        </button>
      </div>
    </div>
  )
}

/** Keroku's console layout: a 270px sidebar, a 57px top bar and a 64rem column that alone scrolls. */
export function Shell({ area, back, nav, extra, account, onSearch, docs, children }: Props) {
  const [dark, toggle] = useTheme()
  const [open, setOpen] = useState(false)
  const path = useRouterState({ select: (s) => s.location.pathname })
  const title = nav.find((entry) => entry?.to === path)?.label ?? ""
  const side = { area, back, nav, extra, account, dark, toggle }

  // biome-ignore lint/correctness/useExhaustiveDependencies: leaving a page closes the drawer
  useEffect(() => setOpen(false), [path])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement).closest("input, textarea, [contenteditable]")
      if (e.key === "f" && !e.metaKey && !e.ctrlKey && !typing) onSearch()
    }
    addEventListener("keydown", onKey)
    return () => removeEventListener("keydown", onKey)
  }, [onSearch])

  return (
    <div className="dash grid grid-cols-[minmax(0,1fr)] grid-rows-[minmax(0,1fr)] lg:grid-cols-[var(--side-width)_minmax(0,1fr)]">
      <aside className="dash-side-frame min-h-0 max-lg:hidden">
        <Sidebar {...side} />
      </aside>
      <Drawer.Backdrop isOpen={open} onOpenChange={setOpen}>
        <Drawer.Content placement="left">
          <Drawer.Dialog aria-label="Menu" className="w-[270px] bg-background p-0">
            <Sidebar {...side} />
          </Drawer.Dialog>
        </Drawer.Content>
      </Drawer.Backdrop>

      <div className="flex min-h-0 min-w-0 flex-col">
        <header className="dash-topbar">
          <Button isIconOnly variant="secondary" aria-label="Menu" className="dash-menu-button lg:hidden" onPress={() => setOpen(true)}>
            <Bars />
          </Button>
          <button type="button" className="dash-nav-row dash-topbar-search max-lg:hidden" onClick={onSearch}>
            <Magnifier aria-hidden />
            Search
            <Kbd>F</Kbd>
          </button>
          <span className="dash-topbar-title">{title}</span>
          <Link to={docs} className={`${buttonVariants({ variant: "secondary" })} ml-auto max-lg:hidden`}>
            <BookOpen />
            Docs
          </Link>
        </header>
        <main className="relative min-h-0 flex-1 overflow-y-auto overscroll-contain">
          <div className="dash-content">{children}</div>
        </main>
      </div>
    </div>
  )
}
