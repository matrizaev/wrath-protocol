# SPEC-023 independent fixtures

Target: unmodified WoW3.3.5a build12340. [Contracts/source comparison](contracts.md),
[bounded native review](native-review.md), [all188 literal findings](literal-review.tsv).
`bodies.tsv` stores20 hand-constructed complete **body** literals, not packet
headers, source-emitted bytes or captures. Accepted inputs only, no unresolved
corpus. Normal tests require no oracle checkout or client executable.

IDs in table expand with READ/WRITE/LENGTH/PREFIX/TRAIL/UNKNOWN/BOUNDARY suffixes.
`tests/spec_023.rs` separately constructs public messages for WRITE; decoded
messages are not reused as independent encoder expectations. Common `check`
checks every strict prefix, forbidden trailing octet, successful retry after
failures, exact opcode/direction and prepared frame length/body. Source/private
cursor internals are not tested. Prefixes of both SHOW forms all fail (60-byte
zero form is not a prefix of72-byte nonzero form because selector differs).

## Literal matrix and expected observations

| Fixture base | Body bytes | Independently expected fields |
|---|---:|---|
|S023-016E-SC-RAW|4|mount result81223344, no tail|
|S023-016F-SC-RAW|4|dismount result95667788, native Wrath admission|
|S023-0171-CS-EMPTY|0|request has no GUID|
|S023-0172-SC-FULL|8|GUID8877665544332211, full not packed|
|S023-01AA-CS-FULL|8|same full GUID, status query|
|S023-01AB-SC-RAW|9|full GUID, knownFE preserved|
|S023-01AC-CS-FULL|8|same full GUID, available nodes query|
|S023-01AD-CS-SINGLE|16|full GUID, source257,destination01020304|
|S023-01AE-SC-RAW|4|reply81020304, no tail|
|S023-01AF-SC-EMPTY|0|new-path notification contains no node|
|S023-0312-CS-THREE|24|full GUID,count3,[1,257,01020304], no total-cost|
|S023-0312-CS-ZERO|12|full GUID,count0, empty path|
|S023-0375-CS-EMPTY|0|cancel request has no GUID|
|S023-0389-CS-RAW|1|modeFE retained|
|S023-03AC-SC-SPARSE|4|GUID8800000000330011, mask85|
|S023-03AC-SC-ZERO|1|GUID0, mask00|
|S023-03AC-SC-FULL|9|GUID8877665544332211, maskFF|
|S023-0493-CS-FULL|8|same full GUID, enable taxi request|
|S023-01A9-SC-MENU|72|display80000002, full GUID, nearest01020304,14 words|
|S023-01A9-SC-ZERO|60|display0, no GUID/node, same14 words|

Mask words: `[1,80000000,0,0,0,0,0,01020304,0,0,0,0,0,80000001]`.
Each u32 is four LE bytes. Zero form is4+56; menu4+8+4+56. Distant raw bits,
last word bit31 and low bit, high GUID octets and unequal nodes expose ordering,
mask truncation, hidden content policy and source remainder-array defects.

## Additional boundary/unknown/regression observations

- Every reply0..12, mount0..10 and dismount0..3, plus13/257/80000000/FFFFFFFF
  are independently constructed/read/written as four-byte words, never enums
  selecting unknown tails. All256 known/mode octets retain original bits.
- SHOW menu-presence mismatches fail construction retaining raw selector and
  presence; all-zero/all-one masks remain representable. Structured properties
  cover arbitrary14-word masks, selectors and GUIDs.
- Express counts1/4/80000000/FFFFFFFF over a zero-node region return NodeCount
  before allocation/iteration. Count2 with three records rejects trailing bytes;
  every truncation of N3 fails. 3000-node12012-byte body disproves reference10240
  cap. Count maximum and maximum-plus-one follow u32 width; +1 cannot be encoded
  in count field or supplied independently through validated path API. Allocating
  2^32 nodes is not attempted; checked constructor conversion/size arithmetic
  remains manual review, not claimed allocation-limit execution.
- All256 packed presence masks with selected zero octets decode GUID0; every
  prefix fails. `81 00 88` canonically writes `80 88`; input length3 versus
  canonical length2 is intentional. No byte-preserving noncanonical invariant.
- Arbitrary byte vectors exercise all16 production decoders. Structured paths,
  masks, GUID/status inputs exercise successful nested paths and exact length.
  Properties supplement independent literals; they are not fuzz assurance.

Named regressions include `show_nodes_native_zero_branch_still_has_fixed_fourteen_word_mask_regression`,
`result_words_no_selected_tails_and_native_dismountresult_admission_regression`,
`single_hop_and_express_have_distinct_counts_no_old_total_cost`,
`status_and_benchmark_preserve_all_noncanonical_octets`, and
`dismount_packed_guid_zero_full_noncanonical_and_all_masks`.

Five historical command slots remain reviewed catalog-only/nonblocking; no
payload/fixture guessed for them. Catalog tests retain metadata and distinguish
implemented16 slots from five codec-free exclusions. Native EOF and original
server-emitted unknown values are not established. Hosted CI/fuzz infrastructure
remain unavailable; no such gate is described as passing.
