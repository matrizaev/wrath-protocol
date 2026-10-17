#!/usr/bin/env bash
set -Eeuo pipefail

export LC_ALL=C

SCRIPT_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
REPO_ROOT=$(cd -- "$SCRIPT_DIR/.." && pwd -P)
PI_BIN=${PI_BIN:-pi}
requested_spec=''
review_mode=false

usage() {
    printf 'Usage: %s [--spec NNN] [--review]\n' "${0##*/}"
    printf 'Run all active specs, or stop after one selected active spec.\n'
    printf 'With --review, resume a staged implementation at checks and independent review.\n'
}

while (($# > 0)); do
    case "$1" in
        --spec)
            if (($# < 2)) || [[ "$2" == --* ]]; then
                printf 'Option --spec requires three-digit spec number.\n' >&2
                usage >&2
                exit 2
            fi
            requested_spec=$2
            shift 2
            ;;
        --review)
            review_mode=true
            shift
            ;;
        --help|-h)
            usage
            exit 0
            ;;
        *)
            printf 'Unknown option: %s\n' "$1" >&2
            usage >&2
            exit 2
            ;;
    esac
done

if [[ -n "$requested_spec" && ! "$requested_spec" =~ ^[0-9]{3}$ ]]; then
    printf 'Invalid spec number: %s (expected three digits, e.g. 013).\n' "$requested_spec" >&2
    usage >&2
    exit 2
fi
if [[ "$review_mode" == true && -z "$requested_spec" ]]; then
    printf 'Option --review requires --spec NNN.\n' >&2
    usage >&2
    exit 2
fi

cd -- "$REPO_ROOT"

for command_name in "$PI_BIN" git make cargo cmp node; do
    if ! command -v "$command_name" >/dev/null 2>&1; then
        printf 'Required command not found: %s\n' "$command_name" >&2
        exit 127
    fi
done

if ! git rev-parse --show-toplevel >/dev/null 2>&1; then
    printf 'Run script inside a Git worktree.\n' >&2
    exit 2
fi

initial_status=$(git status --porcelain=v1 --untracked-files=all)
if [[ "$review_mode" == true ]]; then
    unstaged_status=$(git diff --name-only)
    untracked_status=$(git ls-files --others --exclude-standard)
    if [[ -n "$unstaged_status" || -n "$untracked_status" ]]; then
        printf 'Refusing review resume: stage all intended changes and leave no unstaged or untracked files.\n%s\n%s\n' \
            "$unstaged_status" "$untracked_status" >&2
        exit 2
    fi
    if git diff --cached --quiet HEAD; then
        printf 'Refusing review resume: no staged changes to review.\n' >&2
        exit 2
    fi
else
    if [[ -n "$initial_status" ]]; then
        unstaged_status=$(git diff --name-only)
        untracked_status=$(git ls-files --others --exclude-standard)
        if [[ -n "$unstaged_status" || -n "$untracked_status" ]]; then
            printf 'Refusing to start: stage intended changes and leave no unstaged or untracked files.\n%s\n%s\n' \
                "$unstaged_status" "$untracked_status" >&2
            exit 2
        fi
        if [[ -z "$requested_spec" ]]; then
            printf 'Refusing to start with staged changes unless --spec NNN selects their commit scope.\n' >&2
            exit 2
        fi
        printf 'Starting SPEC-%s with pre-staged changes; they will be included in its guarded review and commit.\n' \
            "$requested_spec"
    fi
fi

make_temp_dir() {
    local base candidate
    for base in "${TMPDIR:-}" /var/tmp /tmp; do
        [[ -n "$base" && -d "$base" ]] || continue
        if ! candidate=$(mktemp -d "$base/wrath-spec-loop.XXXXXX" 2>/dev/null); then
            continue
        fi
        candidate=$(cd -- "$candidate" && pwd -P)
        if [[ "$REPO_ROOT" == / || "$candidate" == "$REPO_ROOT" || "$candidate" == "$REPO_ROOT/"* ]]; then
            rm -rf -- "$candidate"
            continue
        fi
        printf '%s\n' "$candidate"
        return 0
    done
    printf 'Could not create temporary directory outside repository.\n' >&2
    return 1
}

