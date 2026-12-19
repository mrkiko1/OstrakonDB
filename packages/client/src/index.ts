// The typed clients for both servers. Types come from the Rust code through OpenAPI; regenerate
// them with `moon run client:generate`.
import createClient from "openapi-fetch"
import type { paths as PublicPaths } from "./public"
import type { paths as StaffPaths } from "./staff"

export type * as Public from "./public"
export type * as Staff from "./staff"

/** Same origin: the dev server proxies to the API, production serves both from one host. */
export const site = createClient<PublicPaths>({ baseUrl: "", credentials: "same-origin" })
export const staff = createClient<StaffPaths>({ baseUrl: "", credentials: "same-origin" })

/** A failed call, carrying the server's own message and its status. */
export class Failure extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message)
  }
}

const UNREACHABLE = "The server could not be reached. Check your connection and try again."

/** The data of a call, or a `Failure` with the problem's detail. */
export async function must<T>(call: Promise<{ data?: T; error?: unknown; response: Response }>): Promise<T> {
  let result: Awaited<typeof call>
  try {
    result = await call
  } catch {
    throw new Failure(UNREACHABLE, 0)
  }
  const { data, error, response } = result
  if (response.ok) return data as T
  const detail = typeof error === "object" && error !== null && "detail" in error && typeof error.detail === "string" ? error.detail : null
  throw new Failure(detail ?? UNREACHABLE, response.status)
}

/** The message to show for anything a call threw. */
export const messageOf = (e: unknown) => (e instanceof Failure ? e.message : UNREACHABLE)
