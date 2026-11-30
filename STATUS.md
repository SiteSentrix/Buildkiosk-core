# Status

_Updated every session; under 40 lines. Longer history is in the ROADMAP progress log._

## Last task
- 2026-11-30: #5 part 1 of 3: project invitations (`invite.create`, `.resend`, `.revoke`, `.list`; project admins only; link never stored). Next: part 2 emailing and accept page, part 3 QA story.
- 2026-11-04: #33 `Authenticator` wired into `/login` (`App::with_authenticator`); auth change, needs-review.
- 2026-11-04: #34 `CommandGuard` in the engine (`App::with_command_guard`) and `Tenants::remove`.
- 2026-11-04: #32 regression tools as a library (`crates/regress-kit`); stories unchanged.
- 2026-11-04: #31 `buildkiosk_server::route_patterns()`, the public list of the server's routes (test: list = router).
- 2026-11-04: #30 Timesheets at Read: the page, its sidebar link and `timesheet.list` open at Read and show the
  person's own hours read-only (the Subcontractor template); logging still needs Standard. PR "Fixes #30".
- 2026-11-04: `TenantResolver` wired: every request resolves its company and goes to that company's own `App`
  (`crates/server/src/tenants.rs`); the default (`SingleCompany`) keeps single-company servers unchanged. Tests for
  both. PR "Wire the tenant resolver" (needs-review).
- 2026-11-04: initial core copied from the earlier private workspace (one fresh commit, no history); vendor
  wording removed; `public-guard` CI job; extension traits in `crates/core/src/ext.rs`; agent kit and Claude Code
  hooks. PR "Initial core from buildkiosk" (needs-review).

## In progress
- #3 QA bot regression suite, part 2 (approve and comment flows, CSV and `.xer` imports, every upload route, per-role pages; `docs/qa.md`): PR open, needs-review. Findings #21-#24, #30 are quarantined in `qa/known-skips.json` until 2026-11-17.

## Next (from docs/core-vs-enterprise.md and docs/gaps.md)
1. Invite by email with an accept flow and per-project roles (uses `ext::InviteAccept`).
2. Wire the other extension traits into the server (`MailSender`, `BlobStore`, `BackgroundJob`,
   `FeatureFlags`); `TenantResolver` and `Authenticator` are done.
3. Owner/client portal (reuse the token-portal pattern from the bidder and prequal portals).

## Blockers / owner decisions
- Licence for the public repo is MIT OR Apache-2.0 as inherited; attorney question Q15 is still open.
