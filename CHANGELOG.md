# Changelog

Version = tag.

## Unreleased

- Added: the fold of switched-off attempts is bounded per actor (32 keys) as well as in total, a command that is not in the catalog is folded under ONE key per actor (its row says `unlisted`), and the attempts that had no room are counted in their own field (`LedgerRow::overflow_attempts`), never in the count of the key the row names. Kit rows in `tests/off_fold_rows.rs`.

- Added: the attempts of a switched-off bridge are folded: one ledger row of names per actor and command per ten minutes, the row of the next window carries how many attempts were counted before it (`LedgerRow::folded_attempts`), and the table of keys holds at most 1024 (more are only counted); `McpGate::with_off_fold` takes another window, table size or clock. Kit rows in `tests/off_fold_rows.rs`.

## 0.0.1

Working version, only lightly tested, may change.

- New repo skeleton (workspace, licence files, CI callers pinned to fs-tool-release 75d96558, clippy.toml).
- New crate `fs-connection-mcp` (order M1a, no starter yet): the ports `Catalog`, `Door`, `Switch`, `Allowed` (data file `data/allow-list.toml`, profile `seat.ai.reader`, shipped empty), `Ledger` (+ the deny list of kinds, `data/deny-kinds.toml`); the types `AiActor` (no conversion from anything), `Voucher`, `CommandKey`, `Verdict`; `McpGate` (filters, ledger row first, then the door, secret fields dropped); `RmcpServer` (MCP over stdio with `rmcp` 3.16.0); the local port `Entry` (copy of the starter's `McpEntry`).
- Order M1b part 2: the real AI seat link in this repo: `SocketSeatLink` (connect, `narrow_to_ai`, `page` on the narrowed client only; fails closed with `no-seat`, `ai-off`, `bad-arguments`, `unknown-form`, `forbidden`), `SeatDoor` (marks declared secret fields), `NoSeatLink`, the port `Routes` with the data value object `RouteTable`, `SecretNames`. New dependencies: `fs-rpc` 0.14.4, `fs-kernel-interfaces` 0.8.5 (registry `freesynergy`), `capnp` 0.27.
- Added: the shipped allow list `data/allow-list.toml` offers `workflow.list` (never `form.read`, `workflow.run` or a vault command; kit rows in `tests/floor.rs`: negative asserts plus an allow-only check that the file equals the reviewed set).
- Changed: the seat link builds on `fs-rpc` 0.14.4 and `fs-kernel-interfaces` 0.8.5 (dev: `fs-types` 0.2.1).
