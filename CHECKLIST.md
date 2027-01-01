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


## The smallest working path of the bridge (cards of 25.12.2026; each blocker is named)

Order: 1, 2, 3, 4 in this order; 5 and 6 run beside them; 7 is the user's own step after 1-4 are released. The bridge starts the ACTION (a word on a target), never a bare command; which workflow runs for it is the setting's choice, as for a button. Where a thing below can be an object (the action words, the workflow profile, the tool list), it is data of the sheets and the profile, not code of this crate.

- [ ] M1. The first proof on the installed stock: `workflow.list` through the bridge and the starter, one real start (this is MCP-1 above). Blocked by the index: the starter and this crate need the released door (the rpc line) and the interfaces line 0.12.
- [ ] M2. The tools are GENERATED from the one registry of command words, `RegisteredWords` (a read-only trait in the module contract crate, filled by the host from the installed module sheets): one tool per registered word the AI seat may see, filtered by the word's declaration (human-only, risk, read-only), never written by hand per command. The tool list is injected from the registry, so the bridge keeps no list of words of its own; a word the registry does not know is no tool. The shipped allow list stays until the registry exists in a release.
- [ ] M3. `workflow.start` = the start of an ACTION through the door's action port (target, word, typed arguments; answer: run reference and state done, waiting or refused with what is missing). An AI seat gets `forbidden` unless the workflow profile says it may ask AND a person confirms. The confirmation is given on the person's OWN surface, never over the bridge: it shows the exact action, target and every argument, is bound to those plan bytes (as the workflow's plan binding does), is one-shot and expires; owner = the person, initiator = the AI, and the steps judge the AI initiator too. The run belongs to a person, the AI only asks. Blocked: the door words `run.start`, `run.get` and `run.answer` of the workflow door (not on main) and the durable run.
- [ ] M4. `run.get` (read: state and steps) and `run.answer` (a person answers a waiting step): `run.answer` refuses every non-person actor; a question step for a person leaves the run WAITING and returns the run reference. Blocked by M3 and the durable run.
- [ ] M5. The floor as named kit rows that run at every release (nothing here may be weakened by M2-M4): the switch `fs.mcp.enabled` is off by default and set only by a person; a human-only or seat-only word is refused for bot, run and AI seat by the door even when called by name; the vault and the no-AI kinds are unreachable; a secret field is never shown; a ledger row before every answer and the call is refused when the append fails; an AI-started run carries the AI initiator (row in the door); `--as <a person>` is refused; an argument changed after a confirmation is refused; a confirmation that comes over the bridge is refused.
- [ ] M6. The seat comes from the peer's operating-system user, never from an argument: AI sessions run under their OWN operating-system user and the door seats them by that user (card at the top of this file). `--as` only picks among the AI actors bound to that OS user and never names a person. UNTIL this is built, every call, reads included (M1 and every read), is seated as an AI seat with the reader floor, and `--as <a person>` is refused. No write over MCP before it.
- [ ] M7. Sessions talk through it (the user's two steps, nothing before M1-M4 are released): a person switches `fs.mcp.enabled` on in the settings, and one line in the shell where the client runs adds the stdio server `fs-starter mcp --as <actor>` (one process per actor; the actor is an AI actor bound to the peer's OS user as M6 says, never a person). The first flow to watch is the local pipe flow once M3 and M4 exist; the remote-repository flow also needs the durable run and person-only steps with a fresh proof after the resume.
- [ ] M11 (security, user rule 28.12.): once MCP exists it has NO way to read anything from outside. There is no anonymous or external caller and no read path except an ENROLLED AI seat that passes the door and the owner's consent. Today `--as <actor>` is self-declared and the gate takes any name: add the port `Enrolled` (default: nobody, fail closed) and make `list_tools` and `call_tool` refuse any caller that is not an enrolled seat with its own code `not-enrolled`, BEFORE the catalog is read (an unenrolled caller learns no command name, no help text, no count); enrollment is the door's seat answer of the seat link (card M6), never an argument and never a name a caller says. During development nothing is relaxed in code: our own seats get consent easily (a data line of the owner), not a different code path. Rows (red first): a caller that is not enrolled is refused on the list and on the call with `not-enrolled` and the door is not reached; the refusal says nothing about which commands exist (same text for an existing and a missing command); an enrolled seat without the owner's consent is refused too; no read path exists that skips the gate (the kit lists every public method of the server and gate that returns catalog or record data and calls each with an unenrolled caller); the switched-off bridge still answers `mcp-disabled` and counts the attempt (M8-M10). Also, before the switch is turned on for productive use: (a) a CI row that the resolved features of `rmcp` are exactly `server` and `transport-io` (any network transport is red) and that the capabilities offered are tools only; (b) the server refuses to start unless the actor is an enrolled AI seat, with a row; (c) a record without the owner's consent for that seat answers as unseen, with rows for no consent, expired, revoked, and another seat's consent; (d) the tool list leaks no data (a canary row over names, help and counts); (e) the honest limit stays written: while the AI session runs as the person's OS user, the seat is attribution, not a wall (the wall is the OS-user seat of M6).

- [ ] Onto the core line (an item of fs-core-connector, fs-core-value types) when the outside connections are unparked. Until then no fixes, no pins, no release; the frozen-dependency gate is red by design (plan rule 4).
