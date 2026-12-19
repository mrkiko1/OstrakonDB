import { Code, Facts, H1, H2, Prose } from "../Prose"
import { PublicPage } from "../PublicPage"

const api = typeof location === "undefined" ? "https://ostrakondb.com" : location.origin

export function Docs() {
  return (
    <PublicPage>
      <Prose>
        <H1>Docs</H1>
        <p className="text-muted">Everything a chat app or bot needs to look up scam domains, links and images, or to keep its own copy in sync.</p>

        <H2 id="quickstart">Quickstart</H2>
        <p>Make a key in the dashboard and send it in the Authorization header. A domain lookup:</p>
        <Code>{`curl ${api}/v1/domains/free-nitro-gift.example \\\n  -H "Authorization: Bearer $OSTRAKON_KEY"`}</Code>
        <p>
          The answer has an <code>entry</code> when the domain is listed, or under a listed domain: a listing of scam.com also covers login.scam.com. Its{" "}
          <code>tier</code> is <code>confirmed</code> when one reviewer checked it and <code>verified</code> when two did, or one and an outside source. No
          entry means not listed, which does not make anything safe.
        </p>

        <H2 id="lookups">Lookups</H2>
        <Facts
          rows={[
            ["GET /v1/domains/{domain}", "One domain. Unicode names work and are compared in punycode."],
            [
              "POST /v1/urls/lookup",
              'A link, as {"url": "https://..."} in the body so it stays out of logs. A listed domain covers its links. Short links are followed, and resolved says where they lead.',
            ],
            [
              "POST /v1/images/lookup",
              '{"sha256": "...", "dhash": "...", "max_distance": 3}: an exact match by file hash, and near matches within max_distance bits of the dHash, 3 unless you send 0 to 10.',
            ],
            [
              "POST /v1/lookup",
              "A batch of mixed items, each with a type of domain, url or image. Every item gets an answer or an error, in order. Short links are not followed in a batch.",
            ],
          ]}
        />
        <p>
          <code>lookalike_of</code> names a brand when a domain is spelled with look-alike characters, listed or not. Treat it as a hint.
        </p>
        <p>A near match only means an image looks like a listed one. Alert your staff and leave it up: near hashes can be forged.</p>

        <H2 id="limits">Limits</H2>
        <Facts
          rows={[
            ["Free", "5 a second, 120 a minute, 300,000 a month, 50 items a batch"],
            ["Partner", "50 a second, 2,000 a minute, 10,000,000 a month, 500 items a batch, and the live stream"],
          ]}
        />
        <p>
          Limits count for the whole account, not per key. A batch counts once against the second and the minute, and once per item against the month. Every
          answer carries <code>Ostrakon-Remaining-Month</code>. Past a limit you get 429 with <code>Retry-After</code> in seconds.
        </p>

        <H2 id="feed">Feed</H2>
        <p>To keep your own copy: load a snapshot once, then ask for the changes after its number. Asking from 0 replays everything.</p>
        <Facts
          rows={[
            ["GET /v1/feed/manifest", "The latest number and the current snapshots, newest first, each with its SHA-256."],
            [
              "GET /v1/feed/snapshots/{id}",
              "A signed bundle of every published entry: a zstd compressed tar with JSON Lines, a compiled index, the licence and the attribution.",
            ],
            [
              "GET /v1/feed/changes?after=N",
              "Up to 1,000 numbered lines after N. Ask again while more is true. 410 means you are behind the oldest snapshot: reload one.",
            ],
            ["GET /v1/feed/stream", "Partner: Server-Sent Events, one line per event, resumable with Last-Event-ID."],
            ["GET /v1/feed/keys", "The Ed25519 keys responses are signed with. Pin the one the manifest names."],
          ]}
        />
        <Code>{`{"seq":1042,"op":"upsert","id":"0190...","type":"image","sha256":"9f2c...","dhash":"c3a1f0e4b2d09817","category":"casino","tier":"confirmed","first_seen":"2026-12-19","expires_at":"2027-12-19"}\n{"seq":1043,"op":"remove","id":"0190..."}`}</Code>
        <p>
          Apply lines in order of <code>seq</code>; both operations are safe to apply twice. The manifest and changes carry{" "}
          <code>Ostrakon-Signature: t=&lt;unix seconds&gt;,k=&lt;key id&gt;,s=&lt;base64&gt;</code>. Check the Ed25519 signature of <code>t</code>, a dot, and
          the body bytes against the pinned key, and refuse anything signed more than five minutes from now, so a tampered or replayed feed is caught.
        </p>
        <p>Entries expire unless they are seen again: domains and links after 90 days, images after 365. Expired and revoked entries arrive as removals.</p>

        <H2 id="hashing">Hashing images</H2>
        <p>
          SHA-256 of the file finds exact copies. The dHash is Keroku's 64 bit difference hash of a 9 by 8 grid of grey cells, written as 16 hex digits. The
          full description and test images are in the hashing crate of the source, under Apache-2.0, so you can port it.
        </p>

        <H2 id="submitting">Submitting</H2>
        <p>
          Keys we approve by hand can send <code>POST /v1/submissions</code> for domains and links and <code>POST /v1/submissions/image</code> for images, and
          report hits with <code>POST /v1/sightings</code>. Everything sent waits for a person to review it. Buying Partner does not grant this.
        </p>

        <H2 id="errors">Errors</H2>
        <p>
          Errors are <code>application/problem+json</code> with <code>status</code>, <code>title</code> and a <code>detail</code> that says what failed and how
          to fix it. The full API is described in OpenAPI in the source.
        </p>

        <H2 id="csam">Child sexual abuse material</H2>
        <p>
          OstrakonDB does not cover it. To detect it, use Microsoft PhotoDNA, Thorn Safer or Google CSAI Match. If you find it, do not download or share it:
          report it to NCMEC's CyberTipline, to the INHOPE hotline in your country (in Poland, Dyzurnet.pl), and to Discord's Trust and Safety team.
        </p>
      </Prose>
    </PublicPage>
  )
}
