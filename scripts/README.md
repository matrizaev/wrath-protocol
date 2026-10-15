# Spec loop

Run `scripts/spec-loop.sh` from any directory inside this Git worktree. Script
finds lowest-numbered regular spec file present in `specs/` but not archived as a
regular file under `specs/implemented/`, then loads matching
`.codex/spec-NNN-implementation-plan.md`. Each implementation and review runs as
a separate non-interactive `pi` process.

```sh
./scripts/spec-loop.sh             # Loop through specs in numeric order
./scripts/spec-loop.sh --spec 013  # Run only SPEC-013, including repair/review passes
```

`--spec NNN` runs one selected spec and exits after its successful commit. To
preserve repository order, selected spec must be the lowest-numbered
unimplemented spec. Without `--spec`, script continues to next spec after each
commit.

Requires Bash, Git, GNU Make, Cargo, `cmp`, `pi` on `PATH`, and configured Pi
model/provider credentials. Set `PI_BIN` to use another `pi` executable path.
When `PI_PROVIDER` and `PI_MODEL` are inherited from Pi's shell tool, script
prints selected provider/model and pins every child Pi run to that model. If
metadata is unavailable (for example, when launched from a user-entered shell
command), script reports that and lets child Pi use its configured default.
Script requires a clean Git worktree at startup and creates logs/prompts outside
the checkout, even when `TMPDIR` points inside it.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> CheckWorktree
    CheckWorktree --> DiscoverSpec: clean Git worktree and dependencies present
    CheckWorktree --> Stop: dirty worktree / missing dependency / no external temp dir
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
`SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW` or
`SPEC_LOOP_IMPLEMENTATION=BLOCKED`. It gets file/search tools, not shell,
MCP, or extensions, so it cannot run Git commands or commit. Script runs
`cargo test --test spec_NNN` and `make check`; failed checks feed next repair
pass. Reviewer gets read-only tools and full staged patch in prompt. Script
stages changes before review, snapshots Git state, and refuses commit if reviewer
or other process changes that state.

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
