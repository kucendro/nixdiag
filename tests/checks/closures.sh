set -euo pipefail
source "$(dirname "$0")/lib.sh"

diff_manifest closures "$reference" "$docs"
grep -q '<span>Closure</span>' "$docs"/wiki/src/host-*.md
no_store_paths "$docs"
