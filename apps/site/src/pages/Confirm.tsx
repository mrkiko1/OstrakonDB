import { buttonVariants } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { Failed, Pending, useLoad } from "@ostrakondb/ui"
import { Link } from "@tanstack/react-router"
import { AuthFrame } from "../AuthFrame"

/** A link works once, so one request per token, however often the page renders. */
const sent = new Map<string, Promise<unknown>>()

/** Opened from the confirmation mail. The secret is in the fragment, so it never reaches a server log. */
export function Confirm() {
  const token = location.hash.slice(1)
  const done = useLoad(() => {
    const once = sent.get(token) ?? must(site.POST("/site/email/confirm", { body: { token } }))
    sent.set(token, once)
    return once
  }, [token])
  return (
    <AuthFrame title="Confirm your email address">
      {done.loading ? (
        <Pending height={56} label="Confirming" />
      ) : done.error ? (
        <Failed message={messageOf(done.error)} />
      ) : (
        <div className="flex flex-col gap-4 text-center">
          <p>Your address is confirmed. You can make API keys now.</p>
          <Link to="/dashboard/keys" className={buttonVariants({ fullWidth: true })}>
            Make a key
          </Link>
        </div>
      )}
    </AuthFrame>
  )
}
