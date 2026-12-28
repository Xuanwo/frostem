#!/usr/bin/env python3
"""Deterministic real-git tests for scripts/sync_from_snowball.py."""

from __future__ import annotations

import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[1]
SYNC_SCRIPT = REPO_ROOT / "scripts" / "sync_from_snowball.py"

BASE_FILES = {
    "algorithms/english.sbl": "english rules v1\n",
    "algorithms/lovins.sbl": "lovins rules v1\n",
    "rust/src/snowball/among.rs": "// among v1\n",
    "rust/src/snowball/snowball_env.rs": "// env v1\n",
    "rust/src/snowball/algorithms/mod.rs": "// upstream algorithms module\n",
    "libstemmer/modules.txt": "english stemmer en,eng\nlovins stemmer lovins\n",
    "COPYING": "license v1\n",
    "README": "fixture release\n",
    "Makefile": "snowball:\n\tcp snowball.in snowball\n\tchmod +x snowball\n",
    "snowball.in": (
        "#!/bin/sh\n"
        'name=$(basename "$1" .sbl)\n'
        'printf \'// generated from %s at %s\\n\' "$name" "$(cat COMMIT_MARKER)" > "$4"\n'
    ),
}

GIT_ENV = {
    **os.environ,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_CONFIG_GLOBAL": os.devnull,
    "GIT_AUTHOR_NAME": "Frostem Test",
    "GIT_AUTHOR_EMAIL": "frostem-test@example.invalid",
    "GIT_COMMITTER_NAME": "Frostem Test",
    "GIT_COMMITTER_EMAIL": "frostem-test@example.invalid",
}


