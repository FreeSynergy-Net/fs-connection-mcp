# fs-connection-mcp: checklist

What is left to complete this repo. Design: the cut `CUT-mcp-bridge` (accepted by both advisors 21.12.2026).

## Blockers (nothing below is released before these are done)

- [ ] BLOCKER before any write command (MCP-2) and before any listed command may return personal data: AI sessions run under their OWN operating system user, and the door seats them by that user (peer credentials). Until then the bridge is attribution, not a wall (`--as` is self-declared).

## First slice MCP-1 (read only, one real command headless)

- [ ] New repo gate: licence files, CI caller with the Windows check job, MSRV job (rmcp 3.16.0 needs Rust 1.88; workspace rust-version 1.95 = the gate floor)
- [ ] Crate implementing `McpEntry` of fs-kernel-starter with the official SDK `rmcp` (stock first); own code only where rmcp lacks something, and say what in the review
- [ ] `tools/list` = the declared commands of the installed modules, filtered in this order, each only removes: kind ceiling `ai_access` (until it exists: an explicit allow list), `human_only`/Audience, the user's `fs.mcp.enabled`, the permit profile of the actor's seat (`seat.ai.reader`, data, read by the DOOR too)
- [ ] `tools/call` through `connect_seat` and `invokeIf` with `Actor::Ai(<actor>)`; the voucher (the person who started the server) is attribution only; a refusal of the door is a tool error with its code, never a protocol error
- [ ] Floor: the entry can only produce AI seats; no `--as` value yields a person seat or the owner; the vault is unreachable by construction; a `secret` field is never shown
- [ ] Ledger row BEFORE every answer (starter ledger file, append-only, private 0600, actor + voucher + command + verdict, argument NAMES only, never values); the call is refused when the append fails; moves to fs-module-log when that exists
- [ ] Kit rows (red first): switch off ends with `mcp-disabled`; no `--as` is exit 2; a people-only command called by name though not listed is refused by the DOOR; a write command is refused for `seat.ai.reader`; no vault command ever listed; the log row names the actor and the voucher; the call is refused when the log write fails; a secret field is dropped
- [ ] Proof: `workflow.list` through the bridge on the installed stock (one real start), then `build.run` / `build.result` of fs-module-build
- [ ] Card: `mcp-disabled` attempts may be counted (a switch-off call is refused today without any row)
- [ ] Card: the rmcp gaps: a `ListToolsResult` constructor, a title hook that takes a text NAME, and the weight of `schemars` and `tokio`
- [x] M1b: the real door adapter marks every field of basic type `secret` as `Field::secret` (the gate drops those) (21.12.2026: `SeatDoor` + `SecretNames`; the SOURCE of the names is the card below)

## After MCP-1

- [ ] MCP-2: write commands for named seats (`seat.ai.builder`), after the blocker above
- [ ] MCP-3: the ceiling `ai_access` from the kind sheet instead of the allow list
- [ ] MCP-4: workflow steps one by one over the same bridge (the controllers' fallback), then the build pipeline as one workflow
- [ ] Full test and the deep security review before V1 (this is the door to the AI)

## Cards from the advisors' rows (21.12.2026)

- [ ] M1b test at the host: the text of `HostProvided` (the allow list and extra deny kinds) comes from the human-only settings through the door, never from a user-writable file (`HostProvided::new` is public, so this holds only by the host's wiring)
- [x] M1b test with the REAL door: the door adapter marks fields of basic type `secret` as `Field::secret` (without_secrets filters only what is marked) (21.12.2026: `tests/seat_link.rs` serves a real `Guarded` of fs-rpc 0.14.4; `tests/seat_door.rs` for the marks)
- [ ] MCP-2: when the final ledger row fails AFTER a write command has run, do not drop the answer: report "done, not logged" and raise an alarm (dropping would hide a change that was made)
- [ ] `mcp-disabled` attempts may be counted (nothing runs while the switch is off; a count shows probing)
- [ ] The rmcp gaps: `ListToolsResult` is non-exhaustive without a constructor taking tools; no title/description hook for a text NAME (the NAME is passed as the description string); the `server` and `transport-io` features pull `schemars` and `tokio`; report upstream through the user's profile, never fork
- [ ] Packaging (both advisors, option C): the adapters sit in `fs-starter-host` behind the cargo feature `mcp` (off in the window build, on in a headless package); `fs-starter` (the McpEntry trait) never depends on rmcp; CI builds BOTH feature sets on every platform including Windows; a check (cargo tree or a test) proves the default window tree has no rmcp or schemars; `fs-starter mcp` is ALWAYS its own process, never a thread of a running window host; the headless package is its own named catalog package and says at install: MCP bridge, off by default
- [ ] Release `fs-connection-mcp` (CI-built, index run) before the starter takes it from the registry (until then only a DEV-ONLY patch)
- [ ] Seat link: the SOURCE of `Routes` (command -> module and form key) and of `SecretNames` is only a data value object today (`RouteTable`); the catalog adapter of the host must fill both from the declarations (the form whose type is the command's kind)
- [ ] Seat link: a door that can serve an AI seat must not be buildable without secret marks (card A10 of fs-rpc, not here)
- [x] Seat link: `form.read` must never appear in a shipped allow list (the door refuses it for an AI seat; a gate row should say so) (22.12.2026: row in `tests/floor.rs`)
- [x] Seat link: the first word of the shipped allow list is `workflow.list` (22.12.2026: `data/allow-list.toml`)
- [ ] Seat link: the call arguments `limit`, `cursor` and `filter` are not passed on yet (one page of at most 100 records)
- [ ] V1 gate: the bridge runs as its own operating system user; until then the narrowing is attribution, not a boundary (README)
- [ ] The starter's cargo feature `mcp` and its copy of the adapters go away; the starter only starts the program by name
- [ ] Seat link: `Route.module` and `Route.form` should be typed names (§7a.7), not bare strings
- [ ] K1: `Routes` and `SecretNames` come ONLY from the trusted catalog (installed, system-owned sheets), never from a user-writable file (a forged route points the AI at another socket)
- [ ] K2: one deadline for the whole seat call (the narrowing and the page are raw promises; a silent module holds the bridge thread forever)
- [ ] K3: when the AI's `Arguments` are used, only as the typed where through the door
- [ ] K4: the honest-limit sentence stays in the README until the V1 own-OS-user gate is met

