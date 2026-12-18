set -euo pipefail
source "$(dirname "$0")/lib.sh"

diff_manifest closures "$reference" "$docs"
for page in "$docs"/wiki/src/host-*.md; do
  grep -q '<span>Closure</span>' "$page"
  grep -q '^## Closure {#closure}$' "$page"
  grep -q '^### Largest paths$' "$page"
done
no_store_paths "$docs"
