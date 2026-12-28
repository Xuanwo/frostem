#!/usr/bin/env python3
"""Sync frostem sources from official stable Snowball v* release tags.

The newest numeric stable release tag whose commit contains the current pin
(in upstream-pin.toml) is selected. Older, diverged, or untagged main commits
are never used, and there is no fallback to upstream main.

Generates:
  - src/among.rs, src/snowball_env.rs (runtime)
  - src/algorithms/*_stemmer.rs (all .sbl algorithms)
  - src/algorithms/mod.rs
  - src/dispatch.rs
  - Cargo.toml feature block (between AUTO-FEATURES markers)
  - upstream-pin.toml (commit provenance for CI; not a Rust API)

Version policy (shared by local runs and daily CI):
  major  — Rust facade API (left unchanged unless --major)
  minor  — UTC YYYYMMDD of the upstream commit when algorithms/ changed
           relative to upstream-pin.toml; otherwise keep previous minor
  patch  — 0 when algorithms/ changed; previous patch + 1 otherwise
  --major / --minor / --patch override the corresponding component when set
           (CI uses this for API breaks and tag/crates.io collisions)

Usage:
  scripts/sync_from_snowball.py [--snowball-dir DIR] [--force]
    [--output-file PATH] [--major N] [--minor YYYYMMDD] [--patch N]
  scripts/sync_from_snowball.py --skip-build [--snowball-dir DIR]
    [--major N] [--minor YYYYMMDD] [--patch N]
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SNOWBALL_REPO = "https://github.com/snowballstem/snowball.git"
STABLE_TAG_RE = re.compile(r"^v(\d+)\.(\d+)\.(\d+)$")
TAG_REF_PREFIX = "refs/remotes/frostem-tags/"

# Canonical algorithm names come from algorithms/*.sbl (full set, including curiosities).
# modules.txt supplies aliases for Algorithm::from_name.


def run(cmd: list[str], cwd: Path | None = None, check: bool = True) -> subprocess.CompletedProcess:
    print("+", " ".join(cmd), flush=True)
    return subprocess.run(cmd, cwd=cwd, check=check, text=True, capture_output=False)


def to_pascal(algo: str) -> str:
    return "".join(part[:1].upper() + part[1:] for part in algo.split("_") if part)


def parse_modules_aliases(modules_txt: Path) -> dict[str, list[str]]:
    """Map algorithm name -> list of lookup aliases (lowercase)."""
    aliases: dict[str, list[str]] = {}
    if not modules_txt.is_file():
        return aliases
    for line in modules_txt.read_text(encoding="utf-8").splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split()
        if len(parts) < 3:
            continue
        name = parts[0]
        # Third field is comma-separated names; remaining fields ignored for aliases.
        name_field = parts[2]
        names = [n.strip().lower() for n in name_field.split(",") if n.strip()]
        # Always include the algorithm id itself.
        if name.lower() not in names:
            names.insert(0, name.lower())
        aliases[name] = names
    return aliases


def discover_algorithms(repo: Path, commit: str) -> list[str]:
    r = run_git(repo, "ls-tree", f"{commit}:algorithms", check=False)
    if r.returncode != 0:
        raise SystemExit(
            f"failed to list algorithms in Snowball commit {commit}: {r.stderr.strip()}"
        )
    algos: list[str] = []
    for line in r.stdout.splitlines():
        meta, sep, name = line.partition("\t")
        fields = meta.split()
        if (
            sep
            and len(fields) == 3
            and fields[0] in ("100644", "100755")
            and fields[1] == "blob"
            and name.endswith(".sbl")
        ):
            algos.append(name[: -len(".sbl")])
    algos.sort()
    if not algos:
        raise SystemExit(
            f"no tracked top-level algorithms/*.sbl in Snowball commit {commit}"
        )
    return algos


@dataclass(frozen=True)
class StableRelease:
    tag: str
    version: tuple[int, int, int]
    commit: str


@dataclass(frozen=True)
class ReleaseSelection:
    release: StableRelease | None
    status: str  # "newer", "equal", or "none"
    skipped: tuple[tuple[StableRelease, str], ...] = ()


def run_git(
    cwd: Path,
    *args: str,
    check: bool = True,
    echo: bool = False,
) -> subprocess.CompletedProcess[str]:
    cmd = ["git", *args]
    r = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    if echo:
        print("+", " ".join(cmd), file=sys.stderr, flush=True)
        if r.stdout:
            sys.stderr.write(r.stdout)
        if r.stderr:
            sys.stderr.write(r.stderr)
    if check and r.returncode != 0:
        raise SystemExit(
            f"git {' '.join(args)} failed in {cwd} (exit {r.returncode}): {r.stderr.strip()}"
        )
    return r


def is_git_checkout(path: Path) -> bool:
    if not path.is_dir():
        return False
    r = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"],
        cwd=path,
        text=True,
        capture_output=True,
    )
    if r.returncode != 0:
        return False
    return Path(r.stdout.strip()).resolve() == path.resolve()


def is_shallow_repo(repo: Path) -> bool:
    r = run_git(repo, "rev-parse", "--is-shallow-repository", check=False)
    return r.returncode == 0 and r.stdout.strip() == "true"


def ensure_upstream_repo(snowball_dir: Path | None) -> Path:
    if snowball_dir is not None:
        if not is_git_checkout(snowball_dir):
            raise SystemExit(
                f"invalid snowball dir (expected existing git checkout): {snowball_dir}"
            )
        return snowball_dir

    cache = ROOT / ".snowball-src"
    if cache.exists():
        if is_git_checkout(cache):
            return cache
        if not cache.is_dir() or any(cache.iterdir()):
            raise SystemExit(
                f"invalid snowball cache dir (expected git checkout): {cache}"
            )
    else:
        cache.mkdir(parents=True, exist_ok=True)

    run_git(cache, "init", "-q", echo=True)
    run_git(cache, "remote", "add", "origin", SNOWBALL_REPO, echo=True)
    return cache


def existing_upstream_checkout(snowball_dir: Path | None) -> Path:
    repo = snowball_dir if snowball_dir is not None else ROOT / ".snowball-src"
    if not is_git_checkout(repo):
        raise SystemExit(
            f"snowball checkout not found: {repo}; run a normal sync first"
        )
    return repo


def fetch_release_tags(repo: Path) -> None:
    args = ["fetch", "--force", "--prune", "--no-tags"]
    if is_shallow_repo(repo):
        args.append("--unshallow")
    args += ["origin", f"+refs/tags/*:{TAG_REF_PREFIX}*"]
    r = run_git(repo, *args, check=False, echo=True)
    if r.returncode != 0:
        raise SystemExit(
            f"failed to fetch Snowball release tags in {repo}: "
            f"{r.stderr.strip() or f'git exited {r.returncode}'}"
        )


def git_commit_exists(repo: Path, commit: str) -> bool:
    r = run_git(repo, "cat-file", "-e", f"{commit}^{{commit}}", check=False)
    return r.returncode == 0


def ensure_commit_available(repo: Path, commit: str) -> None:
    if git_commit_exists(repo, commit):
        return
    r = run_git(repo, "fetch", "--no-tags", "origin", commit, check=False, echo=True)
    if r.returncode != 0 or not git_commit_exists(repo, commit):
        raise SystemExit(
            f"failed to fetch Snowball commit {commit} from origin: "
            f"{r.stderr.strip() or 'commit not found'}"
        )


def fetch_release_tags_and_pin(repo: Path, pin_commit: str | None) -> None:
    fetch_release_tags(repo)
    if pin_commit:
        ensure_commit_available(repo, pin_commit)


def list_stable_releases(repo: Path) -> list[StableRelease]:
    r = run_git(repo, "for-each-ref", "--format=%(refname)", TAG_REF_PREFIX)
    releases: list[StableRelease] = []
    for ref in r.stdout.splitlines():
        ref = ref.strip()
        tag = ref[len(TAG_REF_PREFIX) :]
        m = STABLE_TAG_RE.fullmatch(tag)
        if not m:
            continue
        peeled = run_git(repo, "rev-parse", "--verify", f"{ref}^{{commit}}", check=False)
        if peeled.returncode != 0:
            raise SystemExit(
                f"Snowball stable tag {tag} does not resolve to a commit: "
                f"{peeled.stderr.strip()}"
            )
        version = (int(m.group(1)), int(m.group(2)), int(m.group(3)))
        releases.append(StableRelease(tag, version, peeled.stdout.strip()))
    if not releases:
        raise SystemExit("no stable Snowball v* release tags found upstream")
    releases.sort(key=lambda release: release.version, reverse=True)
    return releases


def is_ancestor(repo: Path, ancestor: str, descendant: str) -> bool:
    r = run_git(
        repo,
        "merge-base",
        "--is-ancestor",
        ancestor,
        descendant,
        check=False,
    )
    if r.returncode == 0:
        return True
    if r.returncode == 1:
        return False
    raise SystemExit(
        f"cannot determine Snowball ancestry between {ancestor} and {descendant}: "
        f"{r.stderr.strip() or f'git exited {r.returncode}'}"
    )


def select_release(
    repo: Path,
    releases: list[StableRelease],
    pin_commit: str | None,
) -> ReleaseSelection:
    if not pin_commit:
        return ReleaseSelection(release=releases[0], status="newer")

    skipped: list[tuple[StableRelease, str]] = []
    for release in releases:
        if release.commit == pin_commit:
            return ReleaseSelection(release, "equal", tuple(skipped))
        if is_ancestor(repo, pin_commit, release.commit):
            return ReleaseSelection(release, "newer", tuple(skipped))
        reason = "older" if is_ancestor(repo, release.commit, pin_commit) else "diverged"
        skipped.append((release, reason))
    return ReleaseSelection(None, "none", tuple(skipped))


def report_selection(selection: ReleaseSelection, pin_commit: str | None) -> None:
    for release, reason in selection.skipped:
        print(
            f"Skipping Snowball {release.tag} ({release.commit[:12]}): "
            f"{reason} relative to current pin {pin_commit[:12] if pin_commit else '<none>'}",
            file=sys.stderr,
            flush=True,
        )
    selected = selection.release
    if selected is None:
        print(
            "No stable Snowball release contains the current pin; refusing to roll back",
            file=sys.stderr,
            flush=True,
        )
    elif selection.status == "equal":
        print(
            f"Selected Snowball stable release {selected.tag} ({selected.commit}) "
            "matches current pin",
            file=sys.stderr,
            flush=True,
        )
    elif pin_commit:
        print(
            f"Selected Snowball stable release {selected.tag} ({selected.commit}) "
            f"contains current pin {pin_commit[:12]}",
            file=sys.stderr,
            flush=True,
        )
    else:
        print(
            f"Selected Snowball stable release {selected.tag} ({selected.commit}) "
            "with no current pin",
            file=sys.stderr,
            flush=True,
        )


def prepare_release_selection(
    snowball_dir: Path | None, pin_commit: str | None
) -> tuple[Path, ReleaseSelection]:
    repo = ensure_upstream_repo(snowball_dir)
    fetch_release_tags_and_pin(repo, pin_commit)
    releases = list_stable_releases(repo)
    return repo, select_release(repo, releases, pin_commit)


def checkout_exact(repo: Path, commit: str) -> None:
    status = run_git(repo, "status", "--porcelain", "--untracked-files=no")
    if status.stdout.strip():
        raise SystemExit(
            f"refusing to use dirty snowball checkout {repo}; "
            "commit or stash tracked changes first"
        )

    head = run_git(repo, "rev-parse", "--verify", "HEAD", check=False)
    current = head.stdout.strip() if head.returncode == 0 else None
    if current != commit:
        r = run_git(repo, "checkout", "--detach", commit, check=False, echo=True)
        if r.returncode != 0:
            raise SystemExit(
                f"failed to check out Snowball commit {commit} in {repo}: "
                f"{r.stderr.strip()}"
            )

    actual = run_git(repo, "rev-parse", "HEAD").stdout.strip()
    if actual != commit:
        raise SystemExit(
            f"Snowball checkout HEAD is {actual}, expected {commit}; refusing stale checkout"
        )


def git_head_metadata(
    snowball_dir: Path, expected_commit: str, tag: str
) -> tuple[str, str, str]:
    commit = run_git(snowball_dir, "rev-parse", "HEAD").stdout.strip()
    if commit != expected_commit:
        raise SystemExit(
            f"Snowball checkout HEAD is {commit}, expected {expected_commit}"
        )
    commit_time = run_git(
        snowball_dir, "log", "-1", "--format=%cI"
    ).stdout.strip()
    return commit, commit_time, tag


def utc_yyyymmdd(commit_time: str) -> str:
    # Handle trailing Z
    ct = commit_time.replace("Z", "+00:00")
    dt = datetime.fromisoformat(ct)
    if dt.tzinfo is None:
        dt = dt.replace(tzinfo=timezone.utc)
    return dt.astimezone(timezone.utc).strftime("%Y%m%d")


def export_commit_tree(repo: Path, commit: str, dest: Path) -> None:
    archive = dest.parent / "snowball.tar"
    run_git(repo, "archive", "--format=tar", f"--output={archive}", commit, echo=True)
    dest.mkdir(parents=True, exist_ok=True)
    try:
        shutil.unpack_archive(str(archive), str(dest), format="tar")
    finally:
        archive.unlink(missing_ok=True)


def build_and_generate(
    snowball_dir: Path, algorithms: list[str], out_dir: Path
) -> None:
    run(["make", "-B", "snowball", f"-j{os.cpu_count() or 4}"], cwd=snowball_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    snowball_bin = snowball_dir / "snowball"
    for algo in algorithms:
        sbl = snowball_dir / "algorithms" / f"{algo}.sbl"
        out = out_dir / f"{algo}_stemmer.rs"
        run([str(snowball_bin), str(sbl), "-rust", "-o", str(out)], cwd=snowball_dir)


def write_algorithms_mod(algorithms: list[str], dest: Path) -> None:
    lines = [
        "// @generated by scripts/sync_from_snowball.py — DO NOT EDIT",
        "",
    ]
    for algo in algorithms:
        lines.append(f'#[cfg(feature = "{algo}")]')
        lines.append(f"pub mod {algo}_stemmer;")
        lines.append("")
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")


def write_dispatch(algorithms: list[str], dest: Path) -> None:
    lines = [
        "// @generated by scripts/sync_from_snowball.py — DO NOT EDIT",
        "",
        "use crate::algorithm::Algorithm;",
        "use crate::algorithms;",
        "use crate::SnowballEnv;",
        "",
        "pub(crate) type StemFn = fn(&mut SnowballEnv<'_>) -> bool;",
        "",
        "pub(crate) fn stem_fn(algorithm: Algorithm) -> StemFn {",
        "    match algorithm {",
    ]
    for algo in algorithms:
        variant = to_pascal(algo)
        lines.append(f'        #[cfg(feature = "{algo}")]')
        lines.append(
            f"        Algorithm::{variant} => algorithms::{algo}_stemmer::stem,"
        )
    lines.append("    }")
    lines.append("}")
    lines.append("")
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")


def read_variant_order(dest: Path) -> list[str]:
    """Read existing algorithm ids in their checked-in enum declaration order."""
    if not dest.is_file():
        raise SystemExit(f"cannot preserve variant order: missing {dest}")
    text = dest.read_text(encoding="utf-8")
    block = re.search(r"(?ms)^pub enum Algorithm \{\n(.*?)^\}\n", text)
    if block is None:
        raise SystemExit(f"failed to locate Algorithm enum in {dest}")
    order: list[str] = []
    seen: set[str] = set()
    pending: str | None = None
    for line in block.group(1).splitlines():
        if not line.strip() or line.lstrip().startswith("//"):
            continue
        cfg = re.fullmatch(
            r'\s*#\[cfg\(feature = "([^"]+)"\)\]\s*(?://.*)?', line
        )
        if cfg:
            if pending is not None:
                raise SystemExit(
                    f"cfg for {cfg.group(1)!r} before variant for {pending!r} in {dest}"
                )
            pending = cfg.group(1)
            continue
        variant = re.fullmatch(
            r"\s*([A-Z][A-Za-z0-9_]*),\s*(?://.*)?", line
        )
        if variant:
            if pending is None:
                raise SystemExit(f"variant without cfg feature in {dest}: {line!r}")
            if variant.group(1) != to_pascal(pending):
                raise SystemExit(
                    f"variant {variant.group(1)!r} does not match feature "
                    f"{pending!r} in {dest}"
                )
            if pending in seen:
                raise SystemExit(f"duplicate variant feature {pending!r} in {dest}")
            order.append(pending)
            seen.add(pending)
            pending = None
            continue
        raise SystemExit(f"unrecognized Algorithm enum line in {dest}: {line!r}")
    if pending is not None:
        raise SystemExit(f"cfg feature {pending!r} without variant in {dest}")
    return order


def resolve_variant_order(existing: list[str], algorithms: list[str]) -> list[str]:
    """Keep existing declaration order and append newly discovered algorithms."""
    available = set(algorithms)
    ordered: list[str] = []
    seen: set[str] = set()
    for algo in [*existing, *algorithms]:
        if algo in available and algo not in seen:
            ordered.append(algo)
            seen.add(algo)
    return ordered


def write_algorithm_enum(
    algorithms: list[str],
    enum_order: list[str],
    aliases: dict[str, list[str]],
    dest: Path,
) -> None:
    lines = [
        "// @generated by scripts/sync_from_snowball.py — DO NOT EDIT",
        "",
        "/// Snowball stemming algorithm.",
        "///",
        "/// Each variant corresponds to one upstream algorithm id (see",
        "/// [`Self::name`]) and is gated by a Cargo feature of the same",
        "/// snake_case name. With default features (`all`), every variant is",
        "/// available.",
        "///",
        "/// The enum is `#[non_exhaustive]` so newly added upstream algorithms",
        "/// are not a major-version break for downstream `match` expressions",
        "/// that keep a wildcard arm.",
        "///",
        "/// Algorithm behavior and documentation live on the",
        "/// [Snowball website](https://snowballstem.org/).",
        "///",
        "/// # Example",
        "///",
        "/// ```",
        "/// use frostem::{Algorithm, Stemmer};",
        "///",
        '/// let stemmer = Stemmer::new(Algorithm::English);',
        '/// assert_eq!(stemmer.algorithm().name(), "english");',
        "/// ```",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]",
        "#[non_exhaustive]",
        "pub enum Algorithm {",
    ]
    # Existing variants keep their checked-in order so their implicit enum
    # discriminants do not shift when a new algorithm sorts earlier.
    for algo in enum_order:
        variant = to_pascal(algo)
        lines.append(f"    /// `{algo}` Snowball stemmer.")
        lines.append("    ///")
        lines.append(
            f"    /// Enabled by the `{algo}` Cargo feature. "
            f'Canonical id: `"{algo}"`.'
        )
        lines.append(f'    #[cfg(feature = "{algo}")]')
        lines.append(f"    {variant},")
    lines.append("}")
    lines.append("")
    lines.append("impl Algorithm {")
    lines.append("    /// Returns the canonical Snowball algorithm id.")
    lines.append("    ///")
    lines.append("    /// This string is also the Cargo feature name that gates")
    lines.append("    /// the variant (for example `\"english\"`).")
    lines.append("    ///")
    lines.append("    /// # Example")
    lines.append("    ///")
    lines.append("    /// ```")
    lines.append("    /// use frostem::Algorithm;")
    lines.append("    ///")
    lines.append('    /// assert_eq!(Algorithm::English.name(), "english");')
    lines.append("    /// ```")
    lines.append("    pub const fn name(self) -> &'static str {")
    lines.append("        match self {")
    for algo in algorithms:
        variant = to_pascal(algo)
        lines.append(f'            #[cfg(feature = "{algo}")]')
        lines.append(f'            Self::{variant} => "{algo}",')
    lines.append("        }")
    lines.append("    }")
    lines.append("")
    lines.append("    /// All algorithms enabled in this build.")
    lines.append("    ///")
    lines.append("    /// Order is stable and sorted by canonical algorithm id.")
    lines.append("    /// Variants whose Cargo features are disabled are omitted.")
    lines.append("    ///")
    lines.append("    /// # Example")
    lines.append("    ///")
    lines.append("    /// ```")
    lines.append("    /// use frostem::Algorithm;")
    lines.append("    ///")
    lines.append("    /// assert!(!Algorithm::all().is_empty());")
    lines.append("    /// ```")
    lines.append("    pub fn all() -> &'static [Algorithm] {")
    lines.append("        &[")
    for algo in algorithms:
        variant = to_pascal(algo)
        lines.append(f'            #[cfg(feature = "{algo}")]')
        lines.append(f"            Self::{variant},")
    lines.append("        ]")
    lines.append("    }")
    lines.append("")
    lines.append("    /// Look up an algorithm by name or common alias.")
    lines.append("    ///")
    lines.append("    /// Accepts the canonical id from [`Self::name`] and aliases")
    lines.append("    /// from upstream `libstemmer/modules.txt` (for example")
    lines.append('    /// `"en"` / `"eng"` for English). Comparison is')
    lines.append("    /// case-insensitive after trimming whitespace.")
    lines.append("    ///")
    lines.append("    /// # Errors")
    lines.append("    ///")
    lines.append("    /// Returns [`UnknownAlgorithm`](crate::UnknownAlgorithm) if")
    lines.append("    /// the name is unknown or the matching algorithm's feature")
    lines.append("    /// is disabled in this build.")
    lines.append("    ///")
    lines.append("    /// # Example")
    lines.append("    ///")
    lines.append("    /// ```")
    lines.append("    /// use frostem::Algorithm;")
    lines.append("    ///")
    lines.append(
        '    /// assert_eq!(Algorithm::from_name("en").unwrap(), Algorithm::English);'
    )
    lines.append("    /// ```")
    lines.append(
        "    pub fn from_name(name: &str) -> Result<Self, crate::error::UnknownAlgorithm> {"
    )
    lines.append("        let key = name.trim();")
    lines.append("        let lower = key.to_ascii_lowercase();")
    lines.append("        match lower.as_str() {")

    # Build alias -> algo map; later entries do not override earlier for same alias
    # Prefer exact algorithm id mappings first.
    seen_alias: dict[str, str] = {}
    for algo in algorithms:
        for a in [algo.lower(), *aliases.get(algo, [])]:
            a = a.lower()
            if a not in seen_alias:
                seen_alias[a] = algo

    for alias in sorted(seen_alias.keys()):
        algo = seen_alias[alias]
        variant = to_pascal(algo)
        lines.append(f'            #[cfg(feature = "{algo}")]')
        lines.append(f'            "{alias}" => Ok(Self::{variant}),')

    lines.append(
        "            _ => Err(crate::error::UnknownAlgorithm { name: key.to_string() }),"
    )
    lines.append("        }")
    lines.append("    }")
    lines.append("}")
    lines.append("")
    dest.write_text("\n".join(lines) + "\n", encoding="utf-8")


def rewrite_version_field(path: Path, text: str, version: str) -> str:
    updated, n = re.subn(
        r'(?m)^version\s*=\s*"[^"]*"',
        f'version = "{version}"',
        text,
        count=1,
    )
    if n != 1:
        raise SystemExit(f"failed to rewrite version field in {path}")
    return updated


def update_version_files(version: str) -> None:
    for path in (ROOT / "Cargo.toml", ROOT / "upstream-pin.toml"):
        text = path.read_text(encoding="utf-8")
        path.write_text(rewrite_version_field(path, text, version), encoding="utf-8")


def update_cargo_toml(algorithms: list[str], version: str) -> None:
    cargo = ROOT / "Cargo.toml"
    text = rewrite_version_field(
        cargo, cargo.read_text(encoding="utf-8"), version
    )

    feature_lines = ['default = ["all"]', "all = ["]
    for algo in algorithms:
        feature_lines.append(f'    "{algo}",')
    feature_lines.append("]")
    for algo in algorithms:
        feature_lines.append(f"{algo} = []")
    feature_block = "\n".join(feature_lines) + "\n"

    pattern = re.compile(
        r"(?ms)^# AUTO-FEATURES-BEGIN\n.*?^# AUTO-FEATURES-END\n"
    )
    replacement = f"# AUTO-FEATURES-BEGIN\n{feature_block}# AUTO-FEATURES-END\n"
    if not pattern.search(text):
        raise SystemExit("Cargo.toml missing AUTO-FEATURES markers")
    text = pattern.sub(replacement, text)
    cargo.write_text(text, encoding="utf-8")


def _demote_inner_doc_to_comment(text: str) -> str:
    """Turn leading `//!` lines into `//` so rustdoc ignores generated URLs."""
    lines = text.splitlines(keepends=True)
    out: list[str] = []
    past_header = False
    for line in lines:
        if not past_header and line.startswith("//!"):
            out.append("//" + line[3:])
            continue
        past_header = True
        out.append(line)
    return "".join(out)


def copy_runtime(snowball_dir: Path, generated_dir: Path) -> None:
    src = snowball_dir / "rust" / "src" / "snowball"
    shutil.copy2(src / "among.rs", ROOT / "src" / "among.rs")
    shutil.copy2(src / "snowball_env.rs", ROOT / "src" / "snowball_env.rs")

    alg_dst = ROOT / "src" / "algorithms"
    alg_dst.mkdir(parents=True, exist_ok=True)
    for old in alg_dst.glob("*_stemmer.rs"):
        old.unlink()
    for f in sorted(generated_dir.glob("*_stemmer.rs")):
        text = f.read_text(encoding="utf-8")
        (alg_dst / f.name).write_text(_demote_inner_doc_to_comment(text), encoding="utf-8")

    # License from upstream
    copying = snowball_dir / "COPYING"
    if copying.is_file():
        shutil.copy2(copying, ROOT / "LICENSE-SNOWBALL")


def parse_current_version() -> tuple[int, str, int]:
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    m = re.search(r'(?m)^version\s*=\s*"(\d+)\.(\d+)\.(\d+)"', text)
    if not m:
        return 1, "0", 0
    return int(m.group(1)), m.group(2), int(m.group(3))


def parse_pin() -> dict[str, object] | None:
    pin = ROOT / "upstream-pin.toml"
    if not pin.exists():
        return None
    if not pin.is_file():
        raise SystemExit(f"invalid upstream-pin.toml: not a file: {pin}")
    try:
        data = tomllib.loads(pin.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as e:
        raise SystemExit(f"invalid upstream-pin.toml: {e}")
    commit = data.get("commit")
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise SystemExit(f"invalid upstream-pin.toml commit: {commit!r}")
    return data


def append_outputs(path: Path | None, **fields: str) -> None:
    if path is None:
        return
    with path.open("a", encoding="utf-8") as f:
        for key, value in fields.items():
            f.write(f"{key}={value}\n")


def algorithms_changed(
    snowball_dir: Path, old_commit: str | None, new_commit: str
) -> bool:
    """True when upstream algorithms/ differs between pin and selected commit."""
    if not old_commit:
        print("No previous upstream pin; treating algorithms/ as changed", flush=True)
        return True
    if old_commit == new_commit:
        print(
            f"Upstream pin already at {new_commit}; algorithms/ unchanged for versioning",
            flush=True,
        )
        return False
    ensure_commit_available(snowball_dir, old_commit)
    r = run_git(
        snowball_dir,
        "diff",
        "--quiet",
        old_commit,
        new_commit,
        "--",
        "algorithms/",
        check=False,
    )
    if r.returncode == 0:
        print(
            f"Upstream algorithms/ unchanged ({old_commit[:12]} -> {new_commit[:12]})",
            flush=True,
        )
        return False
    if r.returncode == 1:
        print(
            f"Upstream algorithms/ changed ({old_commit[:12]} -> {new_commit[:12]})",
            flush=True,
        )
        stat = run_git(
            snowball_dir,
            "diff",
            "--stat",
            old_commit,
            new_commit,
            "--",
            "algorithms/",
        )
        if stat.stdout.strip():
            print(stat.stdout.rstrip(), flush=True)
        return True
    raise SystemExit(
        f"failed to compare Snowball algorithms/: {r.stderr.strip() or f'git exited {r.returncode}'}"
    )


def resolve_version(
    *,
    snowball_dir: Path,
    commit: str,
    commit_time: str,
    pin_commit: str | None,
    prev_major: int,
    prev_minor: str,
    prev_patch: int,
    major_override: int | None,
    minor_override: str | None,
    patch_override: int | None,
) -> tuple[int, str, int, bool]:
    """Return (major, minor, patch, algorithms_changed).

    Default bump uses the algorithms/ gate against the pre-sync pin. Explicit
    --major/--minor/--patch overrides replace only that component.
    """
    changed = algorithms_changed(snowball_dir, pin_commit, commit)
    commit_minor = utc_yyyymmdd(commit_time)

    major = major_override if major_override is not None else prev_major

    if minor_override is not None:
        if not re.fullmatch(r"\d{8}", minor_override):
            raise SystemExit(f"--minor must be YYYYMMDD, got {minor_override!r}")
        minor = minor_override
    elif changed:
        minor = commit_minor
    else:
        minor = prev_minor

    if patch_override is not None:
        patch = patch_override
    elif changed:
        patch = 0
    else:
        patch = prev_patch + 1

    return major, minor, patch, changed


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--snowball-dir",
        type=Path,
        default=None,
        help="Existing clean snowball checkout (default: .snowball-src)",
    )
    parser.add_argument(
        "--major",
        type=int,
        default=None,
        help="Override major version (default: keep current Cargo.toml major)",
    )
    parser.add_argument(
        "--minor",
        type=str,
        default=None,
        help=(
            "Override minor version (default: algorithms/ gate — commit YYYYMMDD "
            "when algorithms changed, else previous minor)"
        ),
    )
    parser.add_argument(
        "--patch",
        type=int,
        default=None,
        help=(
            "Override patch number (default: algorithms/ gate — 0 when algorithms "
            "changed, else previous patch + 1)"
        ),
    )
    parser.add_argument(
        "--skip-build",
        action="store_true",
        help=(
            "Reuse the already-pinned checkout and generated tree; apply version "
            "overrides without fetching, reselecting, or regenerating upstream"
        ),
    )
    parser.add_argument(
        "--force",
        action="store_true",
        help="Sync the selected stable release even if it matches the current pin (never rolls back)",
    )
    parser.add_argument(
        "--output-file",
        type=Path,
        default=None,
        help="Append changed/upstream/previous_upstream step outputs for GitHub Actions",
    )
    args = parser.parse_args()
    if args.snowball_dir is not None:
        args.snowball_dir = args.snowball_dir.resolve()

    # Capture pin + version before any rewrite so local and CI share one gate.
    pin_data = parse_pin()
    pin_commit = pin_data["commit"] if pin_data else None
    previous_upstream = pin_commit if isinstance(pin_commit, str) else ""
    prev_major, prev_minor, prev_patch = parse_current_version()

    if args.skip_build:
        if pin_data is None or not isinstance(pin_commit, str):
            raise SystemExit("--skip-build requires an existing upstream-pin.toml")
        commit_time = pin_data.get("commit_time")
        if not isinstance(commit_time, str) or not isinstance(
            pin_data.get("describe"), str
        ):
            raise SystemExit(
                "invalid upstream-pin.toml: commit_time and describe must be strings"
            )
        repo = existing_upstream_checkout(args.snowball_dir)
        head = run_git(repo, "rev-parse", "--verify", "HEAD", check=False)
        actual = head.stdout.strip() if head.returncode == 0 else ""
        if actual != pin_commit:
            raise SystemExit(
                f"snowball checkout HEAD is {actual or '<none>'}, expected pinned "
                f"commit {pin_commit}; refusing to reselect upstream"
            )
        major, minor, patch, _ = resolve_version(
            snowball_dir=repo,
            commit=pin_commit,
            commit_time=commit_time,
            pin_commit=pin_commit,
            prev_major=prev_major,
            prev_minor=prev_minor,
            prev_patch=prev_patch,
            major_override=args.major,
            minor_override=args.minor,
            patch_override=args.patch,
        )
        version = f"{major}.{minor}.{patch}"
        update_version_files(version)
        print(
            f"upstream {pin_commit} @ {commit_time} -> version {version} "
            "(skip-build override)",
            flush=True,
        )
        return 0

    repo, selection = prepare_release_selection(args.snowball_dir, pin_commit)
    report_selection(selection, pin_commit)
    if selection.status == "none":
        print(
            "No stable Snowball release contains the current upstream pin; "
            "nothing to do (no rollback)."
        )
        append_outputs(
            args.output_file,
            changed="false",
            upstream="",
            previous_upstream=previous_upstream,
        )
        return 0

    allow_equal = args.force or any(
        value is not None for value in (args.major, args.minor, args.patch)
    )
    if selection.status == "equal" and not allow_equal:
        assert selection.release is not None
        print(
            f"Snowball pin is already at stable release {selection.release.tag} "
            f"({selection.release.commit}); nothing to do."
        )
        append_outputs(
            args.output_file,
            changed="false",
            upstream=selection.release.commit,
            previous_upstream=previous_upstream,
        )
        return 0

    assert selection.release is not None
    target_commit = selection.release.commit
    target_tag = selection.release.tag
    checkout_exact(repo, target_commit)
    snowball_dir = repo
    algorithms = discover_algorithms(snowball_dir, target_commit)
    print(f"algorithms ({len(algorithms)}): {', '.join(algorithms)}")

    with tempfile.TemporaryDirectory(prefix="frostem-snowball-") as tmp:
        build_tree = Path(tmp) / "snowball"
        export_commit_tree(snowball_dir, target_commit, build_tree)
        generated_dir = Path(tmp) / "generated"
        build_and_generate(build_tree, algorithms, generated_dir)
        copy_runtime(build_tree, generated_dir)
        aliases = parse_modules_aliases(build_tree / "libstemmer" / "modules.txt")

    commit, commit_time, described = git_head_metadata(
        snowball_dir, target_commit, target_tag
    )
    major, minor, patch, alg_changed = resolve_version(
        snowball_dir=snowball_dir,
        commit=commit,
        commit_time=commit_time,
        pin_commit=pin_commit,
        prev_major=prev_major,
        prev_minor=prev_minor,
        prev_patch=prev_patch,
        major_override=args.major,
        minor_override=args.minor,
        patch_override=args.patch,
    )
    version = f"{major}.{minor}.{patch}"
    print(
        f"upstream {commit} @ {commit_time} -> version {version} "
        f"(algorithms_changed={alg_changed})",
        flush=True,
    )

    # Ensure lovins and any algo missing from modules still have self-alias.
    for algo in algorithms:
        aliases.setdefault(algo, [algo.lower()])

    write_algorithms_mod(algorithms, ROOT / "src" / "algorithms" / "mod.rs")
    write_dispatch(algorithms, ROOT / "src" / "dispatch.rs")
    algorithm_rs = ROOT / "src" / "algorithm.rs"
    enum_order = resolve_variant_order(read_variant_order(algorithm_rs), algorithms)
    write_algorithm_enum(algorithms, enum_order, aliases, algorithm_rs)
    # Provenance is only in upstream-pin.toml (not a public Rust API).
    metadata_rs = ROOT / "src" / "metadata.rs"
    if metadata_rs.is_file():
        metadata_rs.unlink()
    update_cargo_toml(algorithms, version)

    # Pin file for CI / humans
    pin = ROOT / "upstream-pin.toml"
    pin.write_text(
        f'''# @generated by scripts/sync_from_snowball.py
commit = "{commit}"
commit_time = "{commit_time}"
describe = "{described}"
version = "{version}"
''',
        encoding="utf-8",
    )
    append_outputs(
        args.output_file,
        changed="true",
        upstream=commit,
        previous_upstream=previous_upstream,
    )

    print("sync complete")
    return 0

if __name__ == "__main__":
    sys.exit(main())
