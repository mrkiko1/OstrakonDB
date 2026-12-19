import { ShieldExclamation } from "@gravity-ui/icons"
import { buttonVariants, Chip } from "@heroui/react"
import { Link, useSearch } from "@tanstack/react-router"
import { find, normalize } from "../lib/lookup"
import { entries } from "../lib/sample"
import { PublicPage } from "../PublicPage"
import { Lookup } from "./Lookup"

export function Result() {
  const { q } = useSearch({ from: "/result" })
  const entry = find(entries, q)
  const shown = normalize(q)
  return (
    <PublicPage>
      <div className="pt-2">
        <Lookup key={q} start={q} />
      </div>
      {shown === "" ? (
        <p className="mt-10 text-muted">Paste a domain, link or hash to check it.</p>
      ) : (
        <div className="mt-10">
          <div className="flex flex-wrap gap-2">
            {entry ? (
              <>
                <Chip color="danger" variant="soft">
                  <ShieldExclamation aria-hidden />
                  {entry.tier === "verified" ? "Verified scam" : "Confirmed scam"}
                </Chip>
                <Chip variant="soft">{entry.category}</Chip>
              </>
            ) : (
              <Chip variant="soft">Not listed</Chip>
            )}
          </div>
          <h1 className="mt-4 text-[clamp(1.5rem,5vw,2.25rem)] leading-tight font-medium [overflow-wrap:anywhere]">{shown}</h1>
          <p className="mt-3 max-w-[60ch] text-lg">
            {entry
              ? "This is a confirmed scam. Delete messages that link to it and tell your staff."
              : "This is not in the database. That does not make it safe, so check where it leads before you trust it."}
          </p>
          {entry && (
            <>
              <dl className="mt-6 border-y border-separator">
                {[
                  ["Checked by", entry.tier === "verified" ? "Two reviewers" : "One reviewer"],
                  ["First seen", entry.firstSeen],
                  ["Last seen", entry.lastSeen],
                  ["Expires", `${entry.expires}, unless it is seen again`],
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
                <Link to="/appeal" className={buttonVariants({ variant: "secondary" })}>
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
