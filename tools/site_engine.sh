#!/usr/bin/env bash
# Run from a clean, full checkout. Reuse the release for site-only changes.
set -euo pipefail
cd "$(dirname "$0")/.."
rev=$(git log -1 --format=%H -- Cargo.toml Cargo.lock crates)
tag=engine-$rev
asset=slovnik_wasm.wasm
repo=gold-silver-copper/ruthenian
out=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-$HOME/.cache}}/engine.XXXXXX")
trap 'rm -rf "$out"' EXIT
if ! gh release view "$tag" -R "$repo" >/dev/null 2>&1; then
  test -z "$(git status --porcelain -- Cargo.toml Cargo.lock crates)"
  cargo test --release --locked -p ruthenian -p slovnik-wasm
  cargo build --locked --release -p slovnik-wasm --target wasm32-unknown-unknown
  file=${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/$asset
  sha=$(sha256sum "$file" | cut -d' ' -f1)
  gh release create "$tag" "$file" -R "$repo" --target "$rev" --latest=false \
    --title "Slovnik engine ${rev:0:12}" --notes "sha256 $sha"
fi
# Verify the exact bytes both consumers will download, even on a fresh build.
digest=$(gh api "repos/$repo/releases/tags/$tag" --jq '.assets[] | select(.name=="slovnik_wasm.wasm") | .digest')
[[ $digest =~ ^sha256:[a-f0-9]{64}$ ]]
sha=${digest#sha256:}
gh release download "$tag" -R "$repo" -p "$asset" -D "$out"
echo "$sha  $out/$asset" | sha256sum --check
mkdir -p site/wasm
cp "$out/$asset" site/wasm/
printf '{"revision":"%s","sha256":"%s"}\n' "$rev" "$sha" > site/wasm/engine.json
