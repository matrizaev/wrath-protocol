# Test instructions

Applies to `tests/` and its descendants, alongside repository-root instructions.

## Saved fixtures are the byte source of truth

- Reuse applicable saved fixtures under `tests/fixtures/` through `include_str!` or `include_bytes!`. Parse hex fixtures in test helpers.
- Do not duplicate saved fixture bytes as inline arrays, hex strings, or a second expected-byte copy. Comparing two copies adds maintenance burden, not independent wire evidence.
- Decode saved bytes through public production codecs and assert independently specified fields, direction, opcode, and literal expected lengths.
- For encoding checks, independently construct public message values and compare encoded output directly with saved fixture bytes. Do not obtain expected bytes from the encoder or only re-encode decoded values.
- Derive truncation, mutation, and concatenation cases from loaded fixtures where appropriate. Keep mutation offsets and expected errors explicit.
- If a new independent byte case is needed, save it in the owning fixture directory with provenance and expected behavior. Do not duplicate an existing fixture merely for convenience.
- Keep normal tests independent of oracle checkouts, sockets, external services, and native executables.
