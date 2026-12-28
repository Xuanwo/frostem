# frostem

Pre-built [Snowball](https://snowballstem.org/) stemmers for Rust.

frostem publishes generated Rust stemmers behind a small, stable facade. You do not need the Snowball compiler at build time.

From 2026-12-28 onward, frostem's daily sync follows official stable release tags of upstream [`snowballstem/snowball`](https://github.com/snowballstem/snowball) and does not follow `main`. Earlier releases were built from development snapshots of upstream `main`; some snapshot pins also matched a Snowball release tag. `3.20261223.1` is a development snapshot of upstream `main` at `3cc18577`, ahead of Snowball `v3.2.1`. It stays available, and sync advances past a snapshot only when a qualifying stable tag contains the pinned commit; older or diverged stable tags are skipped rather than rolling back stemming behavior.

## Install

```toml
[dependencies]
frostem = "1"
```

All algorithms are enabled by default. To shrink the dependency, disable defaults and pick languages:

```toml
[dependencies]
frostem = { version = "1", default-features = false, features = ["english", "german"] }
```

## Usage

```rust
use frostem::{Algorithm, Stemmer};

fn main() {
    let stemmer = Stemmer::new(Algorithm::English);
    assert_eq!(stemmer.stem("fruitlessly"), "fruitless");

    // Names and aliases from Snowball modules.txt (case-insensitive)
    let de = Stemmer::try_from_name("de").unwrap();
    assert_eq!(de.stem("automaten"), "automat");
}
```

Inputs should already be lowercased when that is meaningful for the language.

Upstream provenance (git commit / time) is recorded in `upstream-pin.toml` in
this repository, not exposed as Rust API. Consumers should rely on the crate
**version** (`major.YYYYMMDD.patch`).

## Versioning

| Component | Meaning |
|-----------|---------|
| **major** | frostem public Rust API |
| **minor** | UTC date (`YYYYMMDD`) of the selected upstream commit when `algorithms/` differs from the previous pin; otherwise unchanged |
| **patch** | Releases with no `algorithms/` change (codegen/runtime-only upstream sync, frostem-only fixes, collisions) |

Example: `1.20260729.0` — facade API v1; `algorithms/` differed from the previous pin and the selected upstream commit's UTC date is 2026-07-29.

- API breaks are detected with [`cargo-semver-checks`](https://github.com/obi1kenobi/cargo-semver-checks) and bump **major**.
- Daily automation resolves the newest official stable Snowball `vMAJOR.MINOR.PATCH` release tag (by numeric version) whose commit contains the current pin. It skips older or diverged tags, never falls back to upstream `main`, and publishes when the selected release advances the pin: it syncs, bumps the version, tags, creates a GitHub Release, and publishes through crates.io Trusted Publishing.
- The selected tag is resolved to an exact commit SHA once per run; generation and release use that SHA. If the pin already matches that commit, the run is a no-op by default (`workflow_dispatch` force re-syncs the same eligible release, never an older one).
- **minor** advances only when upstream `algorithms/` differs from the previous pin (stem definitions / new or removed `.sbl` files). The minor number is that commit’s UTC `YYYYMMDD`.
- Upstream movement that does **not** touch `algorithms/` (compiler, runtime, docs, other backends, …) keeps the previous minor and bumps **patch**.
- Tag or crates.io version collisions also bump **patch**.

`Algorithm` is `#[non_exhaustive]`: new upstream languages are a minor change, not a major break.

## Algorithms

Every Snowball algorithm under `algorithms/*.sbl` is included (including curiosities such as `lovins`). Feature names match the algorithm ids (e.g. `english`, `dutch_porter`, `earlymodernenglish`).

Use `Algorithm::all()` for the set enabled in a given build.

## Maintenance

Regenerate from the newest eligible stable Snowball release (requires Python 3.11+,
a C toolchain and `make`):

```bash
python3 scripts/sync_from_snowball.py
cargo test
```

By default the script selects the highest numeric stable `v*` release tag whose
commit contains the current pin in `upstream-pin.toml`. Older or diverged tags are
skipped, there is no fallback to upstream `main`, and an already-matching commit is
a no-op. It checks out that exact tag commit before generating. An existing
`upstream-pin.toml` must parse as TOML with a full 40-hex `commit`; only a missing
file bootstraps from the newest stable release.

Options:

```text
--snowball-dir DIR   use an existing clean checkout instead of .snowball-src
--force              re-sync even if the selected release matches the current pin
--skip-build         reuse the pinned checkout to apply version overrides only
--major N            override major (default: keep current)
--minor YYYYMMDD     override minor (default: algorithms/ gate)
--patch N            override patch (default: algorithms/ gate)
```

`scripts/sync_from_snowball.py` applies the algorithms gate locally and in CI:
if upstream `algorithms/` changed vs `upstream-pin.toml`, minor becomes the
commit’s UTC `YYYYMMDD` and patch is `0`; otherwise minor is kept and patch
increments. Daily CI only adds major bumps from `cargo-semver-checks` and
extra patch bumps for tag/crates.io collisions.

CI checks official stable Snowball release tags daily. When a newer eligible
release is selected, it commits the regenerated sources and version bump, creates
a `v*` tag and [GitHub Release](https://github.com/Xuanwo/frostem/releases)
whose notes summarize Snowball upstream commits and frostem changes since the
previous tag, and publishes the commit to crates.io (Trusted Publishing / OIDC).
The sync job runs all upstream code (including snowball’s `make` and generator) with
read-only repository access and builds/verifies the packaged crate there (`cargo package`).
A separate job verifies that the generated files are exactly `src/`, `Cargo.toml`,
`upstream-pin.toml` and `LICENSE-SNOWBALL`, commits and tags them. A final OIDC job
re-checks the bound tag/version and uploads with `cargo publish --no-verify`, so
upstream-generated code never runs with repository-write or OIDC rights. Pushing a
`v*` tag manually uses `publish.yml`, which builds the package read-only, runs CI and
publishes the tagged commit with `--no-verify`.

### Trusted Publishing

Publishing from CI uses [Trusted Publishing](https://crates.io/docs/trusted-publishing) (OIDC via `rust-lang/crates-io-auth-action`). No `CARGO_REGISTRY_TOKEN` secret is required for routine releases.

Configured for this repo as:

```bash
cargo install cargo-trustpub
cargo trustpub add --publisher github \
  --owner Xuanwo --repo frostem \
  --pipeline daily.yml
cargo trustpub add --publisher github \
  --owner Xuanwo --repo frostem \
  --pipeline publish.yml --env release
cargo trustpub status
```

(`daily.yml` has no environment. `publish.yml` must match
`.github/workflows/publish.yml`, and `release` must match the `environment` of its
`publish` job. crates.io allows multiple trusted publishers per crate.)

After a successful CI publish, you may optionally require Trusted Publishing for all future versions:

```bash
cargo trustpub set --trustpub-only true
```

If you rename the workflow file or add a GitHub Environment, update the config with `cargo trustpub` (or the crates.io UI) so it matches exactly.

## License

BSD-3-Clause. Stemming algorithms and the Snowball runtime are from the
[Snowball project](https://github.com/snowballstem/snowball); see `LICENSE` and
`LICENSE-SNOWBALL`.
