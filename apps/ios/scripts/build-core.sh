#!/bin/sh
# Builds libhirzla_ios.a (apps/ios/core, ADR 0090) for iPhone and for the simulator on Apple
# silicon, and wraps them with hirzla.h in build/HirzlaCore.xcframework, which the Xcode
# project links. Always in release: Argon2id in a debug build takes tens of seconds.
#
#   apps/ios/scripts/build-core.sh            # device + simulator
#   apps/ios/scripts/build-core.sh simulator  # simulator only (tests, CI)
set -eu

here=$(cd "$(dirname "$0")/.." && pwd)
root=$(cd "$here/../.." && pwd)
out="$here/build/HirzlaCore.xcframework"
# The C code of AWS-LC is compiled for the application's minimum version.
export IPHONEOS_DEPLOYMENT_TARGET=18.0

case "${1:-all}" in
  simulator) targets="aarch64-apple-ios-sim" ;;
  device) targets="aarch64-apple-ios" ;;
  all) targets="aarch64-apple-ios aarch64-apple-ios-sim" ;;
  *) echo "usage: $0 [all|simulator|device]" >&2; exit 2 ;;
esac

args=""
for target in $targets; do
  rustup target add "$target" >/dev/null 2>&1 || true
  cargo build --manifest-path "$root/Cargo.toml" -p hirzla-ios --lib --release --locked \
    --target "$target"
  args="$args -library $root/target/$target/release/libhirzla_ios.a -headers $here/core/include"
done

rm -rf "$out"
# shellcheck disable=SC2086 # one word per argument
xcodebuild -create-xcframework $args -output "$out" >/dev/null
echo "$out"
