#!/usr/bin/env python3
"""The full test suite on one older or newer TeX Live year: its verdicts against the list of known failures.

  python3 -I tools/texlive_suite_report.py check <year> <results dir> [<list>]
  python3 -I tools/texlive_suite_report.py write <year> <results dir> [<list>]

<results dir> holds, at any depth, one directory per share of the suite, as tools/texlive_suite.sh leaves it: `share`
(year, k/n), `tests.json` (`cargo nextest list`, the whole suite), `junit.xml` and `skips.tsv`. <list> is
tools/texlive_compat_known.<year>.txt, one test per line, `<binary> <test>  # <cause>`; an empty list is the aim. The
parts of a folder of repros (`guard_rows::loader::p2`) count as one test here, `guard_rows::loader`.

`check` prints a table (to $GITHUB_STEP_SUMMARY too) and exits 1, with an `::error::` line, on: a failing test that is not
listed; a listed one that passes or is no longer in the suite; and a run that proves less than it seems: a share missing or
of another year, results that cannot be read, a test of the suite without a verdict, no list. A test that fails once and
passes its second try is flaky: counted and named, and no fault, listed or not.

`write` makes the list from such a run (`gh run download <run id> -p 'texlive-suite-<year>-*' -D <results dir>`). A test
that stays keeps its cause; a new one gets its message, to be replaced by the cause.
Self-test: tools/release_scripts_test.sh.
"""
import json
import os
import re
import sys
import xml.etree.ElementTree as ET
from pathlib import Path

# GitHub shows ten annotations of a step.
SHOWN = 8
HEADER = """# Tests known to fail on TeX Live {year} in texlive-compat.yml's weekly run of the full suite. The aim: none.
# One per line, `<binary> <test>  # <cause>`. tools/texlive_suite_report.py reads it, and writes it from a run.
"""


class Unusable(Exception):
    pass


def read_known(path):
    """{test: cause}"""
    if not path.is_file():
        raise Unusable(f"no {path.name}: write it from a run with `texlive_suite_report.py write` (an empty list is a file too)")
    known = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        entry = re.fullmatch(r"(\S+ \S+)\s+#\s*(\S.*)", line)
        if not entry:
            raise Unusable(f"{path.name}:{number}: not `<binary> <test>  # <cause>`: {line}")
        if entry[1] in known:
            raise Unusable(f"{path.name}:{number}: listed twice: {entry[1]}")
        known[entry[1]] = entry[2].strip()
    return known


def suite(path):
    """The tests `cargo nextest run` runs, and the number of those marked `#[ignore]`."""
    tests, ignored = set(), 0
    for binary, listed in json.loads(path.read_text(encoding="utf-8"))["rust-suites"].items():
        for name, test in listed["testcases"].items():
            if test["ignored"]:
                ignored += 1
            else:
                tests.add(f"{binary} {name}")
    return tests, ignored


def message(bad):
    """A failure in one line: its place, what it says, the values it compared, the repro rows that failed (guard_rows.rs).
    Not the thread and its process, which differ from run to run, nor the conversion log an assertion carries."""
    first, *rest = (bad.text or bad.get("message") or bad.get("type") or "failed").strip().splitlines() or ["failed"]
    said = [re.sub(r"^thread '.*?' (?:\(\d+\) )?panicked at ", "", first)]
    said += [line.split("(Loading ")[0] for line in rest[:1]]
    said += [line for line in rest[1:] if re.match(r"\s*(left|right): |\S+\.tex:$|\s+\w+ lines: expected ", line)]
    return " ".join(" ".join(said).split())[:400]


def read_run(year, folder):
    """`read_shares`, with results that cannot be read as `Unusable`."""
    try:
        return read_shares(year, folder)
    except (OSError, ET.ParseError, ValueError, LookupError, AttributeError) as error:
        raise Unusable(f"the results cannot be read: {type(error).__name__}: {error}") from error


class Run:
    """What a run that covers the suite says."""

    def __init__(self):
        self.verdicts = {}  # test: None when it passed, else its message
        self.share = {}  # test: k/n
        self.flaky = set()  # the tests that passed their second try only
        self.ignored = 0
        self.skips = set()  # the lines of the skip logs

    def failed(self):
        return {test for test, text in self.verdicts.items() if text is not None}


def read_shares(year, folder):
    shares, suites, run = {}, [], Run()
    for mark in sorted(folder.rglob("share")):
        of_year, share = mark.read_text(encoding="utf-8").strip().split("\t")
        if of_year != year:
            raise Unusable(f"{mark} is of TeX Live {of_year}")
        if share in shares:
            raise Unusable(f"two results of share {share}: {shares[share]} and {mark.parent}")
        shares[share] = mark.parent
        suites.append(suite(mark.parent / "tests.json"))
        for binary in ET.parse(mark.parent / "junit.xml").getroot().iter("testsuite"):
            for case in binary.iter("testcase"):
                test = f"{binary.get('name')} {case.get('name')}"
                if test in run.verdicts:
                    raise Unusable(f"two verdicts for {test}")
                bad = next((child for child in case if child.tag in ("failure", "error")), None)
                run.verdicts[test] = None if bad is None else message(bad)
                run.share[test] = share
                if bad is None and any(child.tag in ("flakyFailure", "flakyError") for child in case):
                    run.flaky.add(test)
        skipped = mark.parent / "skips.tsv"
        if skipped.is_file():
            run.skips |= set(skipped.read_text(encoding="utf-8").splitlines())
    count = {int(share.split("/")[1]) for share in shares}
    if len(count) != 1 or {int(share.split("/")[0]) for share in shares} != set(range(1, max(count) + 1)):
        raise Unusable(f"the shares do not make one whole suite: {', '.join(shares) or 'none'}")
    tests, run.ignored = suites[0]
    if any(other != suites[0] for other in suites):
        raise Unusable("the shares list different suites")
    without = sorted(tests - run.verdicts.keys())
    if not tests or without:
        raise Unusable(f"{len(without)} of the suite's {len(tests)} tests have no verdict: {', '.join(without[:3])}")
    join_parts(run)
    return run


