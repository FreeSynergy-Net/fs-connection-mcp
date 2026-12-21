# fs-connection-mcp

The MCP bridge for module commands: an adapter that implements the `McpEntry` of the FreeSynergy starter, so `fs-starter mcp --as <actor>` serves the Model Context Protocol over stdio. The tools are the declared commands of the installed modules. Every call goes through the shared door (the same road a gesture takes), which checks rights, rules, human-only commands and the kind ceiling `ai_access` again; this bridge adds no rights of its own and is never trusted by the door.

Honest limit: `--as <actor>` is self-declared and an AI session that runs as the person's own operating system user could open its own link to the door. In the first version the bridge is attribution plus a well-behaved path, not a wall against the AI itself (see the blocker in `CHECKLIST.md`).

The allow list and the denied kinds are never read from a path. They are shipped inside the package (`data/*.toml`, built in) or handed in by the host through `HostProvided`; the vault is denied in code whatever any data says, and data can only add kinds. The reason is plain: on the same operating system user an AI could edit any user-writable file, so a list in such a file would be no protection. For the same reason this stays attribution plus a good path, not a wall against the AI itself.

Off by default: it only answers while the human-only setting `fs.mcp.enabled` is on. The vault and every kind marked no-AI are never reachable. The MCP protocol itself comes from the official Rust SDK `rmcp` (Apache-2.0), unchanged.

The real AI seat link (`SocketSeatLink`, order M1b) lives here, in the bridge's own workspace: per call it connects to the socket of the module that answers the command, narrows the connection to the AI (`narrow_to_ai(<actor name>)` of fs-rpc 0.10.0), and reads one page through the NARROWED client only (never a person client, no fallback). The AI seat is read-only; its page is cleared only by the read word of the form's kind listed in the standing profile `seat.ai.reader` (for example `workflow.list`), never by `form.read`. The `SeatDoor` marks every field a module declared `secret`, so the gate drops it; `NoSeatLink` stays as the Null Object.

Honest limit of the seat link: a process of the same operating system user can skip the narrowing and connect as the person. The narrowing is attribution, not a boundary. The V1 gate is operating-system user separation: the bridge runs as its own OS user.

Design: the cut `CUT-mcp-bridge` of the FreeSynergy planning notes. This repository is built with AI assistance (Claude), reviewed by the FreeSynergy sessions.

License: MIT OR Apache-2.0.
