#!/bin/sh
# Builds the documentation in the five languages into site/ (French at the root).
set -eu
cd "$(dirname "$0")/.."
python3 scripts/i18n_sync.py --check
zensical build --clean
for lang in en es it de; do
  (cd "$lang" && zensical build --clean)
  rm -rf "site/$lang"
  cp -r "$lang/site" "site/$lang"
done
python3 scripts/postbuild.py
