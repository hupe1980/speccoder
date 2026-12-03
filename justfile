# speccoder — development task runner (https://just.systems). `just ci` mirrors CI.

# Publish order: every crate after the crates it depends on.
crates := "speccoder-core speccoder-speckit speccoder-openspec speccoder-kiro speccoder-runtime speccoder-web speccoder"

default:
    @just --list --unsorted

# Every quality gate, in order; stops at the first failure.
ci: fmt-check compat-controls lint test deny layering doc package cold-start release-test

fmt:
    cargo fmt --all

fmt-check:
    @echo "==> gate: fmt-check"
    cargo fmt --all --check

lint:
    @echo "==> gate: lint"
    cargo clippy --workspace --all-targets -- -D warnings

# On Linux the sandbox re-runs the speccoder binary as its helper; the
# runtime crate's tests find it here (built by the same nextest run).
# Every test writes state to a throwaway directory, removed afterwards —
# never to the developer's real one (nextest's wrapper script gives each
# test process a fresh directory of its own inside it; see
# .config/nextest.toml).
test:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "==> gate: test"
    root="$(mktemp -d "${TMPDIR:-/tmp}/speccoder-test.XXXXXX")"
    trap 'rm -rf "$root"' EXIT
    export SPECCODER_TEST_STATE_ROOT="$root" SPECCODER_STATE_DIR="$root/state" XDG_STATE_HOME="$root/xdg"
    SPECCODER_SANDBOX_HELPER="${CARGO_TARGET_DIR:-$PWD/target}/debug/speccoder" cargo nextest run --workspace -E 'not binary(layering)'
    cargo test --workspace --doc

deny:
    @echo "==> gate: deny"
    cargo deny check

# Layering rules of the architecture (crates/speccoder/tests/layering.rs).
layering:
    @echo "==> gate: layering"
    cargo nextest run -p speccoder --test layering

doc:
    @echo "==> gate: doc"
    RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps

# Release dry run: every crate packages with licences and its own README.
package:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "==> gate: package"
    cargo package --workspace --no-verify --allow-dirty --quiet
    for crate in {{crates}}; do
        files=$(cargo package -p "$crate" --list --allow-dirty)
        for f in LICENSE-APACHE LICENSE-MIT README.md; do
            grep -qx "$f" <<<"$files" || { echo "package: $crate is missing $f" >&2; exit 1; }
        done
        if [ "$crate" = speccoder ]; then
            # Its README is the repository's (relative image paths resolve from the root).
            grep -qx 'readme = "../../README.md"' crates/speccoder/Cargo.toml || { echo "package: speccoder's readme must be ../../README.md" >&2; exit 1; }
        elif [ "$(head -n 1 "crates/$crate/README.md")" != "# $crate" ]; then
            echo "package: crates/$crate/README.md must start with \"# $crate\"" >&2; exit 1
        fi
        echo "package: $crate ok"
    done

# Serve the documentation site with live reload (needs zola).
site:
    cd site && zola serve

# Build the site and check every link, internal and external.
site-check:
    cd site && zola check && zola build

# Capture a pinned Spec Kit release outside the reviewed corpus.
compat-fixture $version $profile="claude":
    scripts/speckit-fixture.sh "$version" --profile "$profile"

# Capture the upstream OpenSpec references and project-local skill layout.
openspec-fixture $version:
    scripts/openspec-fixture.sh "$version"

# Offline compatibility probe controls and reviewed coverage-table drift.
compat-controls:
    scripts/compat/test-probe.sh

# Verify the reviewed planning-format corpus using locally cached Rust dependencies.
compat: compat-controls
    cargo test --locked --offline -p speccoder-openspec --test fixtures --test crosscheck
    cargo test --locked --offline -p speccoder-runtime --test compat --test skills --test agent_files --test kiro

# Every crate builds from its packaged sources (verification on).
publish-check:
    cargo publish --workspace --dry-run --locked

# The release scripts and the installer against local fakes.
release-test:
    @echo "==> gate: release-test"
    scripts/test-installer.sh
    scripts/release/test.sh
    packaging/speccoder-verify-action/test.sh

# The definition of done: changelog, docs, screenshots, versions, CI (`speccoder done`).
done *args:
    cargo run -q -p speccoder -- done {{args}}

# Set the version; for a release also cut the CHANGELOG. Never commits.
bump version:
    scripts/release/bump.sh {{version}}

# Publish the crates in order (HEAD must be tag v<version>). Irreversible.
[confirm("Publish the crates to crates.io? This cannot be undone. [y/N]")]
publish:
    scripts/release/publish.sh {{crates}}

# The same, unattended, for release.yml.
[private]
publish-ci:
    scripts/release/publish.sh {{crates}}

# `speccoder status` starts in under 100 ms (median, release build; tests/cold_start.rs).
cold-start:
    @echo "==> gate: cold-start"
    cargo test --release -p speccoder --test cold_start -- --ignored --nocapture

# Re-record the real-model journals for tests/recorded.rs (needs a key, costs money, never CI).
record-journals:
    scripts/record-journals.sh

# Record the sample `speccoder sample` replays (needs a key, costs money, never CI).
record-sample:
    scripts/record-sample.sh

# Retake the docs' app screenshots from the showcase (mock model; needs NODE_PATH with playwright, cwebp; never CI).
screenshots *names:
    cargo build --quiet -p speccoder
    node scripts/screenshots.cjs {{names}}

# Check, test and rebuild the web interface (crates/speccoder-web/ui) into its committed bundle.
ui:
    cd crates/speccoder-web/ui && npm ci && npm run check && npm test && npm run build
