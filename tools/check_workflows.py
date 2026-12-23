#!/usr/bin/env python3
"""Check the links between the jobs of .github/workflows/ that GitHub resolves only when a run reaches them.

  python3 -I tools/check_workflows.py [-v] [<workflows dir>]

For every workflow: each `needs:` names a job; each `needs.<job>.outputs|result` an expression reads is of a job in
`needs:` and, for an output, one that job (or the workflow it calls) declares; each `steps.<id>` is an earlier step of
the job; each `inputs.<name>` is declared; a `uses: ./.github/workflows/<file>` call passes only inputs the file
declares, and all it requires, and its trigger is there; an artifact downloaded by name is uploaded by a job the
downloading one waits for (a called workflow is followed both ways); a script run from tools/ exists; no `run:` holds a
branch or tag name spliced in by `${{ }}` (pass it through `env:`); no job asks for more than its caller grants; and
every TeX-Live/setup-texlive-action step names the same version and packages, which are its cache's key.

What a release decides is evaluated, not matched: the job that publishes (`publishing`) and CI.yml's required check
(`gate`) are given every result of every job they wait for, on a final, a final that reuses its RC, an RC, and a
rehearsal of each; the first also its draft, prerelease and tag. A gate (GATE) there must be able to stop its job.
So is when texlive-compat.yml runs the full suite on the other TeX Live years, and that each year's verdicts are read
(`suite`).

Prints one line per fault and exits 1 on any. `-v` lists each link checked. Needs PyYAML, and `bash` and `jq` for
`gate`. The other checks read `${{ }}` with regular expressions, and computed artifact names not at all (`-v` lists
those): it is a net for typos, not a replacement for a run.
"""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import yaml

USER_TEXT = re.compile(r"github\.(ref_name|head_ref|ref\b|event\.(?!inputs\.latest)[\w.]*(title|body|ref|name|tag_name|message)\b)"
                       r"|inputs\.(ref|tag)\b")
RANK = {"none": 0, "read": 1, "write": 2}
STATUS = re.compile(r"\b(?:always|cancelled|failure|success)\(\)")
BAD = ("failure", "cancelled", "skipped")
GATE = re.compile(r"\btools/(?:make_release|artifact_check|release_assets|release_alloc_check|release_dumps|texlive_compat|texlive_suite)\.sh\b"
                  r"|\btools/texlive_suite_report\.py\b")
# CI.yml's jobs that report and do not block.
NOT_REQUIRED = {"nightly-lint", "nightly-test"}
BUILDS = re.compile(r"\b(?:cargo|rustup|rustc)\b|make_release\.sh")


class Expression:
    """A GitHub expression of `!`, `&&`, `||`, `==`, `!=`, calls and names, evaluated on {dotted name: value}."""
    TOKEN = re.compile(r"\s*('(?:[^']|'')*'|&&|\|\||[=!]=|[!(),]|[\w.*-]+)")

    def __init__(self, text, context):
        text = str(text).lower() if isinstance(text, bool) else str(text).strip()
        text = text[3:-2] if text.startswith("${{") and text.endswith("}}") else text
        self.context, self.tokens, at = context, [], 0
        while text[at:].strip():
            token = self.TOKEN.match(text, at)
            if not token:
                raise ValueError(f"cannot read `{text[at:].strip()}`")
            self.tokens.append(token[1])
            at = token.end()
        self.tokens.append("")

    def take(self, *wanted):
        if self.tokens[0] in wanted:
            return self.tokens.pop(0)
        return None

    def value(self):
        value = self.either()
        if self.tokens != [""]:
            raise ValueError(f"cannot read `{' '.join(self.tokens)}`")
        return value

    def either(self):
        value = self.both()
        while self.take("||"):
            other = self.both()
            value = value or other
        return value

    def both(self):
        value = self.equal()
        while self.take("&&"):
            other = self.equal()
            value = value and other
        return value

    def equal(self):
        value = self.one()
        sign = self.take("==", "!=")
        if sign:
            left, right = value, self.one()
            if isinstance(left, str) and isinstance(right, str):
                left, right = left.lower(), right.lower()
            elif type(left) is not type(right):
                left, right = self.number(left), self.number(right)
            return (left == right) == (sign == "==")
        return value

    @staticmethod
    def number(value):
        """What GitHub compares when the types differ: an unset name, `false` and '' are 0, a text is NaN."""
        try:
            return float(value or 0)
        except (TypeError, ValueError):
            return float("nan")

    def one(self):
        if self.take("!"):
            return not self.one()
        if self.take("("):
            value = self.either()
            if not self.take(")"):
                raise ValueError("unbalanced `(`")
            return value
        token = self.tokens.pop(0)
        if token.startswith("'"):
            return token[1:-1].replace("''", "'")
        if re.match(r"[-.]?\d|(?:NaN|-?Infinity)$", token) or ("*" in token and token not in self.context):
            raise ValueError(f"no rule for `{token}`")
        if not self.take("("):
            return {"true": True, "false": False}.get(token, self.context.get(token))
        given = []
        while not self.take(")"):
            given.append(self.either())
            self.take(",")
        if token == "contains" and isinstance(given[0], list):
            return str(given[1]).lower() in [str(item).lower() for item in given[0]]
        if token == "contains":
            return str(given[1]).lower() in str(given[0] or "").lower()
        if token == "toJSON":
            return json.dumps(given[0])
        if f"{token}()" in self.context:
            return self.context[f"{token}()"]
        raise ValueError(f"no rule for `{token}()`")


