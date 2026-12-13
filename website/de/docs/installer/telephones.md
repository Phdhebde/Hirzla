---
title: Hirzla auf dem Smartphone
description: "Apps des Passwort-Managers Hirzla für Android und iOS: in Entwicklung, nicht in den veröffentlichten Versionen enthalten, und Vorgehen für Entwickler."
---

# Hirzla auf dem Smartphone

Es gibt noch keine veröffentlichte Hirzla-App für Smartphones: weder im App Store noch im Play
Store noch unter den Dateien der Versionen. Die Apps für Android und iOS sind im Repository in
Entwicklung. Entwickler können sie bauen und auf ihrem eigenen Smartphone installieren, nach dem
unten zusammengefassten Vorgehen.

!!! note "In Entwicklung"
    Nicht Teil der veröffentlichten Dateien: Die Apps für Android (ADR 0080) und iOS (ADR 0090)
    gehören zu keiner veröffentlichten Version, auch nicht zu 2.2.0. Sie liegen außerhalb der
    Konfiguration, die für eine CSPN-Evaluierung vorgesehen ist.

## Was die Apps heute können { #ce-que-font-les-applications-aujourdhui }

Laut den Versionshinweisen 2.0.0 bis 2.2.0 können beide Apps einen Tresor anlegen und
entsperren, Geheimnisse auflisten, aufdecken und kopieren, TOTP-Codes anzeigen, ein Geheimnis
ändern, mehrere Tresore verwalten, Ihrem Konto im Server-Modus beitreten und synchronisieren.
Android bietet zusätzlich das automatische Ausfüllen in anderen Apps; iOS wird mit Face ID
entsperrt.

!!! warning "Einschränkung"
    Ein Release-Build des Android-Kerns verweigert den Start, solange die Prüfung des
    App-Zertifikats nicht geschrieben ist, und der Signaturschlüssel des APK ist noch nicht
    gewählt (ADR 0083, im Status „vorgeschlagen“). Auf dem iPhone lässt sich die App mit einem
    kostenlosen Apple-Konto nach 7 Tagen nicht mehr öffnen, wenn sie nicht neu installiert
    wird.

## Vorgehen für Entwickler, zusammengefasst { #procedure-de-developpeur-en-resume }

Dieses Vorgehen richtet sich an Entwickler. Es baut die App aus den Quellen auf einem Rechner
und installiert sie dann auf dem per USB angeschlossenen Smartphone. Die vollständige Fassung
steht in [`docs/installer-sur-un-telephone.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md)
(auf Französisch).

| | iPhone | Android |
| --- | --- | --- |
| Rechner | Mac mit Xcode | Mac oder Linux |
| Smartphone | iOS 18 oder neuer | Android 14 oder neuer, arm64 |
| Werkzeuge | Rust, geklontes Repository, Xcode, `xcodegen`, Apple-ID (kostenloses persönliches Team) | Rust, geklontes Repository, Android SDK und NDK 27.1.12297006, `cargo-ndk`, `tauri-cli` 2, JDK 17 oder neuer |
| Smartphone vorbereiten | Dem Rechner „Vertrauen“, dann Entwicklermodus | Entwickleroptionen, dann „USB-Debugging“ |
| Befehl | `HIRZLA_TEAM=ABCDE12345 apps/ios/scripts/install-iphone.sh` | `apps/mobile/scripts/install-android.sh` |
| Signatur | Kostenloses Apple-Konto: alle 7 Tage zu wiederholen | Debug-Schlüssel des Rechners |

Jedes Skript prüft zuerst den Rechner und das Smartphone und meldet, was fehlt. Bestätigen Sie
nach der ersten Installation auf einem iPhone Ihr Entwicklerkonto unter
**Einstellungen › Allgemein › VPN und Geräteverwaltung**. Unter Android aktivieren Sie das
automatische Ausfüllen über Hirzla › Réglages (*Einstellungen*) ›
**Choisir Hirzla dans les réglages d'Android** (*Hirzla in den Android-Einstellungen wählen*).

### Aktualisieren { #mettre-a-jour }

Führen Sie denselben Befehl erneut aus: Die Tresore bleiben erhalten. Unter Android muss das APK
mit demselben Schlüssel signiert sein wie die installierte Version.

### Was den Tresor vom Smartphone löscht { #ce-qui-efface-le-coffre-du-telephone }

Der Tresor liegt im privaten Speicher der App und ist von den Sicherungen des Smartphones
ausgenommen. Er wird gelöscht, wenn:

- Sie die App löschen oder deinstallieren;
- Sie die Kennung der iPhone-App (`HIRZLA_BUNDLE_ID`) ändern;
- Sie von einem Entwicklungs-APK zu einem mit einem anderen Schlüssel signierten APK wechseln:
  Android verlangt dann zuerst die Deinstallation.

Sorgen Sie vor einem dieser Vorgänge dafür, dass Sie Ihre Geheimnisse wiederfinden können: ein
anderes, mit demselben Konto verbundenes Gerät (Server-Modus), ein
[Schließfach-Export](../utiliser/exporter-un-casier.md) oder das
[Wiederherstellungskit](../utiliser/recouvrement.md).

## Bis dahin { #en-attendant }

Auf einem Smartphone können Sie Hirzla nicht mit einer veröffentlichten Version nutzen. Den
Fortschritt verfolgen Sie unter [Stand der Funktionen](../decouvrir/fonctions.md) und
[Das Projekt](../aide/projet.md).
