---
title: Hirzla on a phone
description: "Android and iOS apps of the Hirzla password manager: in development, not in the published versions, and the developer procedure."
---

# Hirzla on a phone

There is no published Hirzla app for phones yet: not on the App Store, not on the Play Store,
and not among the release files. The Android and iOS apps are in development in the
repository. A developer can build them and install them on their own phone, following the
procedure summarised below.

!!! note "In development"
    Not among the published files: the Android (ADR 0080) and iOS (ADR 0090) apps are not part
    of any published version, including 2.2.0. They are outside the configuration targeted
    for a CSPN evaluation.

## What the apps do today { #ce-que-font-les-applications-aujourdhui }

According to the release notes for 2.0.0 to 2.2.0, both apps can create and unlock a vault,
list, reveal and copy secrets, display TOTP codes, edit a secret, hold several vaults, join
your account in Server mode and synchronise. Android also offers autofill in other apps; iOS
unlocks with Face ID.

!!! warning "Limitation"
    A release build of the Android core refuses to start until the check of the app's
    certificate has been written, and the APK signing key has not yet been chosen (ADR 0083,
    with “proposed” status). On iPhone, with a free Apple account, the app stops opening
    after 7 days if it is not reinstalled.

## Developer procedure, in brief { #procedure-de-developpeur-en-resume }

This procedure is intended for developers. It builds the app from source on a workstation,
then installs it on the phone connected over USB. The full version is in
[`docs/installer-sur-un-telephone.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md)
(in French).

| | iPhone | Android |
| --- | --- | --- |
| Workstation | Mac with Xcode | Mac or Linux |
| Phone | iOS 18 or later | Android 14 or later, arm64 |
| Tools | Rust, cloned repository, Xcode, `xcodegen`, Apple ID (free personal team) | Rust, cloned repository, Android SDK and NDK 27.1.12297006, `cargo-ndk`, `tauri-cli` 2, JDK 17 or later |
| Preparing the phone | “Trust” the workstation, then Developer Mode | Developer options, then “USB debugging” |
| Command | `HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Signing | Free Apple account: must be redone every 7 days | The workstation's debug key |

Each script first checks the workstation and the phone, and says what is missing. After the
first installation on an iPhone, approve your developer account under
**Settings › General › VPN & Device Management**. On Android, enable autofill from Hirzla ›
Réglages (*Settings*) › **Choisir Hirzla dans les réglages d'Android** (*Choose Hirzla in
Android settings*).

### Updating { #mettre-a-jour }

Run the same command again: the vaults are kept. On Android, the APK must be signed with the
same key as the installed version.

### What erases the vault from the phone { #ce-qui-efface-le-coffre-du-telephone }

The vault lives in the app's private storage, excluded from the phone's backups. It is
deleted when:

- you delete or uninstall the app;
- you change the iPhone app's identifier (`HIRZLA_BUNDLE_ID`);
- you switch from a development APK to an APK signed with another key: Android requires you
  to uninstall first.

Before any of these operations, keep a way to recover your secrets: another device connected
to the same account (Server mode), a [locker export](../utiliser/exporter-un-casier.md) or the
[recovery kit](../utiliser/recouvrement.md).

## In the meantime { #en-attendant }

You cannot use Hirzla on a phone with a published version. To follow progress, see
[Feature status](../decouvrir/fonctions.md) and [The project](../aide/projet.md).
