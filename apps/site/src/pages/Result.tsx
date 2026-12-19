import { ShieldExclamation } from "@gravity-ui/icons"
import { buttonVariants, Chip } from "@heroui/react"
import { messageOf, must, site } from "@ostrakondb/client"
import { category, day, Failed, Pending, useLoad } from "@ostrakondb/ui"
import { Link, useSearch } from "@tanstack/react-router"
import { PublicPage } from "../PublicPage"
import { Lookup } from "./Lookup"

export function Result() {
  const { q, dhash } = useSearch({ from: "/result" })
  const query = q.trim()
  // a dropped image arrives as its two hashes; anything typed is searched as text
  const found = useLoad(
    () =>
      !query
        ? Promise.resolve(null)
        : dhash
          ? must(site.POST("/site/search/image", { body: { sha256: query, dhash } }))
          : must(site.POST("/site/search", { body: { q: query } })),
    [query, dhash],
  )
  const entry = found.data?.entry
  const near = found.data?.near ?? []
  return (
    <PublicPage>
      <div className="pt-2">
        <Lookup key={q} start={q} />
      </div>
      {query === "" ? (
        <p className="mt-10 text-muted">Paste a domain, link or hash to check it.</p>
      ) : found.loading ? (
        <div className="mt-10">
          <Pending height={160} label="Checking" />
        </div>
      ) : found.error ? (
        <div className="mt-10">
          <Failed message={messageOf(found.error)} onRetry={found.reload} />
        </div>
      ) : (
        <div className="mt-10">
          <div className="flex flex-wrap gap-2">
            {entry ? (
              <>
                <Chip color="danger" variant="soft">
                  <ShieldExclamation aria-hidden />
                  {entry.tier === "verified" ? "Verified scam" : "Confirmed scam"}
                </Chip>
                <Chip variant="soft">{category(entry.category)}</Chip>
              </>
            ) : near.length > 0 ? (
              <Chip color="warning" variant="soft">
                Near match
              </Chip>
            ) : (
              <Chip variant="soft">Not listed</Chip>
            )}
          </div>
          <h1 className="mt-4 text-[clamp(1.5rem,5vw,2.25rem)] leading-tight font-medium [overflow-wrap:anywhere]">{found.data?.shown}</h1>
          {found.data?.resolved && <p className="mt-2 text-muted [overflow-wrap:anywhere]">{`This short link leads to ${found.data.resolved}.`}</p>}
          <p className="mt-3 max-w-[60ch] text-lg">
            {entry
              ? entry.value && found.data?.shown !== entry.value
                ? `This is covered by the listing of ${entry.value}, a confirmed scam. Delete messages that link to it and tell your staff.`
                : "This is a confirmed scam. Delete messages that link to it and tell your staff."
              : near.length > 0
                ? "This image looks like a listed scam image. Alert your staff and let a person decide: near matches can be forged."
                : "This is not in the database. That does not make it safe, so check where it leads before you trust it."}
          </p>
          {entry && (
            <>
              <dl className="mt-6 border-y border-separator">
                {[
                  ["Checked by", entry.tier === "verified" ? "Two reviewers, or one and an outside source" : "One reviewer"],
                  ["First seen", day(entry.first_seen)],
                  ["Last seen", day(entry.last_seen)],
                  ["Expires", `${day(entry.expires_at)}, unless it is seen again`],
                ].map(([term, value]) => (
                  <div
                    key={term}
                    className="grid grid-cols-[150px_1fr] gap-4 border-b border-separator py-3.5 last:border-b-0 max-sm:grid-cols-1 max-sm:gap-0.5"
                  >
                    <dt className="text-muted">{term}</dt>
                    <dd>{value}</dd>
                  </div>
                ))}
              </dl>
              <div className="mt-6 flex flex-wrap items-center justify-between gap-4">
                <p className="text-muted">Is this your domain, or is the entry wrong?</p>
                <Link
                  to="/appeal"
                  search={{ entry: entry.id, q: found.data?.shown ?? "", type: entry.type }}
                  className={buttonVariants({ variant: "secondary" })}
                >
                  Appeal this entry
                </Link>
              </div>
            </>
          )}
        </div>
      )}
    </PublicPage>
  )
}
