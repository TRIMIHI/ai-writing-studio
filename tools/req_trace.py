#!/usr/bin/env python3
"""List which requirements have a passing unit test.

Reads docs/validation/requirement-trace.toml, runs `cargo test --locked --offline`
(or reads saved `cargo test` output with --results), then prints one line per
requirement: PASS, FAIL or NO TEST.

Exit code 1 when a test fails, a test is not in the trace file, the trace file
names a test that does not exist, or it uses an undefined requirement ID.
Requirements without a test are listed but only fail the run with --strict.

Standard library only (Python 3.11 or newer).
"""
import argparse
import pathlib
import re
import subprocess
import sys
import tomllib

ROOT = pathlib.Path(__file__).resolve().parent.parent
TRACE = ROOT / "docs" / "validation" / "requirement-trace.toml"
LINE = re.compile(r"^test (\S+) \.\.\. (ok|FAILED|ignored)\s*$")


def run_tests(release: bool) -> str:
    cmd = ["cargo", "test", "--locked", "--offline", "--lib"]
    if release:
        cmd.append("--release")
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True, encoding="utf-8", errors="replace")
    return proc.stdout + "\n" + proc.stderr


def parse_results(text: str) -> dict:
    results = {}
    for line in text.splitlines():
        m = LINE.match(line.strip())
        if m:
            results[m.group(1)] = m.group(2)
    return results


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--results", help="read saved `cargo test` output from this file instead of running cargo")
    ap.add_argument("--release", action="store_true", help="run the tests in release mode")
    ap.add_argument("--strict", action="store_true", help="also fail when a requirement has no test")
    args = ap.parse_args()

    trace = tomllib.loads(TRACE.read_text(encoding="utf-8"))
    reqs = {r["id"]: r for r in trace.get("requirement", [])}
    mapping = trace.get("tests", {})

    if args.results:
        text = pathlib.Path(args.results).read_text(encoding="utf-8", errors="replace")
    else:
        text = run_tests(args.release)
    results = parse_results(text)
    if not results:
        print("ERROR: no test results found (did the build fail?)")
        print(text[-2000:])
        return 1

    problems = []
    for name in sorted(set(results) - set(mapping)):
        problems.append(f"test not in trace file: {name}")
    for name in sorted(set(mapping) - set(results)):
        problems.append(f"trace file names a test that did not run: {name}")
    for name, ids in sorted(mapping.items()):
        if not ids:
            problems.append(f"test has no requirement ID: {name}")
        for rid in ids:
            if rid not in reqs:
                problems.append(f"undefined requirement {rid} on {name}")

    by_req = {rid: [] for rid in reqs}
    for name, ids in mapping.items():
        for rid in ids:
            if rid in by_req:
                by_req[rid].append(name)

    counts = {"PASS": 0, "FAIL": 0, "NO TEST": 0}
    print("Requirement | Status | Tests (passed/total) | Text")
    print("--- | --- | --- | ---")
    for rid in sorted(by_req):
        tests = by_req[rid]
        states = [results.get(t) for t in tests]
        passed = sum(1 for s in states if s == "ok")
        if not tests:
            status = "NO TEST"
        elif any(s != "ok" for s in states):
            status = "FAIL"
        else:
            status = "PASS"
        counts[status] += 1
        print(f"{rid} | {status} | {passed}/{len(tests)} | {reqs[rid]['text']}")

    failed_tests = sorted(t for t, s in results.items() if s == "FAILED")
    print()
    print(f"Requirements: {len(by_req)} total, {counts['PASS']} PASS, {counts['FAIL']} FAIL, {counts['NO TEST']} NO TEST")
    print(f"Tests: {len(results)} run, {sum(1 for s in results.values() if s == 'ok')} passed, {len(failed_tests)} failed")
    for t in failed_tests:
        print(f"FAILED test: {t}")
    for p in problems:
        print(f"PROBLEM: {p}")

    if failed_tests or problems or counts["FAIL"]:
        return 1
    if args.strict and counts["NO TEST"]:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
