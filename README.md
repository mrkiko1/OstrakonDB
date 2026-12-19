# OstrakonDB

A public database of confirmed Discord scam content. So far this is the frontend on sample data and the backend's core: domain rules, image hashing and the database schema. There is no API yet.

## Run it

Needs Bun 1.4, Moon 2.6, Rust through rustup (the version is pinned in `rust-toolchain.toml`) and PostgreSQL 18 from Homebrew. Then, once:

```bash
bun install
```

```bash
scripts/tools.sh
```

That installs sqlx-cli and cargo-audit. The local database is its own cluster in `.tmp` on port 54330, started by the tasks that need it:

```bash
scripts/db.sh start
```

```bash
moon run site:dev
```

```bash
moon run console:dev
```

The public site and client dashboard are on port 5173, the staff review console on 5174.

## Check it

```bash
moon run :check
```

Biome, rustfmt, Clippy, types, tests, builds, the sqlx query cache and a dependency audit. The audit needs the network. CI runs the same on every push to main and every pull request.

After changing a query or a migration, refresh the query cache:

```bash
moon run store:prepare
```

To regenerate the dHash test vectors from Keroku, see [crates/hashing/README.md](crates/hashing/README.md).

## Layout

| Folder | Holds |
| --- | --- |
| `apps/site` | Public pages, sign in, client dashboard |
| `apps/console` | Staff review console |
| `packages/ui` | Theme, dashboard shell and shared components |
| `crates/domain` | Entry types, tiers, and normalized domains, URLs and email addresses |
| `crates/hashing` | SHA-256 and Keroku's dHash for images |
| `crates/store` | PostgreSQL migrations and queries |
| `scripts` | Local database and tool installs |

The look is defined in [DESIGN.md](DESIGN.md), what gets built in [docs/PLAN.md](docs/PLAN.md).

## Licenses

Code is AGPL-3.0 ([LICENSE](LICENSE)), `crates/hashing` is Apache-2.0 ([its LICENSE](crates/hashing/LICENSE)) and the published data is CC BY 4.0 ([LICENSE-DATA](LICENSE-DATA)).

## Issues and fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| Moon says `tsc: command not found` | Moon does not put a project's `node_modules/.bin` on the path | Run tools as `bun run <tool>` in `moon.yml` |
| `@vitejs/plugin-react` fails with Vite 7 | Version 6 needs Vite 8 | Stay on version 5 |
| A card ignores its own padding | A card rule outside `@layer components` beats utility classes | Keep shared card rules in that layer |
| A HeroUI component has no styles | Only the ones listed are loaded | Add its line to `packages/ui/src/styles/heroui.css` |
| A nav row loses its highlight | TanStack Router counts the query string and child paths | `activeOptions={{ exact: true, includeSearch: false }}` |
| sqlx refuses a `format!` query | sqlx 0.9 only runs dynamic SQL wrapped in `AssertSqlSafe` | Wrap it only when every part is our own text, never input |
| A screenshot in the browser pane looks faded or half drawn | Arrival animations run slowly in a hidden pane | Finish them before judging: `document.getAnimations().forEach((a) => a.finish())` |
