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

Prints one line per fault and exits 1 on any. `-v` lists each link checked. Needs PyYAML. It reads `${{ }}` with
regular expressions and computed artifact names not at all (`-v` lists those): it is a net for typos, not a replacement
for a run.
"""
import re
import sys
from pathlib import Path

import yaml

USER_TEXT = re.compile(r"github\.(ref_name|head_ref|ref\b|event\.(?!inputs\.latest)[\w.]*(title|body|ref|name|tag_name|message)\b)"
                       r"|inputs\.(ref|tag)\b")
RANK = {"none": 0, "read": 1, "write": 2}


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
        for setup, wheres in self.texlive.items():
            self.link(", ".join(wheres), f"sets up TeX Live {setup[0]}, {len(setup[1])} packages")
        if len(self.texlive) > 1:
            self.fault("setup-texlive-action", "different version or packages: "
                       + " | ".join(", ".join(w) for w in self.texlive.values()))
        return self.faults

    def results(self, name, where, job_name, job):
        """What a status function in `if:` takes over from the implicit `success()`, and what a release must keep."""
        condition = str(job.get("if", ""))
        named = re.search(r"\b(?:always|cancelled|failure|success)\(\)", condition)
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
