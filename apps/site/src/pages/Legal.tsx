import { Card } from "@heroui/react"
import { Facts, H1, H2, Prose } from "../Prose"
import { PublicPage } from "../PublicPage"

/** Both pages are drafts until a lawyer has read them, and say so at the top. */
function Draft() {
  return (
    <Card role="note" className="border border-warning px-4 py-3.5">
      This is a draft. It has not been reviewed by a lawyer yet and may change before OstrakonDB opens.
    </Card>
  )
}

export function Terms() {
  return (
    <PublicPage>
      <Prose>
        <H1>Terms</H1>
        <Draft />
        <H2>What OstrakonDB is</H2>
        <p>
          A database of Discord scam domains, links and images that people reviewed. It tells you what we found; it does not promise that anything not listed is
          safe, and it is no reason on its own to ban anyone.
        </p>
        <H2>Your account and keys</H2>
        <p>
          One person per account. Keep your keys secret: what is done with them counts against your account. We may suspend keys used to scrape, overload or
          poison the database.
        </p>
        <H2>Limits and plans</H2>
        <p>
          Free and Partner have the limits on the plan page. There is no service level agreement. Partner is billed through Polar, which is the merchant of
          record and handles payment, invoices and refunds.
        </p>
        <H2>The data</H2>
        <p>
          Published entries are licensed under CC BY 4.0: you may copy and republish them, paid or not, if you credit OstrakonDB. Submissions you send become
          part of the database once reviewed.
        </p>
        <H2>Appeals</H2>
        <p>Anyone can appeal an entry. An open appeal does not remove it. We aim to answer within seven days.</p>
      </Prose>
    </PublicPage>
  )
}

export function Privacy() {
  return (
    <PublicPage>
      <Prose>
        <H1>Privacy</H1>
        <Draft />
        <H2>What we keep</H2>
        <Facts
          rows={[
            ["Account", "Your email address, a hash of your password, and the Discord account ID if you link one."],
            ["Keys", "A hash of each key, its name and when it was last used. The key itself is shown once and never stored."],
            ["Usage", "How many lookups your account made each day. Not what you looked up."],
            ["Appeals", "The reason you give. No email address: you read the answer through a private link."],
            ["Images", "Images sent for review are stored encrypted and deleted after the decision, or after 72 hours at most."],
            ["Addresses", "Your IP address is held in memory for up to two minutes to limit requests, and is not written down."],
          ]}
        />
        <H2>What is never in the database</H2>
        <p>No Discord user IDs, server IDs or message text of the people a scam was sent to or by.</p>
        <H2>Who else handles it</H2>
        <Facts
          rows={[
            ["Polar", "Payments for Partner, as merchant of record."],
            ["Resend", "The confirmation and password reset mails."],
            ["Cloudflare", "Carries the traffic to our server."],
          ]}
        />
        <H2>Your rights</H2>
        <p>You can delete your account in settings at any time; your keys stop working at once. To ask what we hold about you, write to us.</p>
      </Prose>
    </PublicPage>
  )
}
