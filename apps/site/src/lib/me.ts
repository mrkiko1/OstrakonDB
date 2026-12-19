import type { Public } from "@ostrakondb/client"
import { createContext, useContext } from "react"

export type Me = Public.Me

export const MeContext = createContext<{ me: Me; reload: () => void } | null>(null)

/** The signed in account, inside the dashboard. */
export function useMe() {
  const value = useContext(MeContext)
  if (!value) throw new Error("useMe outside the dashboard")
  return value
}
