#!/bin/sh
# Packs a release build into dist/Patina-<version>-linux-x86_64.tar.gz with
# its .sha256. Run from the repository root after
# `cargo build --release -p patina`.
set -eu

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name="Patina-$version-linux-x86_64"
stage="dist/$name"

rm -rf "$stage"
mkdir -p "$stage"
install -m 755 target/release/patina "$stage/patina"
install -m 644 apps/patina/assets/icon-256.png "$stage/patina.png"
install -m 644 packaging/linux/patina.desktop "$stage/patina.desktop"
install -m 755 packaging/linux/install.sh "$stage/install.sh"
install -m 644 LICENSE "$stage/LICENSE"
install -m 644 THIRD_PARTY_NOTICES.md "$stage/THIRD_PARTY_NOTICES.md"

tar -C dist -czf "dist/$name.tar.gz" "$name"
(cd dist && sha256sum "$name.tar.gz" > "$name.tar.gz.sha256")
rm -rf "$stage"
echo "dist/$name.tar.gz"
