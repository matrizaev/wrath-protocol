// Exercise the actual run_pi pipeline, not a copy of its embedded JSON parser.
// No Pi credentials, repository staging, or Git writes required.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const { spawnSync } = require("node:child_process");
const { test } = require("node:test");

const script = fs.readFileSync(path.join(__dirname, "spec-loop.sh"), "utf8");
const start = script.indexOf("run_pi() {");
const end = script.indexOf("\nmake_implementation_prompt() {", start);
assert.ok(start >= 0 && end > start, "run_pi function must exist");
const runPi = script.slice(start, end);
const approval = "SPEC_LOOP_REVIEW=NO_ISSUES";
const ready = "SPEC_LOOP_IMPLEMENTATION=READY_FOR_REVIEW";
const assistant = (stopReason = "stop", text = approval) => ({
    role: "assistant", provider: "test", model: "fixture", stopReason,
    content: text === null ? [] : [{ type: "text", text }],
});
const messageEnd = (message) => ({ type: "message_end", message });
const settled = (aborted = false) => ({ type: "agent_settled", aborted });

function replay(events, { exitCode = 0, crlf = false, finalNewline = true } = {}) {
    const dir = fs.mkdtempSync(path.join(os.tmpdir(), "wrath-spec-loop-test-"));
    try {
        const fakePi = path.join(dir, "pi");
        fs.writeFileSync(fakePi, '#!/usr/bin/env bash\nprintf "%s" "$PI_TEST_JSONL"\nexit "$PI_TEST_EXIT"\n', { mode: 0o700 });
        const separator = crlf ? "\r\n" : "\n";
        const jsonl = events.map((event) => typeof event === "string" ? event : JSON.stringify(event))
            .join(separator) + (finalNewline ? separator : "");
        const log = path.join(dir, "run.log");
        // Preexisting approval must be cleared even when Pi exits zero on failure.
        fs.writeFileSync(`${log}.response`, approval);
        const result = spawnSync("bash", ["-c", `set -Eeuo pipefail\n${runPi}\nrun_pi "$1" "$2"\nprintf 'guard reached' >"$3"`, "test",
            log, path.join(dir, "prompt.md"), path.join(dir, "guard")], {
            encoding: "utf8",
            env: { ...process.env, PI_BIN: fakePi, PI_TEST_JSONL: jsonl, PI_TEST_EXIT: String(exitCode) },
        });
        assert.ifError(result.error);
        return {
            status: result.status,
            response: fs.readFileSync(`${log}.response`, "utf8"),
            guardReached: fs.existsSync(path.join(dir, "guard")),
            stdout: result.stdout,
            stderr: result.stderr,
        };
    } finally {
        fs.rmSync(dir, { recursive: true, force: true });
    }
}

for (const reason of ["error", "aborted", "length"]) {
    for (const text of [approval, null]) {
        test(`${reason} response rejects partial or stale approval (${text === null ? "empty" : "marker"})`, () => {
            const failed = assistant(reason, text);
            const result = replay([
                messageEnd(assistant()), messageEnd(failed),
                { type: "agent_end", messages: [assistant(), failed] }, settled(),
            ]);
            assert.notEqual(result.status, 0);
            assert.equal(result.response, "");
            assert.equal(result.guardReached, false);
            assert.ok(result.stderr.includes(`stopReason=${reason}`));
            assert.ok(!result.stdout.includes(approval));
        });
    }
}

for (const events of [
    [messageEnd(assistant()), settled(true)],
    [messageEnd(assistant()), settled(), settled(true)],
    [messageEnd(assistant()), settled(), messageEnd(assistant("length"))],
    [messageEnd(assistant("aborted")), messageEnd(assistant()), settled()],
    [messageEnd(assistant("length")), { type: "agent_end", messages: [assistant()] }, settled()],
    [messageEnd(assistant())],
    [{ type: "agent_settled", aborted: true }],
]) {
    test(`failed/incomplete run cannot reach approval guard: ${JSON.stringify(events)}`, () => {
        const result = replay(events);
        assert.notEqual(result.status, 0);
        assert.equal(result.response, "");
        assert.equal(result.guardReached, false);
        assert.ok(!result.stdout.includes(approval));
    });
}

for (const reason of ["toolUse", "pending", "unknown", undefined, "stop"]) {
    test(`latest nonfinal/empty turn clears earlier approval: ${reason}`, () => {
        const result = replay([messageEnd(assistant()), messageEnd(assistant(reason, null)), settled()]);
        assert.equal(result.response, "");
        assert.ok(!result.stdout.includes(approval));
    });
}

for (const marker of [approval, ready]) {
    test(`completed response preserves ${marker}, including CRLF and unterminated last record`, () => {
        const result = replay([
            messageEnd(assistant("toolUse", "Working")),
            messageEnd(assistant("stop", marker)),
            { type: "agent_end", messages: [assistant("stop", marker)] }, settled(),
        ], { crlf: true, finalNewline: false });
        assert.equal(result.status, 0, result.stderr);
        assert.equal(result.response, marker);
        assert.equal(result.guardReached, true);
    });
}

test("nonzero Pi process exit prevents guarded continuation despite completed approval", () => {
    const result = replay([messageEnd(assistant()), settled()], { exitCode: 1 });
    assert.notEqual(result.status, 0);
    assert.equal(result.response, "");
    assert.equal(result.guardReached, false);
});

test("missing model metadata fails closed and clears response", () => {
    const message = assistant();
    delete message.provider;
    delete message.model;
    const result = replay([messageEnd(message), settled()]);
    assert.notEqual(result.status, 0);
    assert.equal(result.response, "");
    assert.equal(result.guardReached, false);
});
