#!/usr/bin/env bash
# Packs the generated half of the site (site/data and site/wasm, both
# git-ignored) into one archive, uploads it as a release asset and pins it in
# site/data.lock, which the pages workflow reads. Commit and push the lock to
# publish.
#
#   tools/publish_site_data.sh            # tag: site-data-<first 12 of sha256>
set -euo pipefail

cd "$(dirname "$0")/.."
test -f site/data/ui_qru.json || { echo "site/data is not built" >&2; exit 1; }
test -f site/wasm/slovnik_wasm.wasm || { echo "site/wasm is not built" >&2; exit 1; }

asset=slovnik-site-data.tar.zst
out="$(mktemp -d "${TMPDIR:-$HOME/.cache}/slovnik-publish.XXXXXX")"
trap 'rm -rf "$out"' EXIT

# The same build gives the same archive, byte for byte.
tar --sort=name --mtime='2000-01-01 00:00:00Z' --owner=0 --group=0 --numeric-owner \
  -C site -cf - data wasm | zstd -19 -T0 -q -o "$out/$asset"
sha256="$(sha256sum "$out/$asset" | cut -d' ' -f1)"
tag="site-data-${sha256:0:12}"

if ! gh release view "$tag" >/dev/null 2>&1; then
  gh release create "$tag" "$out/$asset" --title "Slovnik site data ${sha256:0:12}" \
    --notes "Generated site/data and site/wasm for the pages workflow. sha256 $sha256"
fi

printf 'tag=%s\nasset=%s\nsha256=%s\n' "$tag" "$asset" "$sha256" > site/data.lock
ls -lh "$out/$asset"
cat site/data.lock
