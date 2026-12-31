#!/usr/bin/env python3
"""lint_thread_locals.py — every per-thread cell says how long its value lives (a shrink-only ratchet).

A persistent worker converts its papers on one thread, so a cell that outlives a conversion is either meant to, or
it leaks one paper's state into the next. A cell is a `static` of a `thread_local!` or of the project's
`thread_static!`, or the `fn` of a `thread_root!` (latexml_core/src/aux_macros.rs; a root is named, by its callers and
by its reset, as that function: `state_root`). Each carries one tag, on the line above it (below its doc comment,
among its attributes):

    // tl: conversion(<reset_fn>)   reset between conversions by the named function
    // tl: process                  never reset: an interner-like cache, a compiled regex, a serial, an installed fn
    // tl: guard                    scoped to a call: restored by a Drop impl, or set anew at the operation's entry
    // tl: test                     only inside the braces of a `#[cfg(test)]` item, or in a `tests/` file

It FAILS on
  UNTAGGED    a cell with no tag that tools/lint_thread_locals_baseline.txt (`<file>\\t<CELL>`) does not list
  BAD-TAG     two tags on one cell, a `// tl:` line that is none of the four, a `test` tag outside test code
  NOT-RESET   `conversion(f)`: no `fn f` in the cell's crate names the cell, itself or through one function it calls
  OFF-PATH    `conversion(f)`: `f` is not reached from the reset roots (ROOTS below) through calls whose name starts
              with one of RESET_NAMES
  RESET       a `process` cell named in a function on that reset path
  STALE       a baseline entry whose cell is gone or tagged, so the baseline only shrinks
  NO-ROOT     a reset root that no longer exists (renamed: update ROOTS)
over every `.rs` file of the eight crates (cells) and their `src`/`bin` (functions).

`reset_thread_engine` is not a root: the persistent worker never runs it, so a cell it alone clears (an arena-keyed
memo, valid as long as the interner) is `process`. What it cannot see: the call graph is by name, so a `reset_*`
of the same name in another module satisfies OFF-PATH; it proves that `f` names the cell, not that it clears it; a
cell declared inside a `macro_rules!` body is seen once (the `SLOT` of the two wrappers), so a cell declared through
any OTHER wrapper macro that takes its name as `$name:ident` is unseen (add the macro to CELL_MACROS); and the bracket
form `thread_local![…]` is unseen. The tag is its author's claim; review still reads it.

Usage: python3 -I tools/lint_thread_locals.py [--bless | --list]     Env: LINT_ROOT (default: the repository).
  --bless  rewrite the baseline to the untagged cells of the tree: for the first seeding, and for a merge whose
           `git diff` of the baseline is read by hand. The routine is by hand: delete a STALE line, tag a new cell.
  --list   print every cell: file, line, name, tag, and the reset-path functions that name it
"""
import collections
import os
import re
import sys

