#!/usr/bin/env bash
# A headless Chrome run of the pack editor (web/packs.html) as `scripts/build-web.sh` leaves it: a
# pack is made in the form alone, saved and opened again.
#
#   scripts/packs-smoke.sh [DIR] [SCREENSHOT.png]
#
# DIR is web (the developer site) unless named; deploy/cloudflare/dist is the main site, whose start
# screen must offer the pack.
#
# CHROME=<binary> picks the browser. No npm packages; Node 22+. Never a visible window. Exit 0 =
# every step ok and no page error; 1 = a step or the page failed; 3 = no Chrome or no built page.
set -u
cd "$(dirname "${BASH_SOURCE[0]}")/.."
dir=web
if [ -d "${1:-}" ]; then dir=$1; shift; fi
[ -f "$dir/packs/index.json" ] && [ -d "$dir/pkg" ] && [ -f "$dir/packs.html" ] || { echo "packs-smoke: build the page first (bash scripts/build-web.sh, or build-cf.sh for the main site)" >&2; exit 3; }
chrome=""
for c in "${CHROME:-}" "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" \
  /Applications/Chromium.app/Contents/MacOS/Chromium /usr/bin/google-chrome /usr/bin/chromium; do
  if [ -n "$c" ] && [ -x "$c" ]; then chrome=$c; break; fi
done
[ -n "$chrome" ] || { echo "packs-smoke: no Chrome found; set CHROME=<path to the binary>" >&2; exit 3; }
CHROME="$chrome" exec node scripts/packs-smoke/smoke.mjs "$dir" "$@"
