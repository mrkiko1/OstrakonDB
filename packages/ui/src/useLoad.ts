import { type DependencyList, useCallback, useEffect, useState } from "react"

export type Loaded<T> = { data: T | undefined; error: unknown; loading: boolean; reload: () => void }

/** Runs `load` now and whenever `deps` change. An answer to an older run is dropped. */
export function useLoad<T>(load: () => Promise<T>, deps: DependencyList): Loaded<T> {
  const [state, setState] = useState<{ data?: T; error?: unknown; loading: boolean }>({ loading: true })
  const [round, setRound] = useState(0)
  // biome-ignore lint/correctness/useExhaustiveDependencies: the caller names what load depends on
  const run = useCallback(load, deps)
  // biome-ignore lint/correctness/useExhaustiveDependencies: round is how reload asks for another run
  useEffect(() => {
    let current = true
    setState((s) => ({ ...s, loading: true }))
    run().then(
      (data) => current && setState({ data, loading: false }),
      (error) => current && setState({ error, loading: false }),
    )
    return () => {
      current = false
    }
  }, [run, round])
  return { data: state.data, error: state.error, loading: state.loading, reload: () => setRound((r) => r + 1) }
}
