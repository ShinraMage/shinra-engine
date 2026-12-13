#!/bin/sh
# Package a release into dist/shinra-linux-x86_64.tar.gz.
#
# `shinra build` compiles game modules against the engine's `se` crate, so the
# package carries the crate sources beside the binary. A games repository
# builds its own players on those crates.
#
#   release.sh <version>
set -eu
cd "$(dirname "$0")/.."
version=$1
name=shinra-linux-x86_64
dir=dist/$name

cargo build --release -p se-cli

rm -rf "$dir"
mkdir -p "$dir"
cp target/release/shinra Cargo.toml Cargo.lock LICENSE "$dir/"
cp -r crates "$dir/"
echo "$version" > "$dir/VERSION"
tar -czf "dist/$name.tar.gz" -C dist "$name"