def join_parts(run):
    """One verdict for the parts of a folder of repros: a new repro moves others to another part (guard_rows.rs deals them
    out by rank), so no list can name a part. It fails with the failing parts' messages and shares."""
    folders = {}
    for test in sorted(run.verdicts):
        part = re.fullmatch(r"(\S+ guard_rows::\w+)::p\d+", test)
        if part:
            folders.setdefault(part[1], []).append(test)
    for folder, parts in folders.items():
        bad = [part for part in parts if run.verdicts[part] is not None]
        run.verdicts[folder] = " ".join(run.verdicts[part] for part in bad) if bad else None
        run.share[folder] = ", ".join(sorted({run.share[part] for part in bad or parts}))
        if not bad and run.flaky.intersection(parts):
            run.flaky.add(folder)
        run.flaky.difference_update(parts)
        for part in parts:
            del run.verdicts[part], run.share[part]


def check(year, folder, path):
    """(the lines of the report, the faults)"""
    lines = [f"### The full suite on TeX Live {year}", ""]
    try:
        known, run = read_known(path), read_run(year, folder)
    except Unusable as error:
        return lines + [f"**No verdict:** {error}"], [str(error)]
    verdicts, failed = run.verdicts, run.failed()
    new, healed = sorted(failed - known.keys()), sorted(known.keys() - failed - run.flaky)
    lines += ["| tests | passed | of them flaky | failed | ignored | not listed | listed, not failing |", "|--:|--:|--:|--:|--:|--:|--:|",
              f"| {len(verdicts)} | {len(verdicts) - len(failed)} | {len(run.flaky)} | {len(failed)} | {run.ignored} "
              f"| {len(new)} | {len(healed)} |"]
    faults = [f"fails and is not in {path.name}: {test} (share {run.share[test]})" for test in new]
    faults += [f"{'passes' if test in verdicts else 'is no longer a test'}: take it out of {path.name}: {test}" for test in healed]
    if faults:
        lines += ["", f"**{len(faults)} change(s) against {path.name}:**", "```", *faults, "```"]
        lines += folded("new failure(s), as this run words them", [f"{test}\n    {verdicts[test]}" for test in new])
    # (one listed test can hold many rows: this run's message shows when another one fails)
    lines += folded("known failure(s), the cause and this run's message",
                    [f"{test}  # {known[test]}\n    {verdicts[test]}" for test in sorted(failed & known.keys())])
    lines += folded("flaky test(s): failed once, passed the second try", sorted(run.flaky))
    lines += folded("test(s) or repro rows that asked for a file or tool this tree has not (`check_requirements`; a test that "
                    "skips without it counts as passed)", [line.replace("\t", "  # ") for line in sorted(run.skips)])
    return lines, faults


def folded(what, entries):
    if not entries:
        return []
    return ["", f"<details><summary>{len(entries)} {what}</summary>", "", "```", *entries, "```", "</details>"]


def write(year, folder, path):
    old = read_known(path) if path.is_file() else {}
    verdicts = read_run(year, folder).verdicts
    lines = []
    for test, text in sorted(verdicts.items()):
        if text is not None:
            lines.append(f"{test}  # {old.get(test) or 'cause not known: ' + text[:120]}\n")
    path.write_text(HEADER.format(year=year) + "".join(lines), encoding="utf-8")
    print(f"{path}: {len(lines)} failing of {len(verdicts)} tests, {sum(1 for line in lines if '# cause not known: ' in line)} without a cause")


def main():
    if len(sys.argv) not in (4, 5) or sys.argv[1] not in ("check", "write") or not re.fullmatch(r"20\d\d", sys.argv[2]):
        print(__doc__, file=sys.stderr)
        return 2
    command, year, folder = sys.argv[1], sys.argv[2], Path(sys.argv[3])
    path = Path(sys.argv[4]) if len(sys.argv) == 5 else Path(__file__).resolve().parent / f"texlive_compat_known.{year}.txt"
    if command == "write":
        try:
            write(year, folder, path)
        except Unusable as error:
            print(f"::error::TeX Live {year}: {error}")
            return 1
        return 0
    lines, faults = check(year, folder, path)
    print("\n".join(lines))
    if os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8") as summary:
            summary.write("\n".join(lines) + "\n")
    for fault in faults[:SHOWN]:
        print(f"::error::TeX Live {year}: {fault}")
    if len(faults) > SHOWN:
        print(f"::error::TeX Live {year}: {len(faults) - SHOWN} more, in the run's summary")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
