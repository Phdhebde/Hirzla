#!/bin/sh
# Builds Hirzla for iPhone and installs it on the iPhone plugged into this Mac (ADR 0090,
# decision 4: a free Apple account, the build expires after 7 days). Mac only.
#
#   HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh
#
# - HIRZLA_TEAM: your Apple team identifier (Xcode › Settings › Accounts, « Personal Team »);
#   required.
# - HIRZLA_BUNDLE_ID: the application identifier, `app.hirzla.ios` by default. A free account
#   refuses an identifier another account already took: choose one of your own then, such as
#   `app.hirzla.ios.yourname`. The vault lives in the application's container: changing the
#   identifier installs another application, with another vault.
# - HIRZLA_DEVICE: the iPhone, by name or identifier, when several are plugged in.
# - HIRZLA_SIMULATOR: a simulator name or identifier instead of an iPhone, to rehearse the
#   installation without one: the same release build, for the simulator, unsigned
#   (HIRZLA_TEAM is then not needed), installed and launched with simctl.
#
# The build is a release build: it starts on an iPhone (ADR 0090 § 2) and its Argon2id runs at
# full speed. Installing again keeps the vault; deleting the application deletes it.
set -eu

ios=$(cd "$(dirname "$0")/.." && pwd)
team=${HIRZLA_TEAM:-}
bundle=${HIRZLA_BUNDLE_ID:-app.hirzla.ios}
wanted=${HIRZLA_DEVICE:-}
simulator=${HIRZLA_SIMULATOR:-}

fail() {
  echo "install-iphone : $*" >&2
  exit 1
}

[ "$(uname -s)" = Darwin ] || fail "il faut un Mac avec Xcode."
command -v xcodebuild >/dev/null || fail "Xcode est absent (App Store), puis « sudo xcode-select -s /Applications/Xcode.app »."
command -v xcodegen >/dev/null || fail "XcodeGen est absent : « brew install xcodegen »."
command -v cargo >/dev/null || fail "Rust est absent : https://rustup.rs."
if [ -n "$simulator" ]; then
  udid=$(xcrun simctl list devices available -j | python3 -I -c '
import json, sys
wanted = sys.argv[1]
for runtime, devices in json.load(sys.stdin)["devices"].items():
    if "iOS" not in runtime:
        continue
    for d in devices:
        if wanted in (d["name"], d["udid"]):
            print(d["udid"])
            sys.exit(0)
sys.exit(1)' "$simulator") || fail "simulateur « $simulator » introuvable (« xcrun simctl list devices »)."
  echo "Simulateur : $simulator ($udid)"
  cd "$ios"
  echo "1/3 Noyau (Rust, release)…"
  scripts/build-core.sh simulator >/dev/null
  echo "2/3 Application (Xcode, release, simulateur, sans signature)…"
  xcodegen generate --quiet
  xcodebuild build \
    -project Hirzla.xcodeproj \
    -scheme Hirzla \
    -configuration Release \
    -sdk iphonesimulator \
    -destination "id=$udid" \
    -derivedDataPath build/simulator \
    ARCHS=arm64 ONLY_ACTIVE_ARCH=YES \
    PRODUCT_BUNDLE_IDENTIFIER="$bundle" \
    -quiet || fail "la construction a échoué."
  echo "3/3 Installation…"
  xcrun simctl boot "$udid" 2>/dev/null || true
  xcrun simctl bootstatus "$udid" -b >/dev/null
  xcrun simctl install "$udid" "$ios/build/simulator/Build/Products/Release-iphonesimulator/Hirzla.app"
  xcrun simctl launch "$udid" "$bundle" >/dev/null
  open -a Simulator --args -CurrentDeviceUDID "$udid" 2>/dev/null || true
  echo "Hirzla est installé et lancé sur le simulateur « $simulator »."
  exit 0
fi

[ -n "$team" ] || fail "HIRZLA_TEAM manque : l'identifiant de votre équipe Apple (Xcode › Réglages › Comptes)."

# The iPhone: a physical device paired with this Mac, not a simulator.
list=$(mktemp)
trap 'rm -f "$list"' EXIT
xcrun devicectl list devices --json-output "$list" >/dev/null 2>&1 \
  || fail "« xcrun devicectl » ne répond pas : mettez Xcode à jour."
device=$(python3 -I - "$list" "$wanted" <<'EOF'
import json, sys
devices = json.load(open(sys.argv[1]))["result"]["devices"]
wanted = sys.argv[2]
found = []
for d in devices:
    hw = d.get("hardwareProperties", {})
    if hw.get("reality") != "physical" or hw.get("platform") != "iOS":
        continue
    name = d.get("deviceProperties", {}).get("name", "")
    udid = hw.get("udid", "")
    if wanted and wanted not in (name, udid, d.get("identifier", "")):
        continue
    found.append((udid, name))
if len(found) != 1:
    sys.exit(len(found) and 3 or 2)
print(found[0][0])
EOF
) || case $? in
  2) fail "aucun iPhone trouvé. Branchez-le en USB, déverrouillez-le, acceptez « Faire confiance à cet ordinateur », et activez Réglages › Confidentialité et sécurité › Mode développeur." ;;
  3) fail "plusieurs iPhone : précisez HIRZLA_DEVICE (nom ou identifiant)." ;;
  *) fail "liste des appareils illisible." ;;
esac
echo "iPhone : $device"

cd "$ios"
echo "1/3 Noyau (Rust, release)…"
scripts/build-core.sh device >/dev/null
echo "2/3 Application (Xcode, release, équipe $team, identifiant $bundle)…"
xcodegen generate --quiet
xcodebuild build \
  -project Hirzla.xcodeproj \
  -scheme Hirzla \
  -configuration Release \
  -destination "id=$device" \
  -derivedDataPath build/device \
  -allowProvisioningUpdates \
  DEVELOPMENT_TEAM="$team" \
  PRODUCT_BUNDLE_IDENTIFIER="$bundle" \
  -quiet \
  || fail "la construction a échoué. Signature refusée : ouvrez Xcode une fois avec votre compte Apple (Réglages › Comptes), ou changez HIRZLA_BUNDLE_ID."
app="$ios/build/device/Build/Products/Release-iphoneos/Hirzla.app"
echo "3/3 Installation…"
xcrun devicectl device install app --device "$device" "$app" >/dev/null \
  || fail "l'installation a échoué : iPhone verrouillé, ou mode développeur désactivé."

cat <<EOF
Hirzla est installé sur l'iPhone.
- Premier lancement avec un compte gratuit : Réglages › Général › VPN et gestion de l'appareil,
  touchez votre compte Apple puis « Faire confiance ».
- Le profil d'un compte gratuit expire après 7 jours : relancez ce script avant (le coffre est
  gardé tant que l'application n'est pas supprimée).
EOF
