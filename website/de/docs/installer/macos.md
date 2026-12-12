---
title: Hirzla unter macOS installieren
description: "Den Passwort-Manager Hirzla auf einem Mac mit Apple Silicon (macOS 11 und neuer) installieren: .pkg-Paket, Gatekeeper-Warnung, Homebrew."
---

# Hirzla unter macOS installieren

Hirzla lässt sich auf einem Mac mit **Apple Silicon** (M1 und neuer) unter macOS 11 oder neuer
installieren, mit dem Paket `Hirzla_2.2.0_aarch64.pkg` oder über Homebrew. Das Paket ist nicht
mit einem Apple-Developer-Konto signiert: Gatekeeper verweigert daher beim ersten Versuch das
Öffnen, und Sie müssen es in den Systemeinstellungen erlauben.

!!! warning "Einschränkung"
    Macs mit Intel-Prozessor werden nicht unterstützt: Keine veröffentlichte Datei ist für sie
    bestimmt. Es gibt auch kein Disk-Image (`.dmg`): Nur das Paket `.pkg` installiert Hirzla
    korrekt.

## Mit dem Paket `.pkg` { #avec-le-paquet-pkg }

1. Laden Sie `Hirzla_2.2.0_aarch64.pkg` und `SHA256SUMS` herunter und überprüfen Sie die
   Prüfsumme ([Herunterladen](index.md#verifier-le-fichier-telecharge)).
2. Doppelklicken Sie auf das Paket. macOS meldet, dass es den Entwickler nicht überprüfen kann.
   Klicken Sie auf **OK** und nicht auf **In den Papierkorb legen**.
3. Öffnen Sie **Systemeinstellungen › Datenschutz & Sicherheit**. Klicken Sie im Abschnitt
   **Sicherheit** neben der Meldung, die das Hirzla-Paket nennt, auf **Dennoch öffnen** und
   bestätigen Sie mit dem Passwort Ihrer Sitzung.
4. Starten Sie das Paket erneut und folgen Sie dem Assistenten. Das Administratorpasswort wird
   abgefragt.
5. Starten Sie **Hirzla** aus dem Ordner „Programme“ oder aus dem Launchpad. Wenn macOS beim
   ersten Start dieselbe Erlaubnis verlangt, wiederholen Sie Schritt 3 für die Anwendung.

In neueren macOS-Versionen genügt Rechtsklick › **Öffnen** nicht mehr, um die Warnung zu
übergehen: Verwenden Sie wie oben beschrieben die Systemeinstellungen.

Sie können das Paket auch im Terminal installieren, wodurch die Warnung entfällt:

```sh
sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /
```

!!! warning "Einschränkung"
    Das Paket und die Anwendung sind nur „ad hoc“ signiert, ohne Apple-Developer-Konto
    (ADR 0063). Hirzla überprüft seine ausführbaren Dateien selbst: Der Kern kontrolliert das mit
    dem Herausgeberschlüssel signierte Manifest, und jeder Client kontrolliert den Kern.

## Mit Homebrew { #avec-homebrew }

Dasselbe Paket `.pkg` wird über ein Cask angeboten, das seit 1.1.1 mit jeder veröffentlichten
Version aktualisiert wird:

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

Das Administratorpasswort wird abgefragt, da das Cask das Paket `.pkg` ausführt. Wenn Homebrew
die Verwendung dieses Drittanbieter-Taps verweigert, genehmigen Sie ihn so, wie Homebrew es Ihnen
angibt: Die Projektdokumentation nennt dafür `brew trust hirzla/hirzla`.

Das Cask überprüft die SHA-256-Prüfsumme des Pakets, die bei der Veröffentlichung aus
`SHA256SUMS` übernommen wird. Es überprüft weder die Sigstore-Provenienz noch das signierte
Manifest: Führen Sie für einen sensiblen Rechner zuerst die Prüfungen aus
[Einen Download überprüfen](../securite/verifier.md) am Paket durch.

## Was das Paket installiert { #ce-que-le-paquet-installe }

| Element | Speicherort |
| --- | --- |
| Anwendung | `/Applications/Hirzla.app` |
| Ausführbare Dateien (`hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host`) | `/Applications/Hirzla.app/Contents/MacOS/` |
| Manifest der ausführbaren Dateien | `/Library/Application Support/Hirzla/hirzla-clients.manifest` |
| Ihr Tresor, beim ersten Start angelegt | `~/Library/Application Support/Hirzla/coffre.hirzla` |

Das Manifest wird außerhalb der Anwendung abgelegt, in einem Ordner, der dem Administrator
vorbehalten ist (ADR 0065). Deshalb startet eine an einen anderen Ort gezogene Kopie von
`Hirzla.app` nicht: Installieren Sie über das Paket neu.

## Erster Start { #premier-lancement }

Die Anwendung startet den Kern und zeigt dann den Bildschirm **Bienvenue dans Hirzla**
(*Willkommen bei Hirzla*) an. Klicken Sie auf **Créer mon coffre** (*Meinen Tresor anlegen*)
und wählen Sie Ihr Master-Passwort.

![Schritt „Choisissez votre mot de passe maître“ beim Anlegen des Tresors, mit den Kriterien „Au moins 12 caractères“ und „Les deux saisies sont identiques“](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schritt „Choisissez votre mot de passe maître“ beim Anlegen des Tresors, mit den Kriterien „Au moins 12 caractères“ und „Les deux saisies sont identiques“](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Wie es weitergeht, steht unter [Erste Schritte](../utiliser/index.md).

## Touch ID und Secure Enclave { #touch-id-et-secure-enclave }

Sobald der Tresor angelegt ist, können Sie ihn mit Touch ID oder einem
FIDO2-Sicherheitsschlüssel entsperren (**Réglages › Sécurité › Déverrouillage**
(*Einstellungen › Sicherheit › Entsperren*)). Touch ID beruht auf klassischer Kryptografie: Es
ist standardmäßig deaktiviert und wird nach einer Warnung erlaubt. Der an die Secure Enclave
des Mac gebundene Tresor ist nur über die Kommandozeile verfügbar (`hirzla methods bind`).
Siehe [Sperren und entsperren](../utiliser/deverrouillage.md).

!!! warning "Einschränkung"
    Das automatische Ausfüllen in einer anderen Anwendung ist unter macOS nicht verfügbar.

## Kommandozeile { #ligne-de-commande }

`hirzla` liegt in `/Applications/Hirzla.app/Contents/MacOS/`, außerhalb des `PATH`. Das
Homebrew-Cask legt einen Link `hirzla` im Homebrew-Ordner an. Ohne Homebrew legen Sie den Link
selbst an:

```sh
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
```

Ein Link funktioniert: Der Befehl sucht den Kern neben seiner tatsächlichen ausführbaren Datei.
Siehe [Kommandozeile](../cli/index.md).

## Browsererweiterung { #extension-de-navigateur }

Das Paket registriert den nativen Host der Erweiterung nicht: Dieser Schritt erfolgt manuell.
Siehe [Browsererweiterung](extension.md).

## Deinstallieren { #desinstaller }

Siehe [Hirzla deinstallieren](desinstaller.md). Ihr Tresor wird bei der Deinstallation nicht
gelöscht.
