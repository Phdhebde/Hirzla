#!/bin/sh
# Builds Hirzla for Android and installs it on the phone plugged into this computer
# (ADR 0080): a development APK, outside the Play Store. macOS or Linux.
#
#   apps/mobile/scripts/install-android.sh
#
# - The phone: Android 14 or later, arm64, « Débogage USB » on (Paramètres › À propos du
#   téléphone › Numéro de build, seven taps, then Options pour les développeurs), this computer
#   allowed when the phone asks.
# - HIRZLA_DEVICE: the serial of the phone (`adb devices`), when several are plugged in.
# - ANDROID_HOME, NDK_HOME, JAVA_HOME: found by default as `studio.sh` finds them (Homebrew's
#   android-commandlinetools, the JDK of Android Studio).
#
# A development APK is signed with this computer's debug key. Installing again keeps the
# vaults; an APK signed by another key (another computer, a release APK, ADR 0083) cannot
# replace it: uninstalling first deletes the vaults of the phone.
set -eu

root=$(cd "$(dirname "$0")/../../.." && pwd)
: "${ANDROID_HOME:=/opt/homebrew/share/android-commandlinetools}"
: "${NDK_HOME:=$ANDROID_HOME/ndk/27.1.12297006}"
if [ -z "${JAVA_HOME:-}" ] && [ -d "/Applications/Android Studio.app/Contents/jbr/Contents/Home" ]; then
  JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
fi
export ANDROID_HOME NDK_HOME ANDROID_NDK_HOME="$NDK_HOME" JAVA_HOME="${JAVA_HOME:-}"
export PATH="$HOME/.cargo/bin:$ANDROID_HOME/platform-tools:$PATH"
apk="$root/apps/mobile/src-tauri/gen/android/app/build/outputs/apk/universal/debug/app-universal-debug.apk"

fail() {
  echo "install-android : $*" >&2
  exit 1
}

[ -d "$ANDROID_HOME/platform-tools" ] || fail "SDK Android introuvable : ANDROID_HOME=$ANDROID_HOME."
[ -d "$NDK_HOME" ] || fail "NDK introuvable : NDK_HOME=$NDK_HOME (sdkmanager \"ndk;27.1.12297006\")."
[ -n "$JAVA_HOME" ] && [ -x "$JAVA_HOME/bin/java" ] || fail "JDK introuvable (17 ou plus) : installez Android Studio, ou donnez JAVA_HOME."
command -v cargo-ndk >/dev/null || fail "cargo-ndk manque : « cargo install cargo-ndk »."
command -v cargo-tauri >/dev/null || fail "Tauri CLI manque : « cargo install tauri-cli --version '^2' »."

# The phone: exactly one, authorised, Android 14 or later, arm64.
serials=$(adb devices | awk 'NR > 1 && $2 == "device" { print $1 }')
unauthorised=$(adb devices | awk 'NR > 1 && $2 == "unauthorized" { print $1 }')
if [ -n "${HIRZLA_DEVICE:-}" ]; then
  echo "$serials" | grep -qx "$HIRZLA_DEVICE" || fail "téléphone $HIRZLA_DEVICE absent ou non autorisé (« adb devices »)."
  serial=$HIRZLA_DEVICE
else
  [ -n "$unauthorised" ] && [ -z "$serials" ] && fail "le téléphone attend votre accord : acceptez « Autoriser le débogage USB » sur son écran."
  count=$(echo "$serials" | grep -c . || true)
  [ "$count" -eq 0 ] && fail "aucun téléphone. Branchez-le en USB et activez le débogage USB (Options pour les développeurs)."
  [ "$count" -gt 1 ] && fail "plusieurs téléphones : précisez HIRZLA_DEVICE (« adb devices »)."
  serial=$serials
fi
sdk=$(adb -s "$serial" shell getprop ro.build.version.sdk | tr -d '\r')
abi=$(adb -s "$serial" shell getprop ro.product.cpu.abi | tr -d '\r')
[ "$sdk" -ge 34 ] || fail "Android 14 ou plus est requis (API $sdk sur ce téléphone)."
[ "$abi" = arm64-v8a ] || fail "seuls les téléphones arm64 sont pris en charge ($abi)."
echo "Téléphone : $(adb -s "$serial" shell getprop ro.product.model | tr -d '\r') ($serial), API $sdk"

cd "$root"
echo "1/3 Noyau (Rust, release : Argon2id en debug est trop lent)…"
cargo ndk -t arm64-v8a -P 34 -o apps/mobile/src-tauri/gen/android/app/src/main/jniLibs \
  build --release -p hirzla-mobile-core
echo "2/3 Interface et APK…"
(cd apps/mobile/src-tauri && cargo tauri android build --debug --apk --target aarch64)
[ -f "$apk" ] || fail "APK introuvable après la construction : $apk"
echo "3/3 Installation…"
adb -s "$serial" install -r "$apk" \
  || fail "installation refusée. Une version signée par une autre clé est installée : la désinstaller supprime ses coffres (voir apps/mobile/README.md)."

cat <<EOF
Hirzla est installé sur le téléphone.
- Saisie automatique : Hirzla › Réglages › « Choisir Hirzla dans les réglages d'Android ».
- Journal du noyau : adb -s $serial shell run-as app.hirzla.mobile cat files/core/core-0.log
EOF