temp_dir=$(make_temp_dir)
cleanup() {
    rm -rf -- "$temp_dir"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

review_resume_status=$initial_status
review_resume_head=$(git rev-parse HEAD)
review_resume_patch="$temp_dir/review-resume-start.patch"
if [[ "$review_mode" == true ]]; then
    git diff --no-ext-diff --no-color --binary HEAD -- >"$review_resume_patch"
fi

is_archived() {
    local spec_id=$1
    local archive
    local -a archives
    shopt -s nullglob
    archives=("specs/implemented/SPEC-${spec_id}-"*.md)
    for archive in "${archives[@]}"; do
        if [[ -f "$archive" ]]; then
            return 0
        fi
    done
    return 1
}

find_spec_path() {
    local spec_id=$1
    local spec
    local -a specs
    shopt -s nullglob
    specs=("specs/implemented/SPEC-${spec_id}-"*.md)
    for spec in "${specs[@]}"; do
        if [[ -f "$spec" ]]; then
            printf '%s\n' "$spec"
            return 0
        fi
    done
    specs=("specs/SPEC-${spec_id}-"*.md)
    for spec in "${specs[@]}"; do
        if [[ -f "$spec" ]]; then
            printf '%s\n' "$spec"
            return 0
        fi
    done
    return 1
}

find_root_spec_path() {
    local spec_id=$1
    local spec
    local -a specs
    shopt -s nullglob
    specs=("specs/SPEC-${spec_id}-"*.md)
    for spec in "${specs[@]}"; do
        if [[ -f "$spec" ]]; then
            printf '%s\n' "$spec"
            return 0
        fi
    done
    return 1
}

next_active_spec() {
    local spec spec_id
    local -a specs
    shopt -s nullglob
    specs=(specs/SPEC-[0-9][0-9][0-9]-*.md)
    for spec in "${specs[@]}"; do
        [[ -f "$spec" ]] || continue
        spec_id=${spec#specs/SPEC-}
        spec_id=${spec_id%%-*}
        if is_archived "$spec_id"; then
            continue
        fi
        printf '%s\n' "$spec"
        return 0
    done
    return 1
}

last_nonempty_line() {
    awk 'NF { sub(/\r$/, ""); line = $0 } END { print line }' "$1"
}

run_pi() {
    local output_file=$1
    local prompt_file=$2
    local response_file="${output_file}.response"
    shift 2
    : >"$output_file"
    : >"$response_file"
    if ! "$PI_BIN" "$@" --mode json -p "@$prompt_file" 2>&1 \
        | tee "${output_file}.jsonl" \
        | node -e '
const fs = require("node:fs");
const logPath = process.argv[1];
const responsePath = process.argv[2];
const LF = String.fromCharCode(10);
const CR = String.fromCharCode(13);
let pending = "";
let lastAssistantText = "";
let lastAssistantError = "";
let lastSelectedModel = "";
let lastResponseModel = "";
let settled = false;

function failResponse(reason) {
    lastAssistantText = "";
    if (!lastAssistantError) lastAssistantError = reason;
}

function logLine(text) {
  fs.appendFileSync(logPath, `${text}${LF}`);
  process.stdout.write(`${text}${LF}`);
}

function reportModel(message) {
  if (typeof message.provider !== "string" || typeof message.model !== "string") return;
  const selected = `${message.provider}/${message.model}`;
  if (selected !== lastSelectedModel) {
    logLine(`Pi model: ${selected}`);
    lastSelectedModel = selected;
  }
  if (typeof message.responseModel === "string" && message.responseModel !== message.model) {
    const actual = `${message.provider}/${message.responseModel}`;
    if (actual !== lastResponseModel) {
      logLine(`Pi provider response model: ${actual}`);
      lastResponseModel = actual;
    }
  }
}

function captureAssistantText(message) {
    if (message?.role !== "assistant") return;
    if (["error", "aborted", "length"].includes(message.stopReason)) {
        failResponse(`stopReason=${message.stopReason}: ${message.errorMessage || "Pi assistant response did not complete."}`);
        return;
    }
    // Never reuse approval from an earlier turn or accept text from a tool-call turn.
    lastAssistantText = "";
    if (lastAssistantError || message.stopReason !== "stop" || !Array.isArray(message.content)) return;
    const text = message.content
        .filter((block) => block.type === "text" && typeof block.text === "string")
        .map((block) => block.text)
        .join("");
    if (text) {
        lastAssistantText = text;
    }
}

function finalizeResponse() {
    if (lastAssistantError) {
        const diagnostic = `Pi assistant response failed: ${lastAssistantError}`;
        fs.writeFileSync(responsePath, "");
        fs.appendFileSync(logPath, `${diagnostic}${LF}`);
        process.stderr.write(`${diagnostic}${LF}`);
        process.exitCode = 1;
        return;
    }
    fs.writeFileSync(responsePath, lastAssistantText);
    if (lastAssistantText) {
        process.stdout.write(lastAssistantText);
        fs.appendFileSync(logPath, lastAssistantText);
        if (!lastAssistantText.endsWith(LF)) {
            process.stdout.write(LF);
            fs.appendFileSync(logPath, LF);
        }
    }
}

function handleLine(line) {
  if (!line) return;
  let event;
  try {
    event = JSON.parse(line);
  } catch {
        fs.appendFileSync(logPath, `Ignored unparseable Pi output (${Buffer.byteLength(line)} bytes).${LF}`);
    return;
  }
  if ((event.type === "message_start" || event.type === "message_end") && event.message?.role === "assistant") {
    reportModel(event.message);
  }
  if (event.type === "message_end" && event.message?.role === "assistant") {
        captureAssistantText(event.message);
    }
    if (event.type === "agent_end" && Array.isArray(event.messages)) {
        for (const message of event.messages) captureAssistantText(message);
  }
  if (event.type === "agent_settled") {
    if (event.aborted === true) failResponse("Pi agent settlement was aborted.");
    settled = true;
  }
}

process.stdin.setEncoding("utf8");
process.stdin.on("data", (chunk) => {
  pending += chunk;
  let newline;
  while ((newline = pending.indexOf(LF)) !== -1) {
    let line = pending.slice(0, newline);
    if (line.endsWith(CR)) line = line.slice(0, -1);
    handleLine(line);
    pending = pending.slice(newline + 1);
  }
});
process.stdin.on("end", () => {
  if (pending) {
    let line = pending;
    if (line.endsWith(CR)) line = line.slice(0, -1);
    handleLine(line);
  }
  if (!settled) failResponse("Pi JSON stream ended before agent_settled.");
  if (!lastSelectedModel) failResponse("Pi JSON stream did not report an assistant model.");
  finalizeResponse();
});
' "$output_file" "$response_file"; then
        : >"$response_file"
        printf 'pi failed; stopping without committing.\n' >&2
        return 1
    fi
}

make_implementation_prompt() {
    local prompt_file=$1
    local spec_id=$2
    local spec_file=$3
    local plan_file=$4
    local iteration=$5
    local previous_feedback=${6:-}

    if (( iteration == 1 )) && [[ -z "$previous_feedback" ]]; then
        cat >"$prompt_file" <<EOF
Implement the currently active repository spec end-to-end.

Active spec: SPEC-${spec_id}
Spec: ${spec_file}
Implementation plan: ${plan_file}

Read and follow AGENTS.md, specs/README.md, the active spec, its .codex plan,
.codex/IMPLEMENTATION-CONTRACT.md, .codex/EVIDENCE-BLOCKERS.md,
docs/architecture.md, docs/bootstrap.md, docs/oracles.md, and
specs/KNOWN-ORACLE-BUGS.md as applicable. Your primary job is to complete this
spec, not to stop at candidate labels or an initial blocker. An unresolved
candidate is a provisional research state, not a final result: do not implement
its codec or classify it catalog-only until its evidence is resolved. Continue
research until every row has a supported wire contract to implement or meets
the bounded catalog-only criteria. For every opcode row, direction, and
applicable branch in the active spec:
- Inspect the matching wow_messages and AzerothCore declarations, codecs,
    tests, readers/writers, and all relevant shared helpers at the pinned
    revisions. Compare exact field order, widths, selectors, and branch behavior.
- Read .upstream/native-12340/README.md and its manifest. Run the native evidence
    extractor for every opcode/name. Inspect the handler map, function-name and
    focused immediate indexes, send-call index, and every matching entry in the
    exhaustive opcode-literal cross-reference.
- Search the complete .text disassembly for each registration, sender candidate,
    and opcode reference. Trace every relevant function and call target through
    nested readers/writers, branches, loops, cursor/boundary changes, and return
    paths. An index miss or missing handler excerpt is a lead to investigate, not
    a reason to stop. Review every plausible literal hit and document unrelated
    hits with the reason they are unrelated.
- Record actual revisions, exact paths/functions and instruction ranges,
    cross-source findings, each row's disposition, fixture IDs, and remaining
    uncertainty in the active spec and coverage status. For catalog-only rows,
    exhaust the research and apply only a disposition permitted by
    specs/CONTRACT.md; neither a candidate label nor missing handlers proves
    presence or absence. When bounded review satisfies the catalog-only
    disposition criteria in specs/CONTRACT.md, mark the row
    \`reviewed catalog-only / nonblocking\`, retain its metadata/evidence, and
    exclude it from codec implementation; universal nonexistence need not be
    proved. A positive native sender, receiver, or body reader/writer must be
    traced and its contract reviewed before choosing a disposition.

Use all configured Pi tools and commands, including MCP, extensions, skills,
and prompt templates, to do this research and complete implementation. Follow
docs/oracles.md and specs/KNOWN-ORACLE-BUGS.md. Never return terminal BLOCKED
for protocol evidence. A missing oracle sender/codec, candidate label, search
miss, or trace still underway calls for more research, not a final result.
Finish the checklist and pursue every available source. If the bounded
catalog-only criteria are met, document the row as nonblocking. If material
evidence remains unresolved, do not stop this invocation or return an interim
status. Continue researching, tracing, and comparing sources until every row is
resolved to a supported wire contract or a reviewed catalog-only disposition.
Do not guess or implement a codec without resolving its wire contract.
Implement only this active spec;
do not implement later specs or weaken checks. Do not use Git commands that
mutate the repository worktree, index, history, or remotes; read-only Git
inspection is allowed. Do not modify upstream checkouts. The script owns staging
and commit after independent review. Use appropriate tools for code and
documentation changes and shell commands for the required spec archive move.
The script runs the required quality gate after this pass.

Complete implementation and required documentation/status updates. Archive a
completed spec by moving its file into specs/implemented/ and deleting its old
root-level path. Before deleting it, search repository for every inbound link or
reference to old root-level path and update targets to archived path, fixing
relative URLs. Search again afterward; no inbound link may still target deleted
path. Never leave a redirect, stub, or duplicate at old path.

If implementation is complete and ready for automated checks and independent
review, finish with this exact final line:
SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW
EOF
    else
        cat >"$prompt_file" <<EOF
Continue from the previous response for SPEC-${spec_id}. That response is
progress context, not completion: resolve its evidence gaps and finish the
remaining implementation instead of merely restating status. Also address any
review findings or automated check failures included in the feedback.

Active spec: SPEC-${spec_id}
Spec: ${spec_file}
Implementation plan: ${plan_file}

Read and follow AGENTS.md, specs/README.md, the active spec, its .codex plan,
.codex/IMPLEMENTATION-CONTRACT.md, .codex/EVIDENCE-BLOCKERS.md,
docs/architecture.md, docs/bootstrap.md, docs/oracles.md, and
specs/KNOWN-ORACLE-BUGS.md as applicable. Your primary job is to finish the
active spec, not stop at candidate labels or an initial blocker. An unresolved
candidate is a provisional research state, not a final result: do not implement
its codec or classify it catalog-only until its evidence is resolved. Continue
research until every row has a supported wire contract to implement or meets
the bounded catalog-only criteria. For every opcode row, direction, and
applicable branch in the active spec:
- Inspect the matching wow_messages and AzerothCore declarations, codecs,
    tests, readers/writers, and all relevant shared helpers at the pinned
    revisions. Compare exact field order, widths, selectors, and branch behavior.
- Read .upstream/native-12340/README.md and its manifest. Run the native evidence
    extractor for every opcode/name. Inspect the handler map, function-name and
    focused immediate indexes, send-call index, and every matching entry in the
    exhaustive opcode-literal cross-reference.
- Search the complete .text disassembly for each registration, sender candidate,
    and opcode reference. Trace every relevant function and call target through
    nested readers/writers, branches, loops, cursor/boundary changes, and return
    paths. An index miss or missing handler excerpt is a lead to investigate, not
    a reason to stop. Review every plausible literal hit and document unrelated
    hits with the reason they are unrelated.
- Record actual revisions, exact paths/functions and instruction ranges,
    cross-source findings, each row's disposition, fixture IDs, and remaining
    uncertainty in the active spec and coverage status. For catalog-only rows,
    exhaust the research and apply only a disposition permitted by
    specs/CONTRACT.md; neither a candidate label nor missing handlers proves
    presence or absence. When bounded review satisfies the catalog-only
    disposition criteria in specs/CONTRACT.md, mark the row
    \`reviewed catalog-only / nonblocking\`, retain its metadata/evidence, and
    exclude it from codec implementation; universal nonexistence need not be
    proved. A positive native sender, receiver, or body reader/writer must be
    traced and its contract reviewed before choosing a disposition.

Use all configured Pi tools and commands, including MCP, extensions, skills,
and prompt templates, to do this research and complete implementation. Follow
docs/oracles.md and specs/KNOWN-ORACLE-BUGS.md. Never return terminal BLOCKED
for protocol evidence. A missing oracle sender/codec, candidate label, search
miss, or trace still underway calls for more research, not a final result.
Finish the checklist and pursue every available source. If the bounded
catalog-only criteria are met, document the row as nonblocking. If material
evidence remains unresolved, do not stop this invocation or return an interim
status. Continue researching, tracing, and comparing sources until every row is
resolved to a supported wire contract or a reviewed catalog-only disposition.
Do not guess or implement a codec without resolving its wire contract.
Address every finding below. Do
not expand scope or weaken checks. Do not use Git commands that mutate the
repository worktree, index, history, or remotes; read-only Git inspection is
allowed. Do not modify upstream checkouts. The script owns staging and commit
after independent review. Use appropriate tools for code and documentation
changes and shell commands for the required spec archive move. The script runs
the required quality gate after this pass.

Otherwise, after fixing findings and completing the active spec, archive it by
moving its file into specs/implemented/ and deleting its old root-level path.
Search repository for every inbound link or reference to old root-level path;
update targets to archived path and fix relative URLs, then verify no stale
references remain. Never leave a redirect, stub, or duplicate there. Finish with
this exact final line:
SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW

Previous-pass feedback:
EOF
        printf '\n--- Previous response or repair feedback ---\n' >>"$prompt_file"
        cat -- "$previous_feedback" >>"$prompt_file"
    fi
}

make_review_prompt() {
    local prompt_file=$1
    local spec_id=$2
    local spec_file=$3
    local plan_file=$4
    local changed_files=$5
    local diff_stat=$6
    local check_result=$7
    local patch_file=$8

    cat >"$prompt_file" <<EOF
Independently review current implementation of SPEC-${spec_id} for actionable
correctness, safety, scope, test, documentation, and project-policy issues.

Spec: ${spec_file}
Implementation plan: ${plan_file}
Changed paths (staged before review):
${changed_files}

Staged diff summary:
${diff_stat}
Automated checks: ${check_result}

Review complete patch below, plus changed files and relevant surrounding
code/spec/plan. Apply AGENTS.md, specs/README.md,
.codex/IMPLEMENTATION-CONTRACT.md, docs/architecture.md, docs/bootstrap.md,
docs/oracles.md, and specs/KNOWN-ORACLE-BUGS.md as applicable. Use configured
Pi tools and commands, including MCP, extensions, skills, and prompt templates,
for independent inspection, source research, and read-only validation. Do not
edit files, alter the Git index/history/remotes, stage, commit, or modify
upstream checkouts. Do not treat implementer claims as proof. For an archive
transition, search the repository for inbound links/references to the former
root-level spec path; verify all targets now use the archived path and relative
URLs resolve. Report stale references as actionable issues. Report concrete
issues with file paths and reasons. Ignore style preferences unless they violate
project rules.

If any actionable issue, incomplete acceptance gate, or material uncertainty
remains, report findings and finish with this exact final line:
SPEC_LOOP_REVIEW=ISSUES

Only if implementation has no actionable issues, required acceptance work is
complete, SPEC-${spec_id} is archived, no root-level copy or redirect remains,
and all inbound links/references target archived path with valid relative URLs,
finish with this exact final line:
SPEC_LOOP_REVIEW=NO_ISSUES

--- Full staged patch (git diff HEAD) ---
EOF
    cat -- "$patch_file" >>"$prompt_file"
}

while true; do
    if [[ "$review_mode" == true ]]; then
        if ! is_archived "$requested_spec"; then
            printf 'Cannot start review: SPEC-%s is not archived.\n' "$requested_spec" >&2
            exit 2
        fi
        active_spec=$(find_spec_path "$requested_spec") || {
            printf 'Cannot find archived spec file for SPEC-%s.\n' "$requested_spec" >&2
            exit 2
        }
    elif ! active_spec=$(next_active_spec); then
        if [[ -n "$requested_spec" ]]; then
            printf 'Requested SPEC-%s is not an unimplemented spec.\n' "$requested_spec" >&2
            exit 2
        fi
        printf 'No unimplemented specs remain.\n'
        exit 0
    fi

    if [[ "$review_mode" == true ]]; then
        spec_id=$requested_spec
    else
        spec_id=${active_spec#specs/SPEC-}
        spec_id=${spec_id%%-*}
    fi
    if [[ -n "$requested_spec" && "$requested_spec" != "$spec_id" ]]; then
        printf 'Requested SPEC-%s is not next in numeric order; active spec is SPEC-%s.\n' "$requested_spec" "$spec_id" >&2
        exit 2
    fi
    plan_file=".codex/spec-${spec_id}-implementation-plan.md"
    if [[ ! -f "$plan_file" ]]; then
        printf 'Missing implementation plan for SPEC-%s: %s\n' "$spec_id" "$plan_file" >&2
        exit 2
    fi

    printf '\n=== Active spec: SPEC-%s ===\nSpec file: %s\nPlan file: %s\n' \
        "$spec_id" "$active_spec" "$plan_file"
    iteration=1
    implementation_attempt=1
    previous_feedback=''
    resume_at_review=$review_mode
    review_resume=$review_mode

    while true; do
        spec_file=$(find_spec_path "$spec_id") || {
            printf 'Cannot find spec file for SPEC-%s.\n' "$spec_id" >&2
            exit 2
        }
        if [[ "$resume_at_review" == true ]]; then
            printf '\n--- Resuming SPEC-%s at checks and independent review ---\n' "$spec_id"
            resume_at_review=false
        else
            implementation_prompt="$temp_dir/implement-${spec_id}-${iteration}-${implementation_attempt}.md"
            implementation_log="$temp_dir/implement-${spec_id}-${iteration}-${implementation_attempt}.log"
            make_implementation_prompt "$implementation_prompt" "$spec_id" "$spec_file" "$plan_file" "$iteration" "$previous_feedback"

            head_before_implementation=$(git rev-parse HEAD)
            if (( implementation_attempt == 1 )); then
                printf '\n--- Implementation pass %s ---\n' "$iteration"
            else
                printf '\n--- Implementation pass %s continuation %s ---\n' "$iteration" "$implementation_attempt"
            fi
            run_pi "$implementation_log" "$implementation_prompt"
            head_after_implementation=$(git rev-parse HEAD)
            if [[ "$head_before_implementation" != "$head_after_implementation" ]]; then
                printf 'Implementation process changed Git HEAD; stopping before review.\n' >&2
                exit 2
            fi

            implementation_result=$(last_nonempty_line "${implementation_log}.response")
            case "$implementation_result" in
                SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW)
                    ;;
                *)
                    printf 'Implementation pass %s is incomplete; continuing with its response.\n' "$iteration" >&2
                    previous_feedback="${implementation_log}.response"
                    implementation_attempt=$((implementation_attempt + 1))
                    continue
                    ;;
            esac
        fi
        if ! is_archived "$spec_id"; then
            printf 'SPEC-%s is ready for review but is not archived; move its file into specs/implemented/.\n' "$spec_id" >&2
            exit 2
        fi
        if root_spec=$(find_root_spec_path "$spec_id"); then
            printf 'SPEC-%s archive left root-level file %s; remove it instead of leaving a redirect or stub.\n' "$spec_id" "$root_spec" >&2
            exit 2
        fi
        spec_file=$(find_spec_path "$spec_id") || {
            printf 'Cannot find archived spec file for SPEC-%s after implementation.\n' "$spec_id" >&2
            exit 2
        }

        check_log="$temp_dir/check-${spec_id}-${iteration}.log"
        check_feedback="$temp_dir/check-feedback-${spec_id}-${iteration}.log"
        printf '\n--- Focused test and full quality gate ---\n'
        if { cargo test --test "spec_${spec_id}" && make check; } 2>&1 | tee "$check_log"; then
            check_result='passed: focused test and make check'
        else
            {
                printf 'Automated checks failed. Fix failures before review.\n\n'
                cat -- "$check_log"
            } >"$check_feedback"
            previous_feedback=$check_feedback
            iteration=$((iteration + 1))
            implementation_attempt=1
            review_resume=false
            continue
        fi

        if [[ "$review_resume" == true ]]; then
            status_after_checks=$(git status --porcelain=v1 --untracked-files=all)
            head_after_checks=$(git rev-parse HEAD)
            git diff --no-ext-diff --no-color --binary HEAD -- >"$temp_dir/review-resume-after-checks.patch"
            if [[ "$head_after_checks" != "$review_resume_head" || "$status_after_checks" != "$review_resume_status" ]] || ! cmp -s "$review_resume_patch" "$temp_dir/review-resume-after-checks.patch"; then
                printf 'Review-resume input changed during checks; refusing to stage or review.\n' >&2
                exit 2
            fi
            review_resume=false
        fi

        git add --all
        if git diff --cached --quiet HEAD; then
            printf 'No changes to review or commit for SPEC-%s; stopping.\n' "$spec_id" >&2
            exit 2
        fi

        review_prompt="$temp_dir/review-${spec_id}-${iteration}.md"
        review_log="$temp_dir/review-${spec_id}-${iteration}.log"
        review_patch="$temp_dir/review-${spec_id}-${iteration}.patch"
        status_before_review=$(git status --porcelain=v1 --untracked-files=all)
        changed_files=$(git status --short)
        diff_stat=$(git diff --stat HEAD)
        git diff --no-ext-diff --no-color --binary HEAD -- >"$review_patch"
        make_review_prompt "$review_prompt" "$spec_id" "$spec_file" "$plan_file" "$changed_files" "$diff_stat" "$check_result" "$review_patch"

        head_before_review=$(git rev-parse HEAD)
        printf '\n--- Independent review pass %s (read-only) ---\n' "$iteration"
        run_pi "$review_log" "$review_prompt"
        head_after_review=$(git rev-parse HEAD)
        status_after_review=$(git status --porcelain=v1 --untracked-files=all)
        git diff --no-ext-diff --no-color --binary HEAD -- >"$temp_dir/post-review.patch"
        if [[ "$head_before_review" != "$head_after_review" || "$status_before_review" != "$status_after_review" ]] || ! cmp -s "$review_patch" "$temp_dir/post-review.patch"; then
            printf 'Reviewer changed Git state despite read-only configuration; stopping.\n' >&2
            exit 2
        fi

        review_result=$(last_nonempty_line "${review_log}.response")
        case "$review_result" in
            SPEC_LOOP_REVIEW=ISSUES)
                previous_feedback=$review_log
                iteration=$((iteration + 1))
                implementation_attempt=1
                ;;
            SPEC_LOOP_REVIEW=NO_ISSUES)
                if ! is_archived "$spec_id"; then
                    printf 'Reviewer approved SPEC-%s, but spec is not archived; refusing commit.\n' "$spec_id" >&2
                    exit 2
                fi
                head_before_commit=$(git rev-parse HEAD)
                status_before_commit=$(git status --porcelain=v1 --untracked-files=all)
                git diff --no-ext-diff --no-color --binary HEAD -- >"$temp_dir/pre-commit.patch"
                if [[ "$head_before_commit" != "$head_after_review" || "$status_before_commit" != "$status_after_review" ]] || ! cmp -s "$review_patch" "$temp_dir/pre-commit.patch"; then
                    printf 'Reviewed Git state changed before commit; refusing commit.\n' >&2
                    exit 2
                fi
                if git diff --cached --quiet HEAD; then
                    printf 'No staged changes to commit for SPEC-%s; stopping.\n' "$spec_id" >&2
                    exit 2
                fi
                git commit -m "Implement SPEC-${spec_id}"
                if [[ -n $(git status --porcelain=v1 --untracked-files=all) ]]; then
                    printf 'Worktree not clean after commit; stopping before next spec.\n' >&2
                    exit 2
                fi
                printf 'Committed SPEC-%s.\n' "$spec_id"
                break
                ;;
            *)
                printf 'Unexpected review result for SPEC-%s: %s\n' "$spec_id" "$review_result" >&2
                printf 'Stopping without commit.\n' >&2
                exit 2
                ;;
        esac
    done

    if [[ -n "$requested_spec" ]]; then
        printf 'Completed selected SPEC-%s; stopping before next spec.\n' "$requested_spec"
        exit 0
    fi
done
