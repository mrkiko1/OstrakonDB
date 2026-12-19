import type { Staff } from "@ostrakondb/client"
import { createContext, useContext } from "react"

export const MeContext = createContext<{ me: Staff.Me; counts: { waiting?: number; appeals?: number }; refresh: () => void } | null>(null)

/** The signed in staff member, inside the console. */
export function useMe() {
  const value = useContext(MeContext)
  if (!value) throw new Error("useMe outside the console")
  return value
}
