# Shared build-12340 wire contract

Applies to every login/world codec and framing change within the target defined by [PLAN.md](PLAN.md). [Architecture](../docs/architecture.md) owns crate structure and implementation boundaries; [oracles](../docs/oracles.md) owns source comparison and evidence procedure. This document owns shared wire-validity and codec-acceptance rules.

## Row admission and nonblocking catalog-only dispositions

- Implement encode and decode for every admitted direction and conditional layout. A bidirectional opcode does not imply identical layouts.
- Successful decoding establishes structural wire validity only. It does not establish identity, authorization, gameplay eligibility, or application policy.
- [COVERAGE.md](COVERAGE.md) is the row inventory. A catalog entry is not proof of native packet behavior.
- An admitted row has typed codecs for each evidenced direction. A reviewed catalog-only row retains metadata and evidence but has no body codec; it does not imply an empty body or absence of traffic. Do not create guessed empty messages, opaque successes, or unsupported typed variants.
- Apply the active-handler empty-body rule and evidence requirements in [oracles.md](../docs/oracles.md); do not infer a body from missing, unsupported, or no-op handlers.
- A provisional catalog-only label records that pinned wowdecomp has no matching operational body path, or only a no-op path, while the contract remains unidentified. Record its revision, path examined, and unresolved question. This label asserts neither absence nor an empty body and does not block independently evidenced codecs.
- Before full-coverage closure, review every provisional row against the required sources and trace concrete native sender/receiver/body leads. Adjudicate discrepancies; retain rows and evidence in COVERAGE.md, exclude them from codec-support counts, and reopen them if new concrete wire evidence appears. No universal-absence proof is required.

## Complete and prefix decoding

- Establish each enclosing body/packet/frame boundary before reading nested lengths. A complete-body decoder consumes exactly its input and rejects trailing bytes unless a field explicitly consumes the remainder.
- Prefix/stream decoders report consumed bytes or remainder and distinguish incomplete input from malformed complete input. They must not read into a following message or consume/decrypt the same header bytes twice.
- Validate selectors, reserved values, and coupled fields before constructing validated messages. Preserve raw offending values in typed errors when useful.
- Do not silently discard unknown values or bits when the wire contract requires preservation or rejection. Flags are bit sets, not mutually exclusive enum variants. Unknown bits selecting an unparseable extension require an unsupported-layout error retaining the bits.
- Preserve numeric IDs and uninterpreted metadata unless an evidenced layout rule requires validation. Do not promote database membership, gameplay rules, or server policy into wire validity.
- Boolean-like values, strings, and floating-point fields are field-specific: preserve raw values where required; distinguish raw bytes, NUL termination, and byte-length prefixes; do not assume universal UTF-8 or normalize text; preserve IEEE-754 bits where allowed.

## Lengths, counts, and resources

- Derive encoded lengths and counts from validated content. Use checked arithmetic and conversions for offsets, products, and narrowing; never trust a declared length or read beyond the enclosing input.
- Check length/count feasibility against remaining bytes before allocating or iterating. Variable-sized elements must remain within their parent boundary; remainder loops must make progress.
- Keep native representational limits separate from caller-selected resource limits. Do not add arbitrary caps that narrow valid build-12340 values.
- Compression must enforce an explicit output limit during expansion, verify declared versus actual output length, and report caller-limit exhaustion distinctly from malformed input. Compression format, stream boundaries, trailing-data policy, and nesting require evidence.

## Errors and state effects

- Keep distinct failures distinct where callers need to recover or diagnose: truncation, trailing bytes, inconsistent lengths, unknown opcode, known-but-unimplemented codec, wrong direction, malformed value, unsupported layout, allocation failure, decompression failure/limit, and authentication failure.
- Errors retain safe context and sources without exposing packet contents, credentials, keys, or proofs.
- Document reader/writer progress and state effects. A returned failure must leave coupled state unchanged or report consumed/written progress and recovery requirements. Do not imply retry safety after irreversible cipher advancement. Follow [architecture.md](../docs/architecture.md) for frame preparation and state ownership.

## Encoding and public codec behavior

- Derive counts and lengths from message content; callers must not be able to provide contradictory count/content or selector/tail combinations.
- Complete packet/body APIs state exactly which bytes their lengths include. Encoded-length observations agree with actual output for every branch.
- Prepare fallible validation, arithmetic, and capacity checks before committing output or irreversible state. Failed encoding must not expose an undocumented partial result.
- Keep protocol structure separate from application interpretation. Conversions to application types belong to caller-owned adapters.

## Acceptance tests

For each admitted message, direction, and conditional layout:

1. Decode an independent literal fixture and verify public fields; encode an independently constructed value and compare against that same literal.
2. Verify exact lengths, opcode/direction, and whether the API covers a body, packet, or frame.
3. Exercise each conditional branch, independent flag combinations, unknown-value/bit preservation or rejection, and relevant zero/maximum boundaries.
4. Test every strict prefix of representative nonempty complete messages, malformed lengths/counts, missing terminators, forbidden trailing data, and unsupported selectors. Classify prefixes that are valid variable-tail/sentinel inputs rather than rejecting them blindly.
5. Add named regressions for corrected oracle behavior. Differential oracle checks and round trips supplement, never replace, independent expected bytes.
6. Add arbitrary-input and structured property tests for decoders, checking successful values and consumed lengths as well as failure behavior. Stateful codecs cover successive operations, failure effects, and recovery.
7. Decoder and compression surfaces need fuzz targets and a reproducible smoke command when infrastructure is available. Report any gap; property tests are not fuzz assurance.

Use [fixture conventions](../tests/fixtures/README.md) for byte provenance and stable cases. Follow [test guidance](../tests/AGENTS.md) for fixture loading and test isolation.
