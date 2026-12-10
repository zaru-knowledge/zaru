#!/bin/sh
# SPDX-License-Identifier: Apache-2.0
#
# Install the pinned gitleaks release into a folder, checking its SHA-256.
#
# Usage: sh tools/install-gitleaks.sh <folder>
#   then put <folder> on PATH. Used by CI (policy.yml) and for the local
#   pre-commit hook (README.md, "Commits").
#
# The SHA-256 of each archive was read from the release's checksums file
# and from GitHub's asset digest on 2026-12-09 and checked against a
# download; they are pinned here, so a changed release asset fails the
# install. To move to a new release, update VERSION and every hash, and
# record the source of the hashes in the change note.

set -eu

VERSION=8.30.1

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <folder>" >&2
  exit 2
fi
dest=$1

case "$(uname -s) $(uname -m)" in
  "Linux x86_64")              asset=linux_x64;    sum=551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb ;;
  "Linux aarch64"|"Linux arm64") asset=linux_arm64; sum=e4a487ee7ccd7d3a7f7ec08657610aa3606637dab924210b3aee62570fb4b080 ;;
  "Darwin arm64")              asset=darwin_arm64; sum=b40ab0ae55c505963e365f271a8d3846efbc170aa17f2607f13df610a9aeb6a5 ;;
  "Darwin x86_64")             asset=darwin_x64;   sum=dfe101a4db2255fc85120ac7f3d25e4342c3c20cf749f2c20a18081af1952709 ;;
  *) echo "install-gitleaks: no pinned build for $(uname -s) $(uname -m)" >&2; exit 1 ;;
esac

name="gitleaks_${VERSION}_${asset}.tar.gz"
url="https://github.com/gitleaks/gitleaks/releases/download/v${VERSION}/${name}"
tmp=$(mktemp -d "${TMPDIR:-/tmp}/gitleaks.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

curl -fsSL --proto '=https' --tlsv1.2 -o "$tmp/$name" "$url"

if command -v sha256sum >/dev/null 2>&1; then
  got=$(sha256sum "$tmp/$name" | cut -d' ' -f1)
else
  got=$(shasum -a 256 "$tmp/$name" | cut -d' ' -f1)
fi
if [ "$got" != "$sum" ]; then
  echo "install-gitleaks: SHA-256 mismatch for $name" >&2
  echo "  want $sum" >&2
  echo "  got  $got" >&2
  exit 1
fi

mkdir -p "$tmp/x" "$dest"
tar -xzf "$tmp/$name" -C "$tmp/x" gitleaks
install -m 0755 "$tmp/x/gitleaks" "$dest/gitleaks"
"$dest/gitleaks" version
