import { buttonVariants, Card, Chip } from "@heroui/react"
import { Link } from "@tanstack/react-router"
import { counts } from "../lib/sample"
import { PublicPage } from "../PublicPage"
import { Lookup } from "./Lookup"

const verdicts = [
  ["Verified scam", "danger", "Two reviewers, or one and an outside source.", "Delete it, and sanction by your own rules."],
  ["Confirmed scam", "danger", "One reviewer checked it.", "Delete it and alert your staff."],
  ["Near match", "warning", "An image looks like a listed one.", "Alert your staff and leave it up."],
  ["Not listed", "default", "Nothing is known. That does not make it safe.", "Use your own checks."],
] as const

const n = (value: number) => value.toLocaleString("en-US")

export function Home() {
  return (
    <PublicPage>
      <div className="pt-16 pb-6 text-center max-sm:pt-8">
        <h1 className="text-[clamp(2rem,5vw,3rem)] leading-[1.1] font-medium tracking-[-0.025em] text-balance">
          Check a Discord scam before anyone clicks it.
        </h1>
        <p className="mx-auto mt-4 max-w-[46ch] text-muted">Look up a domain or a link. Every confirmed entry was checked by a person.</p>
      </div>
      <Lookup />
      <p className="mt-4 text-center text-sm text-muted">{`${n(counts.domains)} domains, ${n(counts.links)} links and ${n(counts.images)} images listed.`}</p>

      <section className="mt-18">
        <h2 className="mb-4 text-lg font-medium">What a result means</h2>
        <Card className="gap-0 overflow-hidden p-0">
          {verdicts.map(([name, color, sure, act]) => (
            <div
              key={name}
              className="grid grid-cols-[150px_1fr_1fr] items-center gap-4 border-b border-separator px-4 py-3.5 last:border-b-0 max-sm:grid-cols-1 max-sm:gap-1"
            >
              <span>
                <Chip color={color} variant="soft">
                  {name}
                </Chip>
              </span>
              <span>{sure}</span>
              <span>{act}</span>
            </div>
          ))}
        </Card>
      </section>

      <section className="mt-18">
        <h2 className="text-lg font-medium">Put it in your bot</h2>
        <p className="mt-2 text-muted">Free keys get 300,000 lookups a month. Partner raises that to 10 million and adds a live stream for 0.99 EUR a month.</p>
        <pre className="mt-4 rounded-(--dash-card) bg-default p-4 font-sans text-sm whitespace-pre-wrap [overflow-wrap:anywhere]">
          {'curl https://api.ostrakondb.example/v1/domains/free-nitro-gift.example \\\n  -H "Authorization: Bearer $OSTRAKON_KEY"'}
        </pre>
        <div className="mt-4 flex flex-wrap gap-2">
          <Link to="/docs" className={buttonVariants({ variant: "secondary" })}>
            Read the docs
          </Link>
          <Link to="/signin" className={buttonVariants({ variant: "ghost" })}>
            Get a key
          </Link>
        </div>
      </section>

      <footer className="mt-18 flex flex-wrap justify-between gap-x-6 gap-y-2 border-t border-separator pt-6 text-sm text-muted">
        <span>Scams, spam and phishing only.</span>
        <span className="flex gap-4">
          <Link to="/terms">Terms</Link>
          <Link to="/privacy">Privacy</Link>
        </span>
      </footer>
    </PublicPage>
  )
}
