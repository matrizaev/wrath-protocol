# Spec loop

Run `scripts/spec-loop.sh` from any directory inside this Git worktree. Script
finds lowest-numbered regular spec file present in `specs/` but not archived as a
regular file under `specs/implemented/`, then loads matching
`.codex/spec-NNN-implementation-plan.md`. Each implementation and review runs as
a separate non-interactive `pi` process.

```sh
./scripts/spec-loop.sh             # Loop through specs in numeric order
./scripts/spec-loop.sh --spec 013  # Run only SPEC-013, including repair/review passes
./scripts/spec-loop.sh --review --spec 022  # Resume an archived staged patch at checks/review
```

`--spec NNN` runs one selected spec and exits after its successful commit. In
normal mode, the selected spec must be the lowest-numbered unimplemented spec.
Without `--spec`, script continues to next spec after each commit. `--review`
requires `--spec NNN` naming an archived spec and a nonempty
staged patch; all intended changes must be staged, with no unstaged or untracked
files. It runs the focused and full checks, then starts independent review
without another implementation pass. Review findings resume implementation and
repair normally; approval follows the usual guarded commit path.

Requires Bash, Git, GNU Make, Cargo, `cmp`, Node.js, `pi` on `PATH`, and
configured Pi model/provider credentials. Set `PI_BIN` to use another `pi`
executable path. Script runs child Pi processes in JSON mode, prints the actual
provider/model reported by assistant messages (including a differing provider
response model), and preserves final response text for loop markers. JSON-mode
Pi exit status alone is not approval: any assistant `error`, `aborted`, or
`length` stop reason, aborted settlement, missing settlement, or missing model
metadata rejects the invocation and clears response text. Failure is sticky
within that invocation, even if later messages contain approval; restart after
inspection rather than trusting partial/recovered review text. Only the latest
completed `stop` message supplies markers, and publication waits for stream EOF.
A failing pipeline also clears response text. Normal runs allow pre-staged
changes only with `--spec NNN`, and only when no unstaged or untracked files
remain; those staged changes are included in that spec's eventual review and
commit. Without staged changes, normal runs require a clean worktree. `--review`
is the staged-only resume exception described above. No
`PI_MODEL` or `PI_PROVIDER` environment variables are required. Script requires
a selected spec's archived file in review mode and creates logs/prompts outside
the checkout, even when `TMPDIR` points inside it.

## Script regression tests

```sh
node --test scripts/spec-loop.test.cjs
bash -n scripts/spec-loop.sh
```

These Node regressions are opt-in and are not run by `spec-loop.sh`. They replay
JSONL through the actual `run_pi` pipeline with a zero-exit fake Pi, without
credentials or Git writes. Cases cover partial and stale approvals on
error/abort/token truncation, aborted settlement, missing settlement/model,
late failures, repeated messages, empty/tool-call turns, nonzero process exits,
and successful implementation/review markers. These script-specific checks
supplement crate `make check`; they do not invoke commits.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> CheckWorktree
    CheckWorktree --> DiscoverSpec: clean worktree, normal mode
    CheckWorktree --> ResumeReview: --review with staged-only patch
    CheckWorktree --> Stop: dirty worktree / missing dependency / no external temp dir
    ResumeReview --> Stop: spec not archived / unstaged or untracked files / empty patch
    ResumeReview --> Validate: archived selected spec
    DiscoverSpec --> Stop: matching .codex plan missing
    DiscoverSpec --> Implement: lowest unimplemented spec found
    DiscoverSpec --> Done: no unimplemented specs
    Implement --> Stop: Pi failure / malformed result / Git HEAD changed
    Implement --> Stop: evidence or order blocker
    Implement --> Validate: ready for checks
    Validate --> Repair: focused test or make check fails
    Validate --> PrepareReview: checks pass
    PrepareReview --> Stop: no changes to review
    PrepareReview --> Review: stage and snapshot patch
    Review --> Stop: Pi failure / malformed result / reviewer changed Git state
    Review --> Repair: actionable issues
    Repair --> Implement: next pass fixes same spec
    Review --> VerifyArchive: no issues
    VerifyArchive --> Stop: archive missing or root-level copy remains
    VerifyArchive --> Commit: reviewed patch unchanged
    Commit --> Stop: commit failure / worktree remains dirty
    Commit --> Done: selected spec committed
    Commit --> DiscoverSpec: no selection; commit succeeded
    Done --> [*]
    Stop --> [*]
```

Completed specs must be moved into `specs/implemented/`; remove original root
files. Implementation and review prompts require searching for every inbound
link/reference to old root path, repairing targets and relative URLs, then
verifying no stale references remain. Script rejects root-level redirects,
stubs, or duplicates; it does not automatically repair or validate inbound
links.

Implementation agent must end response with exactly
`SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW`. It receives all configured Pi tools and
commands, including shell, MCP, extensions, skills, and prompt templates, to
research and complete the spec. The script keeps the same logical
implementation iteration open until the agent returns `READY_FOR_REVIEW`. If a
Pi invocation returns only a progress summary, the script feeds it back as
continuation context without advancing the iteration or starting checks/review.
The logical iteration completes only after the agent records a per-row review
of both protocol oracles and the native
disassembly, tracing relevant registrations, sender candidates, call chains,
branches, and opcode references. An initial search miss or candidate label is
not grounds to stop. It must keep researching until every row is resolved; the
script does not start another implementation iteration for an unresolved
evidence marker. Iterations after implementation are reserved for automated
check failures and reviewer findings. When bounded review satisfies the
catalog-only criteria in
`specs/CONTRACT.md`, document the row as `reviewed catalog-only /
nonblocking`; universal nonexistence need not be proven. Trace and review any
positive native wire path before dispositioning it away. Unresolved evidence
blocks the affected codec and spec completion, but is not a final row
disposition. The agent must resolve each row to an admitted wire contract or
reviewed catalog-only status. It must not mutate the Git index, history, or
remotes, stage, or commit; the script
owns staging and commit after review. Script runs `cargo test --test spec_NNN`
and `make check`; failed checks feed the next repair pass. Reviewer runs with
the same configured Pi tool/resource defaults and receives the full staged
patch. Its prompt directs it to use commands and resources for read-only review
without editing files or mutating Git/upstream state. Script snapshots Git state
before review and refuses to commit if the reviewer or another process changes
it. No explicit tool allowlist or tool-disable flags are passed to either Pi
process; effective defaults still follow Pi configuration.

Reviewer must end with exactly `SPEC_LOOP_REVIEW=ISSUES` or
`SPEC_LOOP_REVIEW=NO_ISSUES`. Missing or malformed markers fail closed. Findings
feed next implementation pass for same spec. `NO_ISSUES` only advances when
matching spec exists as a regular file in `specs/implemented/`, no root-level
copy remains, and reviewed patch remains unchanged.

Script commits staged changes as `Implement SPEC-NNN`, then discovers next
spec. It refuses to start on a dirty worktree, so commit these script files
before running it. Pi must not commit. Script stops on blockers, missing plans,
failed commands, unclear review state, or no changes to commit; inspect and
resolve remaining worktree changes before restarting. It does not skip blocked
specs or infer wire layouts.
