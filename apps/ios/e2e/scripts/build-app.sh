#!/bin/sh
# Builds the debug application for the iOS simulator, as the end-to-end tests install it:
# the core (HirzlaCore.xcframework), the Xcode project, then Hirzla.app under
# apps/ios/build/e2e. Debug only: `-hirzla-ui-test` (a fresh vault in a temporary directory
# at each launch) exists in debug builds alone.
set -eu

ios="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ios"
scripts/build-core.sh simulator
xcodegen generate
xcodebuild build \
  -project Hirzla.xcodeproj \
  -scheme Hirzla \
  -configuration Debug \
  -sdk iphonesimulator \
  -destination 'generic/platform=iOS Simulator' \
  -derivedDataPath build/e2e \
  ARCHS=arm64 ONLY_ACTIVE_ARCH=YES \
  -quiet
echo "build/e2e/Build/Products/Debug-iphonesimulator/Hirzla.app"
