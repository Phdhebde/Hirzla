---
title: Hirzla unter Windows installieren
description: "Den Passwort-Manager Hirzla unter Windows 10 und 11 (x64) per MSI installieren: SmartScreen-Warnung, WebView2 offline, erster Start."
---

# Hirzla unter Windows installieren

Hirzla lässt sich unter Windows 10 und Windows 11 auf x64-Prozessoren mit der Datei
`Hirzla_2.2.0_x64_fr-FR.msi` installieren. Das Installationsprogramm ist nicht mit einem
Authenticode-Zertifikat signiert: Windows SmartScreen zeigt daher eine Warnung an, die Sie
übergehen können, nachdem Sie die Datei überprüft haben.

## Bevor Sie beginnen { #avant-de-commencer }

- Laden Sie das MSI und `SHA256SUMS` herunter und überprüfen Sie die Prüfsumme
  ([Herunterladen](index.md#verifier-le-fichier-telecharge)).
- Sie benötigen Administratorrechte auf dem Rechner.
- Windows ARM64 wird nicht unterstützt.

## Installieren { #installer }

1. Doppelklicken Sie auf `Hirzla_2.2.0_x64_fr-FR.msi`.
2. Windows zeigt „Der Computer wurde durch Windows geschützt“ an. Klicken Sie auf **Weitere
   Informationen**, prüfen Sie, dass der Dateiname derjenige ist, dessen Prüfsumme Sie
   kontrolliert haben, und klicken Sie dann auf **Trotzdem ausführen**.
3. Folgen Sie dem Assistenten. Hirzla wird in `C:\Program Files\Hirzla\` installiert und
   erscheint im Startmenü.
4. Starten Sie **Hirzla** aus dem Startmenü.

!!! warning "Einschränkung"
    Das MSI ist nicht mit Authenticode signiert: Das Projekt hat noch kein Zertifikat erhalten
    (ADR 0063). Hirzla überprüft seine ausführbaren Dateien selbst: Beim Start kontrolliert der
    Kern das mit dem Herausgeberschlüssel signierte Manifest, und jeder Client kontrolliert den
    Kern. Eine ausgetauschte ausführbare Datei wird abgewiesen.

## WebView2 { #webview2 }

Die Anwendung verwendet die WebView2-Engine von Microsoft. Sie ist Bestandteil von Windows 11
und von aktuellen Windows-10-Installationen. Das Installationsprogramm lädt sie weder herunter
noch bringt es sie mit.

Auf einem isolierten Rechner, der sie nicht hat, verteilen Sie zuerst die **WebView2 Runtime**
als eigenständige (Offline-)Version mit Ihren üblichen Werkzeugen und installieren dann Hirzla.
Ohne WebView2 öffnet sich die Anwendung nicht; die Kommandozeile `hirzla` funktioniert trotzdem.

## Erster Start { #premier-lancement }

Die Anwendung startet den Kern und zeigt dann den Bildschirm **Bienvenue dans Hirzla**
(*Willkommen bei Hirzla*) an. Klicken Sie auf **Créer mon coffre** (*Meinen Tresor anlegen*)
und wählen Sie Ihr Master-Passwort. Der Tresor wird unter `%APPDATA%\Hirzla\coffre.hirzla`
angelegt.

![Bildschirm „Bienvenue dans Hirzla“ beim ersten Start, mit der Schaltfläche „Créer mon coffre“](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm „Bienvenue dans Hirzla“ beim ersten Start, mit der Schaltfläche „Créer mon coffre“](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Wie es weitergeht, steht unter [Erste Schritte](../utiliser/index.md).

## Windows Hello und Sicherheitsschlüssel { #windows-hello-et-cle-de-securite }

Sobald der Tresor angelegt ist, können Sie ihn mit Windows Hello oder einem
FIDO2-Sicherheitsschlüssel entsperren (**Réglages › Sécurité › Déverrouillage**
(*Einstellungen › Sicherheit › Entsperren*)). Windows Hello beruht auf klassischer
Kryptografie: Es ist standardmäßig deaktiviert und wird nach einer Warnung erlaubt. Der
TPM-Chip wird nicht verwendet. Siehe [Sperren und entsperren](../utiliser/deverrouillage.md).

## Kommandozeile { #ligne-de-commande }

`hirzla.exe` wird in `C:\Program Files\Hirzla\` installiert. Nichts in der Konfiguration des
Installationsprogramms fügt diesen Ordner zum `PATH` hinzu: Rufen Sie den Befehl über seinen
vollständigen Pfad auf oder fügen Sie den Ordner selbst hinzu. Siehe
[Kommandozeile](../cli/index.md).

## Browsererweiterung { #extension-de-navigateur }

Das MSI registriert den nativen Host der Erweiterung nicht: Dieser Schritt erfolgt manuell, mit
einem Registrierungsschlüssel. Siehe [Browsererweiterung](extension.md).

## Deinstallieren { #desinstaller }

Siehe [Hirzla deinstallieren](desinstaller.md). Ihr Tresor wird bei der Deinstallation nicht
gelöscht.
