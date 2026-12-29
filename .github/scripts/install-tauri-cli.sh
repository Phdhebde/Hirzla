#!/usr/bin/env bash
# Installs the Tauri CLI from the archive its publisher attaches to the GitHub release,
# pinned by SHA-256 (docs/livraison.md § 2). Compiling it took 6 to 10 minutes per job of the
# release workflow (HIR-125).
#
# The release carries no provenance attestation: the digests below, checked on 2026-12-29
# against the ones GitHub records for the release, only guarantee that the files never change.
# To bump the version, download the new archives and replace every digest.
#
# Usage: .github/scripts/install-tauri-cli.sh   (bash, also Git Bash on Windows; needs rustc,
# which names the host). Installs cargo-tauri in Cargo's bin directory.
set -euo pipefail

VERSION=2.12.4

host="$(rustc -vV | sed -n 's/^host: //p' | tr -d '\r')"
bin=cargo-tauri
case "$host" in
  x86_64-unknown-linux-gnu)
    archive="cargo-tauri-$host.tgz"
    sha256=820ae3c7580ca637cad15f65638960ee2a96e5a491e224691c86d6f25e6c9e8a
    ;;
  x86_64-pc-windows-msvc)
    archive="cargo-tauri-$host.zip"
    bin=cargo-tauri.exe
    sha256=3e8687fb184bd7f10ebd8642f7715f79f4a605c0694c142a21507e8a24dc0f8b
    ;;
  aarch64-apple-darwin)
    archive="cargo-tauri-$host.zip"
    sha256=f71a34ada728ca2d1a51c28d6d21639e1e080898ec69ec8d49c5da3b7e8bc1be
    ;;
  *)
    echo "No pinned Tauri CLI archive for host '$host'." >&2
    exit 1
    ;;
esac

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
cd "$work"
curl -fsSL --retry 3 -o "$archive" \
  "https://github.com/tauri-apps/tauri/releases/download/tauri-cli-v${VERSION}/${archive}"
# Git Bash has no shasum; older macOS versions have no sha256sum.
if command -v sha256sum >/dev/null; then sum=(sha256sum); else sum=(shasum -a 256); fi
echo "${sha256}  ${archive}" | "${sum[@]}" -c -
# The tar of macOS and of Windows (bsdtar) reads zip files. Git Bash has no unzip, and puts its
# own GNU tar first in PATH, which does not.
tar=tar
if [[ "$host" == *-windows-* ]]; then tar="$(cygpath -u "$SYSTEMROOT")/System32/tar.exe"; fi
"$tar" -xf "$archive" "$bin"

dest="${CARGO_HOME:-$HOME/.cargo}/bin"
mkdir -p "$dest"
install -m 755 "$bin" "$dest/$bin"

# The command the workflow runs must be this one.
installed="$(cargo tauri --version | tr -d '\r')"
if [ "$installed" != "tauri-cli $VERSION" ]; then
  echo "cargo tauri reports '$installed', expected 'tauri-cli $VERSION'." >&2
  exit 1
fi
echo "$installed installed in $dest"