class Checker:
    def __init__(self, folder, verbose=False):
        self.folder, self.verbose, self.faults, self.links = Path(folder), verbose, [], 0
        self.root = self.folder.resolve().parent.parent
        self.files, self.texlive = {}, {}
        for path in sorted(self.folder.glob("*.y*ml")):
            data = yaml.safe_load(path.read_text())
            # YAML 1.1 reads the key `on` as true.
            data["on"] = data.pop(True, data.get("on"))
            if isinstance(data["on"], str):
                data["on"] = {data["on"]: None}
            elif isinstance(data["on"], list):
                data["on"] = dict.fromkeys(data["on"])
            self.files[path.name] = data

    def fault(self, where, text):
        self.faults.append(f"{where}: {text}")

    def link(self, where, text):
        self.links += 1
        if self.verbose:
            print(f"  {where}: {text}")

    @staticmethod
    def needs(job):
        needs = job.get("needs", [])
        return [needs] if isinstance(needs, str) else list(needs)

    def upstream(self, jobs, name):
        seen, todo = set(), self.needs(jobs[name])
        while todo:
            job = todo.pop()
            if job in jobs and job not in seen:
                seen.add(job)
                todo += self.needs(jobs[job])
        return seen

    @staticmethod
    def called(job):
        uses = job.get("uses", "")
        return uses.rsplit("/", 1)[1] if uses.startswith("./.github/workflows/") else None

    def outputs(self, job):
        target = self.called(job)
        if target:
            on = self.files.get(target, {}).get("on", {})
            return set((on.get("workflow_call") or {}).get("outputs") or {})
        return set(job.get("outputs") or {})

    def uploads(self, job, depth=0):
        """The artifact names a job (or the jobs of the workflow it calls) uploads."""
        target = self.called(job)
        if target and depth < 5:
            jobs = self.files.get(target, {}).get("jobs", {})
            return set().union(*[self.uploads(j, depth + 1) for j in jobs.values()])
        return {s["with"]["name"] for s in job.get("steps", []) if s.get("uses", "").startswith("actions/upload-artifact")}

    def callers(self, target):
        for name, data in self.files.items():
            for job_name, job in data["jobs"].items():
                if self.called(job) == target:
                    yield name, job_name, job

    def visible(self, name, job_name, depth=0):
        """[(caller chain, its `with:`, artifacts)] a job can download: its own upstream's, plus that of each call."""
        jobs = self.files[name]["jobs"]
        own = set().union(*[self.uploads(jobs[j]) for j in self.upstream(jobs, job_name)] or [set()])
        calls = list(self.callers(name)) if depth < 5 else []
        if not calls:
            return [("", {}, own)]
        return [(f"{f}/{j}" + (f" < {up}" if up else ""), call.get("with") or {}, own | more)
                for f, j, call in calls for up, _, more in self.visible(f, j, depth + 1)]

    def check(self):
        for name, data in self.files.items():
            for job_name, job in data["jobs"].items():
                self.job(name, data, job_name, job)
            self.publishing(name, data)
        # The two are found by what they are: a rename must not switch their checks off.
        writers = [f"{name} {job}" for name, data in self.files.items() for job in self.publishers(data["jobs"])]
        if "release.yml" in self.files:
            if not self.publishers(self.files["release.yml"]["jobs"]):
                self.fault("release.yml", "no job publishes the GitHub Release")
            if len(writers) > 1:
                self.fault("release.yml", "more than one job writes a release: " + ", ".join(writers))
            for name in {"release.yml"} | {self.called(job) for job in self.files["release.yml"]["jobs"].values()}:
                self.gates(name, self.files.get(name, {}).get("jobs", {}))
        if "ci-success" in self.files.get("CI.yml", {}).get("jobs", {}):
            self.gate(self.files["CI.yml"]["jobs"])
        elif "CI.yml" in self.files:
            self.fault("CI.yml", "has no job `ci-success`, the required check")
        if "texlive-compat.yml" in self.files:
            self.suite("texlive-compat.yml", self.files["texlive-compat.yml"]["jobs"])
        for setup, wheres in self.texlive.items():
            self.link(", ".join(wheres), f"sets up TeX Live {setup[0]}, {len(setup[1])} packages")
        if len(self.texlive) > 1:
            self.fault("setup-texlive-action", "different version or packages: "
                       + " | ".join(", ".join(w) for w in self.texlive.values()))
        return self.faults

    def results(self, name, where, job_name, job):
        """What a status function in `if:` takes over from the implicit `success()`, and what a release must keep."""
        condition = str(job.get("if", ""))
        named = STATUS.search(condition)
        # (`verify-images` runs whatever `containers` did: it finds that no image was built.)
        if named and name == "release.yml" and job_name != "verify-images":
            jobs = self.files[name]["jobs"]
            read = {need for need in self.needs(job) if f"needs.{need}.result" in condition}
            # A job above one whose result is read is covered by it (`containers`: `prepare` by `release`).
            covered = read.union(*[self.upstream(jobs, need) for need in read if need in jobs])
            for need in self.needs(job):
                self.link(where, f"decides on needs.{need}.result")
                if need not in covered:
                    self.fault(where, f"runs whatever `{need}` did: its `if:` has a status function and names no needs.{need}.result")
        steps = job.get("steps", [])
        if any((s.get("with") or {}).get("name") == "embedded-dumps" for s in steps
               if s.get("uses", "").startswith("actions/download-artifact")):
            self.link(where, "checks the embedded dumps it downloads")
            if not any(re.search(r"release_dumps\.sh verify", s.get("run", "")) for s in steps):
                self.fault(where, "downloads `embedded-dumps` and never runs `release_dumps.sh verify`")
        if name == "release.yml" and job_name in ("containers", "verify-images") and not named:
            self.fault(where, "has no status function in its `if:`: a skipped job above it skips it (0.8.0)")
        if name == "release.yml" and self.called(job) == "CI.yml" and not (job.get("with") or {}).get("dumps_artifact"):
            self.fault(where, "does not pass `dumps_artifact`: the suite would not run on the dumps the release embeds")
        if name == "release.yml" and self.called(job) == "windows-ci-manual-trigger.yml" \
                and (job.get("with") or {}).get("require_guards") is not True:
            self.fault(where, "does not pass `require_guards: true`: on a tag every Windows test would be skipped, and the call succeed")

    def gates(self, name, jobs):
        """In release.yml and what it calls, a step that fails stops its job. Report-only: a build leg's check with TeX."""
        for job_name, job in jobs.items():
            leg = any("make_release.sh" in step.get("run", "") for step in job.get("steps", []))
            for step in job.get("steps", []):
                where, run = f"{name} {job_name}", step.get("run", "")
                shown = f"step `{step.get('name', step.get('uses'))}`"
                if step.get("continue-on-error"):
                    if not (leg and re.search(r'artifact_check\.sh .*"\s+tex\b', run)):
                        self.fault(where, f"{shown} reports success when it fails: `continue-on-error`")
                    continue
                for line in self.commands(step):
                    if not GATE.search(line) or line.lstrip().startswith("#"):
                        continue
                    self.link(where, f"stops when `{GATE.search(line)[0]}` fails")
                    bare = re.sub(r""""[^"]*"|'[^']*'""", "X", line)
                    if "set +e" in run or not re.fullmatch(r"\s*(?:docker run [^|;&]* )?(?:bash |python3 -I )?tools/\w+\.(?:sh|py)[^|;&]*", bare):
                        self.fault(where, f"{shown} may go on when `{GATE.search(line)[0]}` fails: it is to be a command of its own")

    def runs(self, jobs, name, results, context):
        """Whether a job starts, its needs having ended in `results`. Without a status function `if:` is under an
        implicit `success()`, false below a job that did not succeed."""
        condition = str(jobs[name].get("if", "success()"))
        context = {**context, "success()": all(results.get(job) == "success" for job in self.upstream(jobs, name)),
                   "always()": True, "cancelled()": context.get("cancelled()", False),
                   **{f"needs.{job}.result": results.get(job) for job in self.needs(jobs[name])}}
        started = bool(Expression(condition, context).value())
        return started and (context["success()"] if not STATUS.search(condition) else True)

    def outcome(self, jobs, context):
        """Each job's result in a run where nothing fails: `success`, or `skipped` by its own condition."""
        results = {}
        while len(results) < len(jobs):
            ready = [job for job in jobs if job not in results and all(need in results for need in self.needs(jobs[job]))]
            if not ready:
                raise ValueError("a `needs:` names no job, or the jobs wait for each other")
            for job in ready:
                results[job] = "success" if self.runs(jobs, job, results, context) else "skipped"
        return results

    @staticmethod
    def commands(step):
        return re.sub(r"\\\n\s*", " ", step.get("run", "")).splitlines()

    def publishes(self, step):
        """Whether a step writes a release: the action, `gh release`, or `gh api …releases…` with a method that writes, or
        with fields and no method (a POST). `generate-notes` creates nothing."""
        for line in self.commands(step):
            if re.search(r"\bgh release (?:create|upload|edit|delete)", line):
                return True
            if re.search(r"\bgh api\b.*\breleases\b(?!/generate-notes)", line):
                method = re.search(r"\s(?:-X|--method)[ =]?\W?(\w+)", line)
                if method[1].upper() != "GET" if method else re.search(r"\s(?:-[fF]|--(?:raw-)?field|--input)", line):
                    return True
        return step.get("uses", "").startswith("softprops/action-gh-release")

    def publishers(self, jobs):
        """{job: the places of its steps that publish}"""
        places = {name: [i for i, step in enumerate(job.get("steps", [])) if self.publishes(step)] for name, job in jobs.items()}
        return {name: at for name, at in places.items() if at}

    def publishing(self, name, data):
        """The job that publishes the GitHub Release waits for every job of its file, publishes only when each of them
        is good, only on a pushed tag, and only the files the build legs made and checked; it builds nothing."""
        jobs = data["jobs"]
        for job_name, at in self.publishers(jobs).items():
            job, where = jobs[job_name], f"{name} {job_name}"
            steps = job["steps"]
            below = {other for other in jobs if job_name in self.upstream(jobs, other)}
            missing = [other for other in jobs if other not in below | {job_name} | set(self.needs(job))]
            for other in missing:
                self.fault(where, f"publishes without waiting for `{other}`: not in its `needs:`")
            for step in steps:
                if BUILDS.search(step.get("run", "")) or "rust-toolchain" in step.get("uses", ""):
                    self.fault(where, f"builds (`{step.get('name', step.get('uses'))}`): the build legs' files are what it publishes")
            for other, spec in [("the workflow", data)] + list(jobs.items()):
                if other != job_name and (spec.get("permissions") or {}).get("contents") == "write":
                    self.fault(where, f"{other} also holds `contents: write`")
            sums = [i for i, step in enumerate(steps) if "release_assets.sh" in step.get("run", "") and "if" not in step]
            listed = f"steps.{steps[sums[0]].get('id')}.outputs.files" if sums else None
            if not sums or sums[0] > at[0] or listed not in str((steps[at[0]].get("with") or {}).get("files")):
                self.fault(where, "publishes files other than the ones tools/release_assets.sh checks against their sums")
            for step in steps[sums[0] + 1:at[0]] if sums else []:
                if "release_notes_details.sh" not in step.get("run", ""):
                    self.fault(where, f"runs `{step.get('name', step.get('uses'))}` between the sums and the publish step: "
                                      "the published bytes may not be the checked ones")
            self.legs(name, jobs, where, self.downloads(job))
            if not missing:
                self.decisions(where, data, job_name, below, [steps[i] for i in at])

    def downloads(self, job):
        return {(s.get("with") or {}).get("name") for s in job.get("steps", [])
                if s.get("uses", "").startswith("actions/download-artifact")}

    def legs(self, name, jobs, where, collected):
        """A build leg checks what it built before it uploads it, and the publishing job collects it."""
        for leg, job in jobs.items():
            steps = job.get("steps", [])
            built = [i for i, s in enumerate(steps) if "make_release.sh" in s.get("run", "")]
            if not built:
                continue
            sent = [i for i, s in enumerate(steps) if s.get("uses", "").startswith("actions/upload-artifact")]
            between = [s for s in steps[built[0]:sent[0] if sent else built[0]] if "artifact_check.sh" in s.get("run", "")]
            self.link(f"{name} {leg}", "checks its artifact before it uploads it")
            if not any(re.search(r"\bnotex\b", s["run"]) and not s.get("continue-on-error") and "if" not in s for s in between):
                self.fault(f"{name} {leg}", "uploads an artifact that no `artifact_check.sh … notex` step passed")
            if str(job.get("runs-on")).startswith("ubuntu") and not any(re.search(r'"\s+tex\b', s["run"]) for s in between):
                self.fault(f"{name} {leg}", "runs no `artifact_check.sh … tex` on its artifact")
            for artifact in self.uploads(job) - collected:
                self.fault(where, f"does not collect `{artifact}`, which {leg} built")

    def decisions(self, where, data, job_name, below, publish):
        jobs, on = data["jobs"], data["on"]
        for tag, reuse in (("1.2.3", ""), ("1.2.3", "true"), ("1.2.3-rc1", "")):
            events = [("push", {"github.event_name": "push", "github.ref_name": tag})]
            if "workflow_dispatch" in on:
                events.append(("rehearsal", {"github.event_name": "workflow_dispatch", "github.ref_name": "main",
                                             "inputs.tag": tag}))
                events.append(("rehearsal from the tag", {**events[1][1], "github.ref_name": tag}))
            for event, context in events:
                context["needs.prepare.outputs.skip_tests"] = reuse
                shown = f"{event} of {tag}{', reusing its RC' if reuse else ''}"
                try:
                    good = self.outcome(jobs, context)
                    if good[job_name] != "success":
                        self.fault(where, f"does not run on a {shown} where every job is good")
                    if self.runs(jobs, job_name, good, {**context, "cancelled()": True}):
                        self.fault(where, f"runs in a cancelled run ({shown})")
                    for need in self.needs(jobs[job_name]):
                        self.link(where, f"decides on {need} ({shown})")
                        # A failed job with `continue-on-error` reports `success`: an RC's may, a final's may not.
                        if self.fill(jobs[need].get("continue-on-error", False), context) == "true":
                            if "-" not in tag:
                                self.fault(where, f"{need} reports success when it fails: `continue-on-error` ({shown})")
                            continue
                        for bad in BAD:
                            if bad != good[need] and self.runs(jobs, job_name, {**good, need: bad}, context):
                                self.fault(where, f"publishes with {need} = {bad} ({shown})")
                    for step in publish:
                        if bool(Expression(step.get("if", "true"), context).value()) != (event == "push"):
                            self.fault(where, f"step `{step.get('name')}` {'publishes on' if event != 'push' else 'is off on'} a {shown}")
                        for key, wanted in {"tag_name": tag, "draft": "-" in tag, "prerelease": "-" in tag}.items():
                            got = self.fill((step.get("with") or {}).get(key), context)
                            if event == "push" and got != self.shown(wanted):
                                self.fault(where, f"publishes with `{key}: {got}` on a {shown}")
                    # The images: a final's, and nothing else's.
                    final = event == "push" and "-" not in tag
                    for job in sorted(below):
                        if (good[job] == "success") != final:
                            self.fault(where, f"`{job}`, below it, {'does not run' if final else 'runs'} on a {shown}")
                except ValueError as error:
                    self.fault(where, f"{error} ({shown})")
                    return

    def gate(self, jobs):
        """CI.yml's required check, run on each result of each job it reads. In a release's call (`full: true`) a skipped
        job fails it unless its own condition is off there; elsewhere a skip passes."""
        where, job = "CI.yml ci-success", jobs["ci-success"]
        needs, step = self.needs(job), job["steps"][-1]
        context = {"github.event_name": "push", "inputs.full": True, "github.event.pull_request.labels.*.name": []}
        for other in sorted(jobs.keys() - {"ci-success"} - NOT_REQUIRED - set(needs)):
            self.fault(where, f"does not wait for `{other}`: not in its `needs:`")
        if re.sub(r"[\s${}]", "", str(job.get("if"))) != "always()":
            self.fault(where, "is skipped, and so counts as passed, when a job it waits for fails: its `if:` must be `always()`")
        for need in needs:
            if jobs.get(need, {}).get("continue-on-error"):
                self.fault(where, f"{need} reports success when it fails: `continue-on-error`")

        def passes(results, full):
            values = {"inputs.full": full, "needs": {need: {"result": results[need], "outputs": {}} for need in needs},
                      **{f"needs.{need}.result": results[need] for need in needs}}
            given = {"PATH": os.environ["PATH"], **{key: self.fill(text, values) for key, text in (step.get("env") or {}).items()}}
            return subprocess.run(["bash", "-e", "-c", self.fill(step["run"], values)], env=given, capture_output=True).returncode == 0

        try:
            for key, value in (jobs["changes"].get("outputs") or {}).items():
                context[f"needs.changes.outputs.{key}"] = Expression(value, context).value()
            good = self.outcome(jobs, context)
            for full in (True, None):
                shown = "in a release's call" if full else "outside a release"
                base = {need: good[need] if full else "success" for need in needs}
                if not passes(base, full):
                    self.fault(where, f"fails {shown} where every job is good")
                for need in needs:
                    for bad in BAD:
                        self.link(where, f"reads {need} = {bad} {shown}")
                        wanted = bad == "skipped" and (not full or good[need] == "skipped")
                        if passes({**base, need: bad}, full) != wanted:
                            self.fault(where, f"{'fails' if wanted else 'passes'} {shown} with {need} = {bad}")
        except ValueError as error:
            self.fault(where, str(error))

    def suite(self, name, jobs):
        """The full suite on the years CI.yml leaves out: a leg per year and share, and a report for each of those years,
        weekly and where `full_suite` asks for it; the report also when a leg failed, or the year would go unread."""
        def running(script):
            return [job for job, spec in jobs.items() if any(script in line for s in spec.get("steps", []) for line in self.commands(s))]
        legs, reports, builds = running("tools/texlive_suite.sh"), running("texlive_suite_report.py check"), running("nextest archive")
        if not (len(legs) == len(reports) == len(builds) == 1):
            self.fault(name, f"runs the full suite in {len(builds)} build, {len(legs)} leg and {len(reports)} report jobs, not one of each")
            return
        leg, report, build = legs[0], reports[0], builds[0]
        years = [sorted((jobs[job].get("strategy") or {}).get("matrix", {}).get("year", [])) for job in (leg, report)]
        self.link(f"{name} {report}", f"reports the years {leg} runs: {years[0]}")
        if not years[0] or years[0] != years[1]:
            self.fault(f"{name} {report}", f"reports the years {years[1]}; `{leg}` runs {years[0]}")
        if not (jobs[build].get("env") or {}).get("KPSEWHICH"):
            self.fault(f"{name} {build}", "sets no KPSEWHICH: the tests that need a TeX Live would be compiled as ignored")
        for shown, event, full, wanted in (("weekly", "schedule", None, True), ("in a release", "push", False, False),
                                           ("in a rehearsal", "workflow_dispatch", False, False),
                                           ("with `full_suite`", "push", True, True)):
            context = {"github.event_name": event, "inputs.full_suite": full}
            try:
                good = self.outcome(jobs, context)
                for job in (build, leg, report):
                    self.link(f"{name} {job}", f"{'runs' if wanted else 'is off'} {shown}")
                    if (good[job] == "success") != wanted:
                        self.fault(f"{name} {job}", f"{'does not run' if wanted else 'runs'} {shown}")
                if wanted and not self.runs(jobs, report, {**good, leg: "failure"}, context):
                    self.fault(f"{name} {report}", f"does not run {shown} when `{leg}` failed")
            except ValueError as error:
                self.fault(name, f"{error} ({shown})")

    @staticmethod
    def shown(value):
        return "" if value is None else str(value).lower() if isinstance(value, bool) else str(value)

    def fill(self, text, context):
        """A YAML value as GitHub passes it on, each `${{ }}` in it evaluated."""
        return re.sub(r"\$\{\{(.*?)\}\}", lambda m: self.shown(Expression(m[1], context).value()), self.shown(text), flags=re.S)

    def job(self, name, data, job_name, job):
        where, jobs = f"{name} {job_name}", data["jobs"]
        self.results(name, where, job_name, job)
        for need in self.needs(job):
            self.link(where, f"needs {need}")
            if need not in jobs:
                self.fault(where, f"needs `{need}`, which is no job of this file")
        # A workflow-level `env`/`concurrency` and a job's `outputs` hold expressions too.
        text = yaml.safe_dump({k: v for k, v in job.items()}, width=10**9)
        for need, kind, output in sorted(set(re.findall(r"needs\.([\w-]+)\.(outputs|result)(?:\.([\w-]+))?", text))):
            self.link(where, f"reads needs.{need}.{kind}{'.' + output if output else ''}")
            if need not in self.needs(job):
                self.fault(where, f"reads needs.{need}, which is not in its `needs:`")
            elif kind == "outputs" and need in jobs and output not in self.outputs(jobs[need]):
                self.fault(where, f"reads needs.{need}.outputs.{output}, which that job does not declare")
        declared = set()
        for event in ("workflow_call", "workflow_dispatch"):
            declared |= set(((data["on"].get(event) or {}).get("inputs")) or {})
        for used in sorted(set(re.findall(r"(?<![\w.])inputs\.([\w-]+)", text))):
            self.link(where, f"reads inputs.{used}")
            if used not in declared:
                self.fault(where, f"reads inputs.{used}, which the file does not declare")
        target = self.called(job)
        if target:
            self.call(where, target, job, data)
        ids = set()
        for step in job.get("steps", []):
            body = yaml.safe_dump(step, width=10**9)
            for used in sorted(set(re.findall(r"(?<![\w.])steps\.([\w-]+)", body))):
                self.link(where, f"reads steps.{used}")
                if used not in ids:
                    self.fault(where, f"step `{step.get('name', step.get('uses'))}` reads steps.{used}, no earlier step's id")
            ids |= {step.get("id")}
            self.step(where, name, job_name, step)
        for used in set(re.findall(r"steps\.([\w-]+)\.", yaml.safe_dump(job.get("outputs") or {}, width=10**9))):
            if used not in ids:
                self.fault(where, f"its outputs read steps.{used}, no step's id")

    def step(self, where, name, job_name, step):
        run = step.get("run", "")
        for expression in re.findall(r"\$\{\{(.*?)\}\}", run, re.S):
            if USER_TEXT.search(expression):
                self.fault(where, f"`run:` splices in `{expression.strip()}`; pass it through `env:`")
        for script in sorted(set(re.findall(r"(?<![\w./-])@?(tools/[\w./-]+\.(?:sh|py|ps1|txt))", run))):
            self.link(where, f"runs {script}")
            if not (self.root / script).is_file():
                self.fault(where, f"{script} does not exist")
        if step.get("uses", "").startswith("TeX-Live/setup-texlive-action"):
            version = str(step["with"].get("version"))
            env = re.fullmatch(r"\$\{\{\s*env\.(\w+)\s*\}\}", version)
            if env:
                version = str((self.files[name].get("env") or {}).get(env[1]))
            setup = (version, tuple(sorted(step["with"]["packages"].split())))
            self.texlive.setdefault(setup, []).append(where)
        if step.get("uses", "").startswith("actions/download-artifact"):
            artifact = (step.get("with") or {}).get("name") or ""
            passed = re.fullmatch(r"\$\{\{\s*inputs\.([\w-]+)\s*\}\}", artifact)
            if not passed and (not artifact or "${{" in artifact):
                self.link(where, f"NOT CHECKED: downloads `{artifact or step['with'].get('pattern')}`")
                return
            for caller, given, artifacts in self.visible(name, job_name):
                wanted = given.get(passed[1]) if passed else artifact
                self.link(where, f"downloads {wanted or artifact}, called by {caller or 'no workflow'}: "
                          + ("uploaded upstream" if wanted in artifacts else "not uploaded upstream"))
                # A caller that does not turn the step's condition on needs no producer: a condition on an input the
                # call leaves out (no call sets one on the workflow's own events) is off.
                switch = re.findall(r"(?<!!)(?<![\w.])inputs\.([\w-]+)", str(step.get("if", "")))
                if any(not given.get(key) for key in switch) or (passed and not wanted):
                    continue
                if wanted not in artifacts:
                    self.fault(where, f"downloads `{wanted}`, which no job it waits for uploads (called by {caller or 'no workflow'})")

    def call(self, where, target, job, data):
        self.link(where, f"calls {target}")
        callee = self.files.get(target)
        if callee is None or "workflow_call" not in callee["on"]:
            self.fault(where, f"calls {target}, which is absent or has no workflow_call trigger")
            return
        inputs = (callee["on"]["workflow_call"] or {}).get("inputs") or {}
        given = job.get("with") or {}
        for key, value in given.items():
            self.link(where, f"passes {key}={value}")
            if key not in inputs:
                self.fault(where, f"passes `{key}` to {target}, which declares no such input")
        for key, spec in inputs.items():
            if spec.get("required") and key not in given:
                self.fault(where, f"does not pass `{key}`, which {target} requires")
        if where.startswith("release.yml "):
            # The one matrix a condition reads is Windows CI's, whose `guards` part may fail outside a release.
            context = {"matrix.part": "guards", **{f"inputs.{key}": value for key, value in given.items()}}
            for name, called in callee["jobs"].items():
                if self.fill(called.get("continue-on-error", False), context) == "true":
                    self.fault(where, f"{target} {name} reports success when it fails: `continue-on-error`")
        # A called workflow may only narrow the token its caller hands it.
        grant = job.get("permissions", data.get("permissions"))
        asks = [callee.get("permissions")] + [j.get("permissions") for j in callee["jobs"].values()]
        for ask in asks:
            for scope, level in (ask or {}).items():
                self.link(where, f"{target} asks {scope}: {level}")
                if grant is not None and RANK[grant.get(scope, "none")] < RANK[level]:
                    self.fault(where, f"{target} asks `{scope}: {level}`; the call grants `{grant.get(scope, 'none')}`")


def main():
    args = [a for a in sys.argv[1:] if a != "-v"]
    folder = args[0] if args else Path(__file__).resolve().parent.parent / ".github" / "workflows"
    checker = Checker(folder, "-v" in sys.argv[1:])
    for fault in checker.check():
        print(f"FAIL {fault}")
    print(f"check_workflows: {len(checker.files)} workflows, {checker.links} links checked, {len(checker.faults)} faults")
    return 1 if checker.faults or not checker.files else 0


if __name__ == "__main__":
    sys.exit(main())
