#!/usr/bin/env python3
"""lint_prop_unwrap.py — no `unwrap`/`expect`/index on a whatsit's property map (a shrink-only ratchet).

A property is author- and binding-supplied data: a constructor that unwraps one panics the conversion when a
binding did not store it. Read a property with `if let` or `?` (or a `prop_*!` macro that falls back).

It FAILS on (whole files, since rustfmt breaks these chains over lines):
  P1  `.get_property(…)` / `.get_property_mut(…)` followed by `.unwrap()` or `.expect(`
  P2  `.get(…)` / `.get_mut(…)` / `.remove(…)` on a receiver named `*prop`, `*props`, `*properties` or
      `get_properties[_mut]()`, followed by `.unwrap()` or `.expect(`
  P3  an index `props["…"]` / `properties[key]`
(P1 and P2 also through `.cloned()`, `.clone()`, `.copied()`, `.as_ref()`, `.as_deref()`, `.borrow()`), in
latexml_{core,engine,package,contrib,post,math_parser}/src and latexml_oxide/{src,bin}, unless
tools/lint_prop_unwrap_baseline.txt lists `<file>\t<the match, blanks squeezed>  # <reason>`. A baseline entry
that no longer matches fails too, so the file only shrinks (a second copy of a listed match needs a second line).
Not scanned: `//` comment lines and test code (a `#[cfg(test)] mod … { … }` body, a `tests.rs` file, a `tests/`
directory), where an unwrap is the assertion.

It matches spellings, so it does not see: a map bound to another name, the `Option` unwrapped in a later
statement, `unwrap_or_else(|| panic!())`, a key that holds a call, or `prop_digested!` on a string property.

Usage: python3 -I tools/lint_prop_unwrap.py [--bless]     Env: LINT_ROOT (default: the repository).
  --bless  rewrite the baseline to the tree (reasons kept): for the first seeding, and for a merge whose `git diff`
           of the baseline is read by hand. The routine is by hand: delete a STALE line, fix an UNLISTED unwrap.
"""
import collections
import os
import re
import sys

ROOT = os.environ.get("LINT_ROOT") or os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
BASELINE = os.path.join(ROOT, "tools", "lint_prop_unwrap_baseline.txt")
DIRS = [c + "/src" for c in ("latexml_core", "latexml_engine", "latexml_package", "latexml_contrib", "latexml_post",
                             "latexml_math_parser", "latexml_oxide")] + ["latexml_oxide/bin"]
TAIL = r"\s*(?:\.\s*(?:cloned|clone|copied|as_ref|as_deref|borrow)\(\)\s*)*\.\s*(?:unwrap\(\)|expect\()"
MAP = r"\b(?:[A-Za-z_]*props?|[A-Za-z_]*properties|get_properties(?:_mut)?\(\))"
PATTERNS = [
    re.compile(r"\.\s*get_property(?:_mut)?\(\s*[^()]*\)" + TAIL),
    re.compile(MAP + r"\s*\.\s*(?:get|get_mut|remove)\(\s*[^()]*\)" + TAIL),
    re.compile(r"\b(?:[A-Za-z_]*props?|[A-Za-z_]*properties)\s*\[\s*&?(?:\"[^\"]+\"|[a-z_]+)\s*\]"),
]
# comments, string and char literals: blanked before the braces of a test module are matched
LEXEME = re.compile(
    r"""//[^\n]*|/\*.*?\*/|(?<![A-Za-z0-9_])b?r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'""",
    re.S)
TEST_MOD = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")


def test_spans(text):
    """The (start, end) of each `#[cfg(test)] mod … { … }` body."""
    bare = LEXEME.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    spans = []
    for module in TEST_MOD.finditer(bare):
        depth, end = 0, len(bare)
        for brace in re.compile(r"[{}]").finditer(bare, module.end() - 1):
            depth += 1 if brace.group(0) == "{" else -1
            if depth == 0:
                end = brace.start()
                break
        spans.append((module.start(), end))
    return spans


def current():
    found = []
    for d in DIRS:
        for dirpath, dirnames, filenames in os.walk(os.path.join(ROOT, d)):
            dirnames[:] = sorted(d for d in dirnames if d != "tests")
            for name in sorted(filenames):
                path = os.path.join(dirpath, name)
                # regular files only: a link or a FIFO named `x.rs` is not this tree's source
                if not name.endswith(".rs") or name == "tests.rs" or not os.path.isfile(path) or os.path.islink(path):
                    continue
                with open(path, encoding="utf-8", errors="replace") as handle:
                    text = handle.read()
                rel = os.path.relpath(path, ROOT)
                seen, tests = set(), test_spans(text) if "#[cfg(test)]" in text else []
                for pattern in PATTERNS:
                    for match in pattern.finditer(text):
                        line_start = text.rfind("\n", 0, match.start()) + 1
                        if text[line_start:match.start()].lstrip().startswith("//") or match.start() in seen:
                            continue
                        if any(a < match.start() < b for a, b in tests):
                            continue
                        seen.add(match.start())
                        line = text.count("\n", 0, match.start()) + 1
                        found.append((rel + "\t" + "".join(match.group(0).split()), line))
    return found


def read_baseline():
    entries, counts = {}, collections.Counter()
    if os.path.exists(BASELINE):
        with open(BASELINE, encoding="utf-8") as handle:
            for raw in handle:
                raw = raw.rstrip("\n")
                if not raw.strip() or raw.startswith("#"):
                    continue
                key, _, reason = raw.partition("  # ")
                entries[key] = reason
                counts[key] += 1
    return entries, counts


def main():
    found = current()
    keys = sorted(key for key, _ in found)
    have = collections.Counter(keys)
    baseline, want = read_baseline()
    if "--bless" in sys.argv[1:]:
        if os.path.islink(BASELINE):
            print("ERROR: the baseline is a symbolic link; --bless writes a regular file only.")
            return 2
        with open(BASELINE, "w", encoding="utf-8") as handle:
            handle.write("# tools/lint_prop_unwrap_baseline.txt — the property unwraps tools/lint_prop_unwrap.py admits.\n")
            handle.write("# `<file>\\t<the match, blanks removed>  # <reason>`; it only shrinks (a stale entry fails).\n")
            for key in keys:
                handle.write(key + "  # " + (baseline.get(key) or "TODO: reason, or remove the unwrap") + "\n")
        print(f"Blessed {os.path.relpath(BASELINE, ROOT)} ({len(keys)} entries).")
        return 0
    bad = False
    for key, line in found:
        if have[key] > want[key]:
            path, text = key.split("\t", 1)
            print(f"UNLISTED {path}:{line}: {text}" + (f" (listed {want[key]}, found {have[key]})" if want[key] else ""))
            bad = True
    for key, reason in sorted(baseline.items()):
        if have[key] < want[key]:
            print("STALE baseline entry (the unwrap is gone: delete the line by hand): " + key.replace("\t", ": "))
            bad = True
        elif not reason.strip():
            print('MALFORMED baseline entry (no "  # <reason>"): ' + key.replace("\t", ": "))
            bad = True
    if bad:
        print("ERROR: an unwrap, expect or index on a property map. A property a binding did not store panics the")
        print("conversion: read it with `if let` or `?` (tools/lint_prop_unwrap.py's header). A map that is not a")
        print("whatsit's is listed in tools/lint_prop_unwrap_baseline.txt with its reason; no --bless for a new line.")
        return 1
    print(f"OK: no property-map unwrap outside the baseline ({len(keys)} baselined).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
