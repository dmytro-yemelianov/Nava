#!/usr/bin/env bash
# Build the clean keyboard-only game for Cloudflare into deploy/cloudflare/dist/.
# Usage: scripts/build-cf.sh   (then: cd deploy/cloudflare && npx wrangler deploy)
set -euo pipefail
cd "$(dirname "$0")/.."

scripts/build-web.sh --release
dist=deploy/cloudflare/dist
rm -rf "$dist"
mkdir -p "$dist"
# The page lives at the site root on Cloudflare, so pkg/ and packs/ are siblings.
sed 's|<meta name="nava-base" content="../">|<meta name="nava-base" content="./">|' web/play/index.html > "$dist/index.html"
grep -q 'content="./"' "$dist/index.html"
build_id="$(git rev-parse --short HEAD)-$(date -u +%Y%m%d%H%M%S)"
sed -i.bak "s|<meta name=\"nava-build\" content=\"dev\">|<meta name=\"nava-build\" content=\"$build_id\">|" "$dist/index.html" && rm "$dist/index.html.bak"
grep -q "content=\"$build_id\"" "$dist/index.html"
cp web/play/*.js "$dist/"
# The pack editor, a page of its own; the game reads its store too (../js/ from the root is js/).
mkdir "$dist/js" "$dist/css"
cp web/packs.html "$dist/"
cp web/css/app.css "$dist/css/"
for f in packs pack-editor pack-open pack-store pack-strings pack-messages pack-names pack-words-mechanics mechanics-form mechanics-toml toml-lite wasm; do
  cp "web/js/$f.js" "$dist/js/"
done
cp -R web/pkg "$dist/pkg"
cp -R web/view "$dist/view"
# The handbook is a page of its own beside the game, without its tests.
cp -R web/handbook "$dist/handbook"
rm "$dist/handbook/"*.test.mjs
sed -i.bak "s|<meta name=\"nava-build\" content=\"dev\">|<meta name=\"nava-build\" content=\"$build_id\">|" "$dist/handbook/index.html" && rm "$dist/handbook/index.html.bak"
grep -q "content=\"$build_id\"" "$dist/handbook/index.html"
rm -f "$dist/pkg/.gitignore" "$dist/pkg/package.json" "$dist/pkg/"*.d.ts
cp -R web/packs "$dist/packs"
# Nothing published names a folder of this machine (scripts/wasm-paths.sh).
if grep -raqF -e "$HOME" "$dist"; then
  echo "build-cf: the site names $HOME:" >&2
  grep -ralF -e "$HOME" "$dist" >&2
  exit 1
fi
cat > "$dist/_headers" <<'HDR'
/*
  X-Content-Type-Options: nosniff
  Referrer-Policy: strict-origin-when-cross-origin
  Content-Security-Policy: default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'
/pkg/*
  Cache-Control: no-cache
/*.js
  Cache-Control: no-cache
/packs/*
  Cache-Control: no-cache
/view/*
  Cache-Control: no-cache
/handbook/*
  Cache-Control: no-cache
HDR
echo "dist: $(du -sh "$dist" | cut -f1) in $dist"
