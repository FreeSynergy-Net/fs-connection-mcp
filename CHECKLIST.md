# fs-connection-mcp: checklist

What is left to complete this repo. Design: the cut `CUT-mcp-bridge` (accepted by both advisors 21.12.2026).

## Blockers (nothing below is released before these are done)

- [ ] BLOCKER before any write command (MCP-2) and before any listed command may return personal data: AI sessions run under their OWN operating system user, and the door seats them by that user (peer credentials). Until then the bridge is attribution, not a wall (`--as` is self-declared).

## First slice MCP-1 (read only, one real command headless)

- [ ] New repo gate: licence files, CI caller with the Windows check job, MSRV job (rmcp 3.16.0 needs Rust 1.88)
- [ ] Crate implementing `McpEntry` of fs-kernel-starter with the official SDK `rmcp` (stock first); own code only where rmcp lacks something, and say what in the review
- [ ] `tools/list` = the declared commands of the installed modules, filtered in this order, each only removes: kind ceiling `ai_access` (until it exists: an explicit allow list), `human_only`/Audience, the user's `fs.mcp.enabled`, the permit profile of the actor's seat (`seat.ai.reader`, data, read by the DOOR too)
- [ ] `tools/call` through `connect_seat` and `invokeIf` with `Actor::Ai(<actor>)`; the voucher (the person who started the server) is attribution only; a refusal of the door is a tool error with its code, never a protocol error
- [ ] Floor: the entry can only produce AI seats; no `--as` value yields a person seat or the owner; the vault is unreachable by construction; a `secret` field is never shown
- [ ] Ledger row BEFORE every answer (starter ledger file, append-only, private 0600, actor + voucher + command + verdict, argument NAMES only, never values); the call is refused when the append fails; moves to fs-module-log when that exists
- [ ] Kit rows (red first): switch off ends with `mcp-disabled`; no `--as` is exit 2; a people-only command called by name though not listed is refused by the DOOR; a write command is refused for `seat.ai.reader`; no vault command ever listed; the log row names the actor and the voucher; the call is refused when the log write fails; a secret field is dropped
- [ ] Proof: `workflow.list` through the bridge on the installed stock (one real start), then `build.run` / `build.result` of fs-module-build
- [ ] Card: `mcp-disabled` attempts may be counted (a switch-off call is refused today without any row)
- [ ] Card: the rmcp gaps: a `ListToolsResult` constructor, a title hook that takes a text NAME, and the weight of `schemars` and `tokio`
- [ ] M1b: the real door adapter marks every field of basic type `secret` as `Field::secret` (the gate drops those)

## After MCP-1

- [ ] MCP-2: write commands for named seats (`seat.ai.builder`), after the blocker above
- [ ] MCP-3: the ceiling `ai_access` from the kind sheet instead of the allow list
- [ ] MCP-4: workflow steps one by one over the same bridge (the controllers' fallback), then the build pipeline as one workflow
- [ ] Full test and the deep security review before V1 (this is the door to the AI)
