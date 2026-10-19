# Source module layout

Applies to production Rust files under `src/`, alongside repository-root
instructions.

## Message type names

Follow [the architecture naming rule](../docs/architecture.md#message-type-names):
complete client-to-server payloads use `Cmsg`; complete server-to-client
payloads use `Smsg`; one payload type shared by same-layout C→S and S→C forms
uses `Msg`. Shared-opcode forms with different layouts get separate `Cmsg` and
`Smsg` types. Choose prefix from actual wire direction/layout, not native
`MSG_*` spelling. Apply rule to login and world. Nested records, shared wire
types, field bundles, and helpers are not messages; name them semantically
without these prefixes. Preserve native packet name, direction(s), and opcode in
message rustdoc. No protocol-family or legacy-API exceptions.

## Cohesive module families

- Keep modules inside fixed root families from `docs/architecture.md`.
  A directory module's `mod.rs` is owning source for its cohesive family and
  public facade.
- Put implementation directly in family `mod.rs` for one protocol message or
  tightly coupled variants that share wire representation and codec flow.
  Do not add one-child opcode-named modules that only forward public exports.
- Add child modules only for a real cohesive subarea: independent codecs,
  substantial shared wire structures, or a focused error module. Split for
  cohesion and file size, not to make a facade around a single implementation.
- Name child codec modules with concise, family-relative semantic names. Do not
  repeat native opcode prefixes (`CMD_`, `CMSG_`, `SMSG_`, `MSG_`) or the owning
  family name in module paths. Use `client.rs` / `server.rs` only when those
  roles are unique; add only the shortest qualifier needed to distinguish
  siblings. Put exact native packet name, direction and opcode in module-level
  `//!` docs instead. `cargo test --test architecture` checks that child
  modules omit native opcode prefixes and repeated owning-family names.
  For example, `logon_proof/client.rs` documents
  `CMD_AUTH_LOGON_PROOF_Client` (C→S, opcode `0x01`). Feature plans may specify
  intended ownership and APIs, but their proposed filenames do not override this
  naming rule. If a plan repeats a native prefix or owning family in a path,
  translate it to a concise semantic module and update the plan's file list.
  For example, under `login::messages::reconnect`, use
  `reconnect::challenge_server`, not
  `reconnect::cmd_auth_reconnect_challenge_server`; retain the full native name
  in that module's `//! Wire message:` documentation.
- Keep family-owned errors at `<family>/error/mod.rs`; keep cross-family byte
  engine errors in `codec`. Re-export intended public types from owning family
  root; keep implementation details private.
- Use semantic family names that distinguish direction and message purpose.
  For example, `login::messages::challenge_request` owns client-to-server
  logon/reconnect requests, while
  `login::messages::logon_challenge_reply` owns server-to-client logon replies.
  Opcode equality does not make their wire layouts interchangeable.
- A tightly coupled family may contain more than one packet variant directly
  in its `mod.rs`. If independent codecs later accumulate, introduce explicit
  child modules then; do not pre-create speculative extension points.

## Payload field visibility

Keep flat wire-record fields public when every combination of independent raw
scalars and fixed-size arrays is valid. Use struct literals; do not add trivial
constructors or field getters. Keep fields private and validate through
constructors/accessors only when needed to enforce coupled wire invariants, such
as selector/tail agreement or count/content bounds. Reuse validated field types
(e.g. `WireCString`) instead of hiding unrelated record fields. Apply this rule
to login and world payloads; audit existing messages repo-wide rather than
assuming current encapsulation is intentional.

Follow root rules for one-file-per-module layout, import/module/definition order,
checked codecs, public documentation, and the 1,500-line production file target.
Never use `#[path]` or duplicate generic byte engines to force this layout.