ROOT = os.path.realpath(os.environ.get("LINT_ROOT") or os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
BASELINE = os.path.join(ROOT, "tools", "lint_thread_locals_baseline.txt")
CRATES = ["latexml_core", "latexml_codegen", "latexml_engine", "latexml_package", "latexml_math_parser",
          "latexml_contrib", "latexml_oxide", "latexml_post"]
# The functions a conversion's start runs: `<crate>:<fn>`.
ROOTS = ["latexml_core:reset_conversion_state", "latexml_core:initialize_report", "latexml_oxide:initialize_singletons",
         "latexml_oxide:initialize_session_logged", "latexml_engine:reset_conversion_state",
         "latexml_package:reset_conversion_state", "latexml_contrib:reset_conversion_state"]
RESET_NAMES = re.compile(r"^(set_|reset|clear|initialize|init|shrink|set_aside|forget|repin|release|force_init)")
# Method names too common to follow by name alone.
GENERIC = {"clear", "reset", "init", "initialize", "set", "release", "shrink_to_fit", "shrink_to", "set_len"}

TAG = re.compile(r"^\s*// tl:\s*(.*?)\s*$")
TAG_VALUE = re.compile(r"^(?:(conversion)\((\w+)\)|(process|guard|test))$")
LEXEME = re.compile(
    r"""//[^\n]*|/\*.*?\*/|(?<![A-Za-z0-9_])b?r(\#*)".*?"\1|"(?:\\.|[^"\\])*"|'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'""",
    re.S)
BLANK = re.compile(r"[^\n]")
VISIBILITY = r"\b(pub(?:\s*\([^)]*\))?\s+)?"
# not the lifetime in `&'static std::thread::LocalKey<…>`
STATIC = re.compile(VISIBILITY + r"(?<!')static\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*:(?!:)")
# The macros that declare a per-thread cell, and how each names it. `thread_static!` and `thread_root!` are the
# project's wrappers (latexml_core/src/aux_macros.rs): the first's cell is its `static NAME`, the second's its `fn name`.
CELL_MACROS = [("thread_local", STATIC), ("thread_static", STATIC),
               ("thread_root", re.compile(VISIBILITY + r"fn\s+([A-Za-z_][A-Za-z0-9_]*)\s*\(\s*\)\s*->"))]


def strip(text):
    """Comments, string and char literals blanked, offsets and newlines kept."""
    return LEXEME.sub(lambda m: BLANK.sub(" ", m.group(0)), text)


class File:
    def __init__(self, rel):
        self.rel = rel
        self.crate = rel.split("/", 1)[0]
        with open(os.path.join(ROOT, rel), encoding="utf-8", errors="replace") as handle:
            self.text = handle.read()
        self._stripped = None
        self._fns = None
        self._tests = None

    @property
    def stripped(self):
        if self._stripped is None:
            self._stripped = strip(self.text)
        return self._stripped

    def close_of(self, start, opener="{", closer="}"):
        depth = 0
        for match in re.compile("[" + re.escape(opener + closer) + "]").finditer(self.stripped, start):
            depth += 1 if match.group(0) == opener else -1
            if depth == 0:
                return match.start()
        return len(self.stripped)

    @property
    def fns(self):
        """name -> [body, ...] for every function with a body."""
        if self._fns is None:
            self._fns = collections.defaultdict(list)
            text = self.stripped
            for match in re.finditer(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", text):
                depth, start = 0, -1
                for token in re.compile(r"[()\[\]{};]").finditer(text, match.end()):
                    char = token.group(0)
                    if char in "([":
                        depth += 1
                    elif char in ")]":
                        depth -= 1
                    elif depth == 0:
                        start = token.start() if char == "{" else -1
                        break
                if start >= 0:
                    self._fns[match.group(1)].append(text[start:self.close_of(start) + 1])
        return self._fns

    def test_spans(self):
        """The (start, end) of each braced item under a `#[cfg(test)]` (a module, a function, a cell block)."""
        if self._tests is None:
            self._tests = []
            text = self.stripped
            for attribute in re.finditer(r"#\[cfg\(test\)\]", text):
                opening = re.compile(r"[{;]").search(text, attribute.end())
                if opening and opening.group(0) == "{":
                    self._tests.append((opening.start(), self.close_of(opening.start())))
        return self._tests

    def cells(self):
        """(line, name, public, tags, bad tag lines, in test code) for each cell: a `static` of a `thread_local!` or
        of the project's `thread_static!`, and the `fn` of a `thread_root!` (aux_macros.rs), whose callers and reset
        name the cell by that function."""
        if not any(macro + "!" in self.text for macro, _ in CELL_MACROS):
            return
        text, lines = self.stripped, self.text.split("\n")
        for macro, declaration in CELL_MACROS:
            for block in re.finditer(r"\b" + macro + r"!\s*([{(])", text):
                opener = block.group(1)
                start = block.end() - 1
                end = self.close_of(start, opener, "}" if opener == "{" else ")")
                body = text[start:end]
                for static in declaration.finditer(body):
                    before = body[:static.start()]
                    if before.count("{") - before.count("}") != (1 if opener == "{" else 0):
                        continue
                    offset = start + static.start()
                    line = text.count("\n", 0, offset) + 1
                    tags, bad, above = [], [], line - 2
                    while above >= 0:
                        candidate = lines[above]
                        tagged = TAG.match(candidate)
                        if tagged:
                            value = TAG_VALUE.match(tagged.group(1))
                            (tags if value else bad).append(value or candidate.strip())
                        elif not re.match(r"^\s*(///|#\[|#!\[)", candidate):
                            break
                        above -= 1
                    in_test = ("/tests/" in self.rel or self.rel.endswith("tests.rs") or "/benches/" in self.rel
                               or any(a < offset < b for a, b in self.test_spans()))
                    yield line, static.group(2), bool(static.group(1)), tags, bad, in_test


def rust_files():
    for crate in CRATES:
        for dirpath, dirnames, filenames in os.walk(os.path.join(ROOT, crate)):
            dirnames[:] = sorted(d for d in dirnames if d != "target")
            for name in sorted(filenames):
                # regular files only: a link or a FIFO named `x.rs` is not this tree's source
                path = os.path.join(dirpath, name)
                if name.endswith(".rs") and os.path.isfile(path) and not os.path.islink(path):
                    yield os.path.relpath(os.path.join(dirpath, name), ROOT)


def main():
    files = {rel: File(rel) for rel in rust_files()}
    # name -> the files (of `src` and `bin`) that define a function of that name
    index = collections.defaultdict(list)
    for rel, entry in files.items():
        parts = rel.split("/")
        if len(parts) > 1 and parts[1] in ("src", "bin"):
            for name in set(re.findall(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", entry.text)):
                index[name].append(entry)

    def defined(name, among):
        return [(entry, body) for entry in among for body in entry.fns.get(name, [])]

    def resolve(caller, method, qualifier, name):
        found = index.get(name, [])
        if method:
            return [] if name in GENERIC else found
        if qualifier is None or qualifier in ("self", "super"):
            return ([e for e in found if e is caller] or [e for e in found if e.crate == caller.crate] or found)
        if qualifier == "Self":
            return [e for e in found if e is caller]
        if qualifier == "crate":
            return [e for e in found if e.crate == caller.crate]
        if qualifier.startswith("latexml_"):
            return [e for e in found if e.crate == qualifier]
        if qualifier[0].isupper():
            return found
        inside = [e for e in found if "/" + qualifier + ".rs" in e.rel or "/" + qualifier + "/" in e.rel]
        return [e for e in inside if e.crate == caller.crate] or inside

    call = re.compile(r"(\.\s*)?(?:\b([A-Za-z_][A-Za-z0-9_]*)\s*::\s*)?\b([a-z_][a-z0-9_]*)\s*\(")

    def callees(entry, body, resetting_only):
        for match in call.finditer(body):
            name = match.group(3)
            if resetting_only and not RESET_NAMES.match(name):
                continue
            for target in resolve(entry, bool(match.group(1)), match.group(2), name):
                for target_body in target.fns.get(name, []):
                    yield target, name, target_body

    problems = []
    # The reset path: (file, fn name) -> its bodies.
    reach, todo = {}, []
    for root in ROOTS:
        crate, name = root.split(":")
        found = defined(name, [e for e in index.get(name, []) if e.crate == crate])
        if not found:
            problems.append(f"NO-ROOT {root}: no such function (update ROOTS in tools/lint_thread_locals.py)")
        todo.extend((entry, name, body) for entry, body in found)
    while todo:
        entry, name, body = todo.pop()
        bodies = reach.setdefault((entry.rel, name), [])
        if body in bodies:
            continue
        bodies.append(body)
        todo.extend(callees(entry, body, True))

    def names(body, cell):
        return re.search(r"\b" + re.escape(cell) + r"\b", body) is not None

    def visible(entry, cell_file, public):
        return entry.rel == cell_file.rel or (public and entry.crate == cell_file.crate)

    def resetters(cell_file, cell, public):
        return sorted({name for (rel, name), bodies in reach.items()
                       if visible(files[rel], cell_file, public) and any(names(b, cell) for b in bodies)})

    untagged, counts, listing = [], collections.Counter(), []
    for rel, entry in files.items():
        for line, cell, public, tags, bad, in_test in entry.cells():
            where = f"{rel}:{line}: {cell}"
            for text in bad:
                problems.append(f"BAD-TAG {where}: `{text}` is not conversion(<fn>), process, guard or test")
            if len(tags) > 1:
                problems.append(f"BAD-TAG {where}: {len(tags)} tags, one wanted")
            kind = "untagged" if not tags else (tags[0].group(1) or tags[0].group(3))
            listing.append((rel, line, cell, tags[0].group(0) if tags else "-", ",".join(resetters(entry, cell, public)) or "-"))
            if not tags:
                if not bad:
                    untagged.append((rel + "\t" + cell, line))
                continue
            counts[kind] += 1
            if kind == "test" and not in_test:
                problems.append(f"BAD-TAG {where}: `test` on a cell outside the braces of a #[cfg(test)] item and outside tests/")
            elif kind == "process":
                named = resetters(entry, cell, public)
                if named:
                    problems.append(f"RESET {where}: a `process` cell, yet {named[0]}() on the reset path names it")
            elif kind == "conversion":
                fn = tags[0].group(2)
                clearing = []  # (file, body) of each `fn` that names the cell, itself or through one call
                for candidate, body in defined(fn, [e for e in index.get(fn, []) if e.crate == entry.crate]):
                    direct = names(body, cell) and visible(candidate, entry, public)
                    hop = any(names(b, cell) and visible(t, entry, public) for t, _, b in callees(candidate, body, False))
                    if direct or hop:
                        clearing.append(candidate)
                if not clearing:
                    problems.append(f"NOT-RESET {where}: no `fn {fn}` in {entry.crate} names the cell (itself or one call away)")
                elif not any((c.rel, fn) in reach for c in clearing):
                    problems.append(f"OFF-PATH {where}: {fn}() is not reached from the reset roots")

    if "--list" in sys.argv[1:]:
        for row in sorted(listing):
            print("\t".join(map(str, row)))
        return 0
    keys = sorted((key for key, _ in untagged), key=lambda k: k.encode())
    if "--bless" in sys.argv[1:]:
        if os.path.islink(BASELINE):
            print("ERROR: the baseline is a symbolic link; --bless writes a regular file only.")
            return 2
        with open(BASELINE, "w", encoding="utf-8") as handle:
            handle.write("# tools/lint_thread_locals_baseline.txt — the per-thread cells not yet tagged `// tl: …`\n")
            handle.write("# (tools/lint_thread_locals.py). `<file>\\t<CELL>`; it only shrinks: tag a cell, delete its line.\n")
            handle.writelines(key + "\n" for key in keys)
        print(f"Blessed {os.path.relpath(BASELINE, ROOT)} ({len(keys)} entries).")
        return 0
    want = collections.Counter()
    if os.path.exists(BASELINE):
        with open(BASELINE, encoding="utf-8") as handle:
            want.update(line.rstrip("\n") for line in handle if line.strip() and not line.startswith("#"))
    have = collections.Counter(keys)
    for key, line in untagged:
        if have[key] > want[key]:
            rel, cell = key.split("\t")
            problems.append(f"UNTAGGED {rel}:{line}: {cell}: tag it `// tl: conversion(<reset_fn>)`, `process`, `guard` or `test`")
    for key in sorted(want):
        if want[key] > have[key]:
            problems.append("STALE baseline entry (the cell is gone or tagged: delete the line): " + key.replace("\t", ": "))
    if problems:
        print("\n".join(problems))
        print("ERROR: a per-thread cell (thread_local!, thread_static!, thread_root!) without a truthful lifetime tag (the "
              "four tags: tools/lint_thread_locals.py's header). Tag the new cell; delete a STALE line by hand (no --bless).")
        return 1
    total = sum(counts.values()) + len(keys)
    print(f"OK: {total} thread_local! cells ({counts['conversion']} conversion, {counts['process']} process, "
          f"{counts['guard']} guard, {counts['test']} test; {len(keys)} baselined, untagged).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