def git(cwd: Path, *args: str, check: bool = True, env: dict[str, str] | None = None):
    run_env = {**GIT_ENV, **(env or {})}
    r = subprocess.run(
        ["git", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false", *args],
        cwd=cwd,
        env=run_env,
        text=True,
        capture_output=True,
    )
    if check and r.returncode != 0:
        raise AssertionError(f"git {' '.join(args)} failed:\n{r.stdout}\n{r.stderr}")
    return r


def file_hash(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def toml_pin_text(commit: str, version: str) -> str:
    return (
        f'commit = "{commit}"\n'
        'commit_time = "2027-01-01T00:00:00+00:00"\n'
        'describe = "old"\n'
        f'version = "{version}"\n'
    )


def make_project(path: Path, pin: str | None, version: str = "1.20260101.0",
                 pin_text: str | None = None) -> Path:
    (path / "scripts").mkdir(parents=True, exist_ok=True)
    shutil.copy2(SYNC_SCRIPT, path / "scripts/sync_from_snowball.py")
    (path / "src/algorithms").mkdir(parents=True, exist_ok=True)
    for rel in ("src/among.rs", "src/snowball_env.rs", "src/algorithms/mod.rs",
                "src/dispatch.rs", "src/algorithm.rs"):
        (path / rel).write_text("// old\n", encoding="utf-8")
    (path / "Cargo.toml").write_text(
        f'[package]\nname = "frostem"\nversion = "{version}"\n'
        'description = "fixture"\n\n# AUTO-FEATURES-BEGIN\ndefault = ["all"]\n'
        "all = []\n# AUTO-FEATURES-END\n",
        encoding="utf-8",
    )
    if pin_text is not None:
        (path / "upstream-pin.toml").write_text(pin_text, encoding="utf-8")
    elif pin is not None:
        (path / "upstream-pin.toml").write_text(
            toml_pin_text(pin, version), encoding="utf-8"
        )
    return path


def run_sync(project: Path, *args: str):
    env = {**os.environ, "PYTHONDONTWRITEBYTECODE": "1"}
    return subprocess.run(
        [sys.executable, str(project / "scripts/sync_from_snowball.py"), *args],
        cwd=project,
        env=env,
        text=True,
        capture_output=True,
    )


def read_pin(project: Path) -> dict[str, str]:
    return tomllib.loads((project / "upstream-pin.toml").read_text(encoding="utf-8"))


def read_version(project: Path) -> str:
    return tomllib.loads((project / "Cargo.toml").read_text(encoding="utf-8"))[
        "package"
    ]["version"]


class Fixture:
    def __init__(self, root: Path):
        root.mkdir(parents=True, exist_ok=True)
        self.root, self.work = root, root / "upstream"
        self.origin = root / "origin.git"
        git(root, "init", "-q", "-b", "main", str(self.work))
        self.base = self.commit("base", files=BASE_FILES)
        git(root, "init", "-q", "--bare", str(self.origin))
        git(self.origin, "symbolic-ref", "HEAD", "refs/heads/main")
        git(self.work, "remote", "add", "origin", str(self.origin))

    def commit(self, marker: str, *, date: str = "2027-01-01T00:00:00+00:00",
               files: dict[str, str] | None = None) -> str:
        for rel, content in (files or {"README": marker + "\n"}).items():
            path = self.work / rel
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding="utf-8")
        (self.work / "COMMIT_MARKER").write_text(marker + "\n", encoding="utf-8")
        git(self.work, "add", "-A")
        git(self.work, "commit", "-q", "-m", marker,
            env={"GIT_AUTHOR_DATE": date, "GIT_COMMITTER_DATE": date})
        return git(self.work, "rev-parse", "HEAD").stdout.strip()

    def tag(self, name: str, commit: str, *, annotated: bool = False) -> None:
        if annotated:
            git(self.work, "tag", "-a", name, "-m", name, commit)
        else:
            git(self.work, "tag", name, commit)

    def publish(self) -> None:
        git(self.work, "push", "-q", "--force", "origin", "main")
        git(self.work, "push", "-q", "--force", "--tags", "origin")

    def clone(self, name: str = "checkout", *, shallow: bool = False) -> Path:
        path = self.root / name
        args = ["clone", "-q"]
        if shallow:
            args += ["--depth", "1", "--branch", "main", f"file://{self.origin}"]
        else:
            args += [str(self.origin)]
        git(self.root, *args, str(path))
        return path


class SyncScriptTests(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory(prefix="frostem-sync-test-")
        self.addCleanup(self._tmp.cleanup)
        self.root = Path(self._tmp.name)
        self._out = 0

    def sync(self, project: Path, *args: str):
        self._out += 1
        out = self.root / f"out{self._out}"
        res = run_sync(project, "--output-file", str(out), *args)
        parsed = None
        if out.exists():
            parsed = dict(
                line.split("=", 1)
                for line in out.read_text(encoding="utf-8").splitlines()
            )
        return res, parsed

    def sync_ok(self, project: Path, *args: str):
        res, out = self.sync(project, *args)
        self.assertEqual(res.returncode, 0, res.stderr)
        return res, out

    def test_numeric_tags_outputs_noops_force_and_no_main_fallback(self) -> None:
        fx = Fixture(self.root / "fx")
        a = fx.commit("A", date="2027-01-02T00:00:00+00:00")
        fx.tag("v3.2.1", a)
        b = fx.commit("B", date="2027-01-03T00:00:00+00:00")
        c = fx.commit("C", date="2027-01-04T00:00:00+00:00")
        fx.tag("v3.3.0", c)
        fx.tag("v3.10.0", c, annotated=True)
        fx.tag("v4.0.0-rc1", c, annotated=True)
        git(fx.work, "checkout", "-q", "-b", "side", a)
        d = fx.commit("D", date="2027-01-05T00:00:00+00:00")
        fx.tag("v3.11.0", d)
        git(fx.work, "checkout", "-q", "main")
        fx.publish()

        project = make_project(self.root / "p1", b)
        cache = project / ".snowball-src"
        git(project, "init", "-q", str(cache))
        git(cache, "remote", "add", "origin", str(fx.origin))

        _, out = self.sync_ok(project)
        self.assertEqual(out, {"changed": "true", "upstream": c, "previous_upstream": b})
        pin = read_pin(project)
        self.assertEqual((pin["commit"], pin["describe"]), (c, "v3.10.0"))
        self.assertEqual(git(cache, "rev-parse", "HEAD").stdout.strip(), c)
        self.assertIn("// generated from english at C",
                      (project / "src/algorithms/english_stemmer.rs").read_text())

        # Equal pin no-ops even when untagged main advances; force stays on the tag.
        m = fx.commit("M", date="2027-01-06T00:00:00+00:00")
        fx.publish()
        before = {rel: file_hash(project / rel) for rel in ("Cargo.toml", "upstream-pin.toml")}
        _, out = self.sync_ok(project)
        self.assertEqual(out, {"changed": "false", "upstream": c, "previous_upstream": c})
        self.assertEqual(before, {rel: file_hash(project / rel) for rel in before})
        version_before = read_version(project)
        _, out = self.sync_ok(project, "--force")
        self.assertEqual((out["changed"], out["upstream"]), ("true", c))
        self.assertEqual(read_pin(project)["commit"], c)
        self.assertNotEqual(read_version(project), version_before)
        self.assertIn("// generated from english at C",
                      (project / "src/algorithms/english_stemmer.rs").read_text())

        # Pin ahead of every stable tag: force still refuses to roll back.
        (project / "upstream-pin.toml").write_text(
            toml_pin_text(m, read_version(project)), encoding="utf-8"
        )
        _, out = self.sync_ok(project, "--force")
        self.assertEqual(out, {"changed": "false", "upstream": "", "previous_upstream": m})
        self.assertEqual(read_pin(project)["commit"], m)

        # Only a missing pin bootstraps from the highest numeric stable tag.
        project2 = make_project(self.root / "p2", None)
        _, out = self.sync_ok(project2, "--snowball-dir", str(cache))
        self.assertEqual(out, {"changed": "true", "upstream": d, "previous_upstream": ""})
        self.assertEqual(read_pin(project2)["describe"], "v3.11.0")

    def test_pin_toml_validation_and_single_quoted_pin(self) -> None:
        fx = Fixture(self.root / "fx")
        fx.tag("v3.2.1", fx.base)
        fx.publish()
        checkout = fx.clone()

        valid = (
            f"# alternate quoting\ncommit = '{fx.base}'\n"
            "commit_time = '2027-01-01T00:00:00+00:00'\n"
            "describe = 'v3.2.1'\nversion = '1.20260101.0'\n"
        )
        project = make_project(self.root / "valid", None, pin_text=valid)
        _, out = self.sync_ok(project, "--snowball-dir", str(checkout))
        self.assertEqual(out, {"changed": "false", "upstream": fx.base, "previous_upstream": fx.base})
        self.assertEqual((project / "upstream-pin.toml").read_text(), valid)

        for i, pin_text in enumerate([
            'commit = ""\nversion = "1.20260101.0"\n',
            "commit = '  '\nversion = \"1.20260101.0\"\n",
            'version = "1.20260101.0"\n',
            'commit = "abc"\nversion = "1.20260101.0"\n',
            "commit = [\n",
        ]):
            bad = make_project(self.root / f"bad{i}", None, pin_text=pin_text)
            res, out = self.sync(bad, "--snowball-dir", str(checkout))
            self.assertNotEqual(res.returncode, 0, pin_text)
            self.assertIn("upstream-pin.toml", res.stderr)
            self.assertIsNone(out)
            self.assertEqual((bad / "upstream-pin.toml").read_text(), pin_text)

    def test_errors_shallow_caller_files_and_dirty_refusal(self) -> None:
        fx = Fixture(self.root / "fx")
        fx.tag("v3.2.1", fx.base)
        fx.commit("B")
        fx.publish()
        checkout = fx.clone()

        res, out = self.sync(make_project(self.root / "missing", "1" * 40),
                             "--snowball-dir", str(checkout))
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("failed to fetch Snowball commit", res.stderr)
        self.assertIsNone(out)

        git(checkout, "remote", "set-url", "origin", str(self.root / "missing.git"))
        res, _ = self.sync(make_project(self.root / "broken", fx.base),
                          "--snowball-dir", str(checkout))
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("failed to fetch Snowball release tags", res.stderr)

        fx2 = Fixture(self.root / "fx2")
        c = fx2.commit("C", date="2027-02-03T04:05:06+02:00",
                       files={"algorithms/english.sbl": "english rules v2\n"})
        fx2.tag("v3.3.0", c, annotated=True)
        fx2.publish()
        shallow = fx2.clone(shallow=True)
        _, out = self.sync_ok(make_project(self.root / "p-shallow", fx2.base),
                              "--snowball-dir", str(shallow))
        self.assertEqual(out, {"changed": "true", "upstream": c, "previous_upstream": fx2.base})
        self.assertEqual(
            git(shallow, "rev-parse", "--is-shallow-repository").stdout.strip(), "false"
        )

        # Caller-owned files and stale stemmers in --snowball-dir survive but
        # never become generated code or Cargo features.
        alg_dir = shallow / "rust/src/snowball/algorithms"
        extra, stale = alg_dir / "extra_stemmer.rs", alg_dir / "english_stemmer.rs"
        extra.write_text("caller owned\n", encoding="utf-8")
        stale.write_text("// stale\n", encoding="utf-8")
        extra_sbl = shallow / "algorithms/extra.sbl"
        extra_sbl_content = (shallow / "algorithms/english.sbl").read_text()
        extra_sbl.write_text(extra_sbl_content, encoding="utf-8")
        d = fx2.commit("D")
        fx2.tag("v3.4.0", d)
        fx2.publish()
        project3 = make_project(self.root / "p-extra", c)
        _, out = self.sync_ok(project3, "--snowball-dir", str(shallow))
        self.assertEqual(out["upstream"], d)
        self.assertEqual(extra.read_text(encoding="utf-8"), "caller owned\n")
        self.assertEqual(stale.read_text(encoding="utf-8"), "// stale\n")
        self.assertEqual(extra_sbl.read_text(), extra_sbl_content)
        self.assertEqual(
            sorted(p.name for p in (project3 / "src/algorithms").glob("*_stemmer.rs")),
            ["english_stemmer.rs", "lovins_stemmer.rs"],
        )
        self.assertNotIn("extra", (project3 / "src/algorithms/mod.rs").read_text())
        self.assertNotIn('feature = "extra"', (project3 / "src/dispatch.rs").read_text())
        self.assertNotIn("Extra", (project3 / "src/algorithm.rs").read_text())
        self.assertNotIn("extra = []", (project3 / "Cargo.toml").read_text())
        self.assertIn("// generated from english at D",
                      (project3 / "src/algorithms/english_stemmer.rs").read_text())

        e = fx2.commit("E")
        fx2.tag("v3.5.0", e)
        fx2.publish()
        readme = shallow / "README"
        readme.write_text("local edit\n", encoding="utf-8")
        res, out = self.sync(project3, "--snowball-dir", str(shallow))
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("dirty snowball checkout", res.stderr)
        self.assertEqual(readme.read_text(encoding="utf-8"), "local edit\n")
        self.assertEqual(read_pin(project3)["commit"], d)
        self.assertIsNone(out)
        self.assertEqual(extra.read_text(encoding="utf-8"), "caller owned\n")
        self.assertEqual(extra_sbl.read_text(), extra_sbl_content)

    def test_relative_child_snowball_dir(self) -> None:
        fx = Fixture(self.root / "fx")
        n = fx.commit("N")
        fx.tag("v1.0.0", n)
        fx.publish()
        project = make_project(self.root / "relative", fx.base)
        cache = project / ".snowball-src"
        git(project, "init", "-q", str(cache))
        git(cache, "remote", "add", "origin", str(fx.origin))
        _, out = self.sync_ok(project, "--snowball-dir", ".snowball-src")
        self.assertEqual(out["upstream"], n)
        self.assertEqual(git(cache, "rev-parse", "HEAD").stdout.strip(), n)
        self.assertIn("// generated from english at N",
                      (project / "src/algorithms/english_stemmer.rs").read_text())

    def test_generation_gate_skip_build_and_no_refetch(self) -> None:
        fx = Fixture(self.root / "fx")
        r = fx.base
        n = fx.commit("N", date="2027-02-03T04:05:06+02:00", files={
            "algorithms/english.sbl": "english rules v2\n",
            "rust/src/snowball/among.rs": "// among N\n",
            "rust/src/snowball/snowball_env.rs": "// env N\n",
            "COPYING": "license N\n",
        })
        fx.tag("v4.0.0", n, annotated=True)
        fx.publish()
        checkout = fx.clone()
        git(checkout, "checkout", "-q", "--detach", r)
        project = make_project(self.root / "p1", r, version="1.20260101.5")

        _, out = self.sync_ok(project, "--snowball-dir", str(checkout))
        self.assertEqual(out, {"changed": "true", "upstream": n, "previous_upstream": r})
        pin = read_pin(project)
        self.assertEqual(
            (pin["commit"], pin["commit_time"], pin["describe"], pin["version"]),
            (n, "2027-02-03T04:05:06+02:00", "v4.0.0", "1.20270203.0"),
        )
        self.assertEqual(read_version(project), "1.20270203.0")
        self.assertEqual(git(checkout, "rev-parse", "HEAD").stdout.strip(), n)
        self.assertIn("// among N", (project / "src/among.rs").read_text())
        self.assertIn("license N", (project / "LICENSE-SNOWBALL").read_text())
        stemmer = project / "src/algorithms/english_stemmer.rs"
        self.assertIn("// generated from english at N", stemmer.read_text())

        # skip-build rewrites only the two version fields from the pinned checkout.
        git(checkout, "remote", "set-url", "origin", str(self.root / "missing.git"))
        stemmer_hash = file_hash(stemmer)
        res, _ = self.sync_ok(project, "--skip-build", "--snowball-dir", str(checkout),
                              "--major", "2", "--minor", "20271231", "--patch", "7")
        self.assertEqual(read_version(project), "2.20271231.7")
        pin = read_pin(project)
        self.assertEqual((pin["version"], pin["describe"], pin["commit_time"]),
                         ("2.20271231.7", "v4.0.0", "2027-02-03T04:05:06+02:00"))
        self.assertEqual(file_hash(stemmer), stemmer_hash)

        # Unchanged algorithms keep minor and bump patch.
        git(checkout, "remote", "set-url", "origin", str(fx.origin))
        n2 = fx.commit("N2", date="2027-03-04T05:06:07+00:00")
        fx.tag("v4.0.1", n2)
        fx.publish()
        project2 = make_project(self.root / "p2", n, version="1.20270203.0")
        self.sync_ok(project2, "--snowball-dir", str(checkout))
        pin = read_pin(project2)
        self.assertEqual((pin["commit"], pin["describe"], pin["version"]),
                         (n2, "v4.0.1", "1.20270203.1"))
        self.assertEqual(read_version(project2), "1.20270203.1")


if __name__ == "__main__":
    unittest.main()
