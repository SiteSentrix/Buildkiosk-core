# Agent reference: running the app, progress docs, hooks

Moved out of AGENTS.md (which stays under 150 lines). AGENTS.md has the rules; this file has the detail.

## Running and looking at the app
- `cargo run -p buildkiosk -- demo --data ./demo-data` creates a demo company with sample projects (all fictional:
  never use real companies' names), then `cargo run -p buildkiosk -- serve --data ./demo-data --bind 127.0.0.1:8080`
  and sign in at `http://127.0.0.1:8080` (the demo prints its sign-in).
- `buildkiosk run --data DIR --company SLUG --as EMAIL|system COMMAND '{json params}'` runs any command;
  `buildkiosk commands` lists them; `buildkiosk mcp --data DIR --company SLUG --as EMAIL` is the MCP server
  (see [`docs/api.md`](docs/api.md)).
- **For UI work, look at the result**: take a screenshot with the preinstalled headless Chromium
  (`chromium --headless --screenshot=/tmp/shot.png --window-size=1280,900 URL`; sign in first or use a page that
  doesn't need it) and read the PNG, at desktop and phone widths. Page tests in `crates/web` render pages to HTML and
  assert on them without a browser.
- Shell gotcha in some environments: `mv`/`cp` are aliased interactive — use `/bin/mv -f` / `/bin/cp -f`.
- Parallel agents: separate `CARGO_TARGET_DIR` per agent (or a git worktree each); edit only the files you own;
  register new modules and tables under your area's `// --` marker so merges stay clean. Delete your target dir when
  you finish.

## Roadmap and progress docs
- [`ROADMAP.md`](ROADMAP.md): stage, what exists by area, upcoming, progress log.
- [`docs/gaps.md`](docs/gaps.md): every known shortfall, ranked; the work list.
- [`docs/architecture.md`](docs/architecture.md), [`docs/development.md`](docs/development.md),
  [`docs/api.md`](docs/api.md), [`docs/deployment.md`](docs/deployment.md),
  [`docs/bidder-portal.md`](docs/bidder-portal.md).

When a task lands, update in the same commit: the gap entry in `docs/gaps.md` if it closed or shrank, and the
ROADMAP's "Where we are" table, "Upcoming" list and progress log. Update each touched doc's status line.
- Say what was measured and what is estimated; never claim a number you did not measure.
- Keep the README's pre-release note and its tool tables in step with the ROADMAP headline and what ships (a tool or a major capability that lands gets a line in the README's tables).

## Claude Code hooks (`.claude/settings.json`, scripts in `.claude/hooks/`)
Block destructive commands (rm -rf outside build dirs, force-push, hard reset on main, edits that disable CI) and
edits to `.env*`, keys, `LICENSE-*` and `Cargo.lock` (unless the task is a dependency change: say so, then
`touch .claude/state/allow-lockfile`); `rustfmt` the edited `.rs` file; the Stop hook runs `cargo fmt --check`
and then the keep-going logic. All hooks fail open (log to `.claude/state/hook.log`).
