# Changelog

Version = tag.

## Unreleased

- New repo skeleton (workspace, licence files, CI callers pinned to fs-tool-release 75d96558, clippy.toml).
- New crate `fs-connection-mcp` (order M1a, no starter yet): the ports `Catalog`, `Door`, `Switch`, `Allowed` (data file `data/allow-list.toml`, profile `seat.ai.reader`, shipped empty), `Ledger` (+ the deny list of kinds, `data/deny-kinds.toml`); the types `AiActor` (no conversion from anything), `Voucher`, `CommandKey`, `Verdict`; `McpGate` (filters, ledger row first, then the door, secret fields dropped); `RmcpServer` (MCP over stdio with `rmcp` 3.16.0); the local port `Entry` (copy of the starter's `McpEntry`).
- Order M1b part 2: the real AI seat link in this repo: `SocketSeatLink` (connect, `narrow_to_ai`, `page` on the narrowed client only; fails closed with `no-seat`, `ai-off`, `bad-arguments`, `unknown-form`, `forbidden`), `SeatDoor` (marks declared secret fields), `NoSeatLink`, the port `Routes` with the data value object `RouteTable`, `SecretNames`. New dependencies: `fs-rpc` 0.10.0, `fs-kernel-interfaces` 0.7.15 (registry `freesynergy`), `capnp` 0.27.
