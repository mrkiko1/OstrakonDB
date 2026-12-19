# OstrakonDB

A public database of confirmed Discord scam content. So far this is the frontend on sample data: there is no API yet.

## Run it

Needs Bun and Moon.

```bash
bun install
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

Lint, types, tests and builds.

## Layout

| Folder | Holds |
| --- | --- |
| `apps/site` | Public pages, sign in, client dashboard |
| `apps/console` | Staff review console |
| `packages/ui` | Theme, dashboard shell and shared components |

The look is defined in [DESIGN.md](DESIGN.md), what gets built in [docs/PLAN.md](docs/PLAN.md).

## Issues and fixes

| Symptom | Cause | Fix |
| --- | --- | --- |
| Moon says `tsc: command not found` | Moon does not put a project's `node_modules/.bin` on the path | Run tools as `bun run <tool>` in `moon.yml` |
| `@vitejs/plugin-react` fails with Vite 7 | Version 6 needs Vite 8 | Stay on version 5 |
| A card ignores its own padding | A card rule outside `@layer components` beats utility classes | Keep shared card rules in that layer |
| A HeroUI component has no styles | Only the ones listed are loaded | Add its line to `packages/ui/src/styles/heroui.css` |
| A nav row loses its highlight | TanStack Router counts the query string and child paths | `activeOptions={{ exact: true, includeSearch: false }}` |
| A screenshot in the browser pane looks faded or half drawn | Arrival animations run slowly in a hidden pane | Finish them before judging: `document.getAnimations().forEach((a) => a.finish())` |
