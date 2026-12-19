# OstrakonDB

A public database of confirmed Discord scam content, for chat apps and Discord bots: a keyed lookup API, a signed feed, a public site with appeals, and a review console. It runs locally; nothing is deployed yet.

## Run it

Needs Bun 1.4, Moon 2.6, Rust through rustup (the version is pinned in `rust-toolchain.toml`) and PostgreSQL 18 from Homebrew. Then, once:

```bash
bun install
```

```bash
scripts/tools.sh
```

That installs sqlx-cli, cargo-audit and wasm-bindgen. The local database is its own cluster in `.tmp` on port 54330, started by whatever needs it. Each server role runs in its own terminal, with development secrets made in `.tmp/secrets` on first run:

```bash
scripts/dev.sh public
```

```bash
scripts/dev.sh staff
```

```bash
scripts/dev.sh worker
```

Then the two apps, which proxy their API calls to those servers:

```bash
moon run site:dev
```

```bash
moon run console:dev
```

The site and dashboard are on port 5173, the review console on 5174. Mail is written to `.tmp/mail` instead of sent. To use the console, sign up on the site, then make that account an admin; it sets up an authenticator app at its first console sign in:

```bash
scripts/dev.sh staff-add you@example.com admin
```

`scripts/dev.sh totp-reset you@example.com` removes a lost authenticator. The worker imports the outside lists at start and daily.

## Check it

```bash
moon run :check
```

Biome, rustfmt, Clippy, types, tests against a fresh Postgres database each, builds, the sqlx query cache, the generated API client and a dependency audit. The audit needs the network. CI runs the same on every push to main and every pull request.

After changing a query or a migration, refresh the query cache:

```bash
moon run store:prepare
```

After changing a route or anything it sends, regenerate the API client:

```bash
moon run client:generate
```

To regenerate the dHash test vectors from Keroku, see [crates/hashing/README.md](crates/hashing/README.md).

## Layout

| Folder | Holds |
| --- | --- |
| `apps/site` | Public pages, sign in, appeals, docs, the account dashboard |
| `apps/console` | Staff review console |
| `packages/ui`, `packages/client`, `packages/hashing-wasm` | Shared UI, the generated API client, image hashing in the browser |
| `crates/*` | The Rust backend: one binary, `ostrakon`, with public, staff and worker roles |
| `ATTRIBUTION.md`, `LICENSE-DATA` | What goes inside every snapshot bundle |
| `scripts` | Local database, development runner and tool installs |

The crates: `domain` (types and normalization), `hashing` and `hashing-wasm`, `index` (the compiled lookup file), `resolve` (short links), `store` (every query), `auth`, `vault`, `limiter`, `feed` (lines, signing, snapshot bundles), `mail`, `polar`, `web` (shared HTTP), `public`, `staff`, `worker` and `server` (the binary). Every setting the server reads is in [.env.example](.env.example).

## Licenses

Code is AGPL-3.0 ([LICENSE](LICENSE)), `crates/hashing` and `crates/index` are Apache-2.0 ([LICENSE](crates/hashing/LICENSE)) and the published data is CC BY 4.0 ([LICENSE-DATA](LICENSE-DATA)).

## Issues and fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| Moon says `tsc: command not found` | Moon does not put a project's `node_modules/.bin` on the path | Run tools as `bun run <tool>` in `moon.yml` |
| `@vitejs/plugin-react` fails with Vite 7 | Version 6 needs Vite 8 | Stay on version 5 |
| A card ignores its own padding | A card rule outside `@layer components` beats utility classes | Keep shared card rules in that layer |
| A HeroUI component has no styles | Only the ones listed are loaded | Add its line to `packages/ui/src/styles/heroui.css` |
| A nav row loses its highlight | TanStack Router counts the query string and child paths | `activeOptions={{ exact: true, includeSearch: false }}` |
| sqlx refuses a `format!` query | sqlx 0.9 only runs dynamic SQL wrapped in `AssertSqlSafe` | Wrap it only when every part is our own text, never input |
| A one-time link says it was already used, though it worked | React's StrictMode runs effects twice in development, so the request went out twice | Keep one request per token in a module-level map, as `Confirm.tsx` does |
| `openapi-typescript` fails on `ts.factory` | TypeScript 7 has no JavaScript compiler API | `packages/client` keeps TypeScript 5 for the generator |
| `cargo build` says a query has no cached data | The build is offline against `crates/store/.sqlx` | `moon run store:prepare`, or build with `SQLX_OFFLINE=false` and `DATABASE_URL` set to the migrated dev database |
| The browser pane's launcher cannot start `scripts/dev.sh` | macOS keeps it from running shell scripts in Documents | Run the server roles in a terminal |
| A screenshot in the browser pane looks faded or half drawn | Arrival animations run slowly in a hidden pane | Finish them before judging: `document.getAnimations().forEach((a) => a.finish())` |
