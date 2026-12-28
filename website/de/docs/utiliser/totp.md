---
title: TOTP-Codes für die Zwei-Faktor-Authentifizierung
description: "Ihre Authenticator-App durch Hirzla ersetzen: einen TOTP-Code für die Zwei-Faktor-Authentifizierung hinzufügen, anzeigen und kopieren."
---

# TOTP-Codes (Zwei-Faktor-Authentifizierung)

Hirzla berechnet anstelle einer Authenticator-App die 6- bis 8-stelligen Einmalcodes, die
Websites mit TOTP-Zwei-Faktor-Authentifizierung verlangen. Der TOTP-Schlüssel bleibt im Tresor
versiegelt: Nur der Code wird angezeigt. Verfügbar seit Version 1.1.0.

## TOTP zu einem Passwort hinzufügen { #ajouter-un-totp-a-un-mot-de-passe }

1. Aktivieren Sie auf der Website die Zwei-Faktor-Authentifizierung. Wählen Sie unter dem QR-Code
   die manuelle Eingabe: Die Website zeigt einen geheimen Schlüssel (in Base32) oder eine Adresse,
   die mit `otpauth://totp/` beginnt.
2. Öffnen Sie in Hirzla das Passwort der Website und klicken Sie auf **Bearbeiten**.
3. Fügen Sie den Schlüssel oder die Adresse in **Double authentification (TOTP)**
   (*Zwei-Faktor-Authentifizierung (TOTP)*) ein und klicken Sie auf **Speichern**.
4. Geben Sie der Website den in der Detailansicht angezeigten Code ein, um die Aktivierung
   abzuschließen.

Auf einem Computer liest Hirzla keine QR-Codes: Verwenden Sie die manuelle Eingabe.

## QR-Code mit einem Android-Telefon lesen { #lire-le-qr-code-avec-android }

Diese Funktion kommt mit der Version nach 2.5.0.

1. Öffnen Sie die Kamera des Telefons und richten Sie sie auf den QR-Code am Computer.
2. Tippen Sie auf den vorgeschlagenen Link und wählen Sie **Hirzla**. Ist eine andere
   Authentifizierungs-App installiert, fragt Android, welche geöffnet werden soll.
3. Öffnen Sie Ihren Tresor und wählen Sie die Anmeldung, die den Code erhält, oder **Neues
   Geheimnis erstellen**.
4. Geben Sie der Website den angezeigten Code ein, um die Aktivierung abzuschließen.

Hirzla vergisst den QR-Code nach zwei Minuten, wenn er nicht verwendet wurde. Hat die Anmeldung
bereits einen Code, fragt Hirzla vor dem Ersetzen. Die Freigaben per Benachrichtigung von Microsoft
Authenticator sind keine TOTP-Codes: Hirzla übernimmt sie nicht.

## Codes aus Google Authenticator übernehmen { #reprendre-google-authenticator }

Auf Android, mit der Version nach 2.5.0.

1. Exportieren Sie Ihre Konten in Google Authenticator: Die App zeigt einen oder mehrere QR-Codes.
2. Lesen Sie jeden QR-Code mit der Kamera des Telefons, auf dem Hirzla installiert ist, und wählen
   Sie **Hirzla**. Ein Telefon kann seinen eigenen Bildschirm nicht erfassen: Zeigen Sie den
   QR-Code auf einem anderen an.
3. Tippen Sie auf jedes Konto, um sein Geheimnis zu wählen, oder auf **Alle erstellen** für ein
   neues Geheimnis je verbleibendem Konto.

!!! warning "Ein Export-QR-Code enthält alle Ihre Schlüssel"
    Wenn Sie einen Screenshot davon machen, senden Sie ihn weder per Messenger noch in eine
    Online-Fotomediathek, und löschen Sie ihn danach, auch aus dem Papierkorb. Behalten Sie Google
    Authenticator, bis jeder Code von Hirzla einmal angenommen wurde.

## Eigenständigen TOTP-Code erstellen { #creer-un-code-totp-seul }

Für ein Konto, dessen Passwort nicht in Hirzla liegt, erstellen Sie ein Geheimnis vom Typ **TOTP-Code**: **Neues Geheimnis**, Typ **TOTP-Code**, dann „Titel“, „Benutzername“, **Double authentification (TOTP)** und auf Wunsch
Webadressen, Schlagwörter und Notizen.

## Code ablesen und kopieren { #lire-et-copier-le-code }

Die Detailansicht zeigt den Code in Zifferngruppen, einen Ring, der sich bis zum Wechsel leert,
die verbleibenden Sekunden, dann den Aussteller, die Anzahl der Ziffern und die Periode („6
chiffres · toutes les 30 s“, *6 Ziffern · alle 30 s*) sowie den Algorithmus, falls er nicht SHA-1
ist. Der Code wechselt mit jeder Periode von selbst.

**TOTP-Code kopieren** kopiert ihn: „TOTP-Code kopiert. Die Zwischenablage wird in 30 s geleert.“ Bei einem
Passwort folgt diese Schaltfläche auf **Passwort kopieren** und
**Benutzernamen kopieren**; bei einem Geheimnis vom Typ TOTP-Code ist sie
die Hauptaktion.

![Detailansicht eines Passworts mit seinem TOTP-Code, dem Ring und den verbleibenden Sekunden](/assets/captures/code-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht eines Passworts mit seinem TOTP-Code, dem Ring und den verbleibenden Sekunden](/assets/captures/code-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Detailansicht eines Geheimnisses vom Typ TOTP-Code: 8-stelliger Code mit SHA-256](/assets/captures/secret-totp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Detailansicht eines Geheimnisses vom Typ TOTP-Code: 8-stelliger Code mit SHA-256](/assets/captures/secret-totp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Das Anzeigen eines Codes verzögert das automatische Sperren des Tresors nicht.

## TOTP ersetzen oder entfernen { #remplacer-ou-retirer-un-totp }

Öffnen Sie das Geheimnis und dann **Bearbeiten**. Das Feld **Double authentification (TOTP)** ist
leer: Der aktuelle Schlüssel wird nie erneut angezeigt.

- Lassen Sie es leer, um das aktuelle TOTP zu behalten.
- Fügen Sie einen neuen Schlüssel oder eine neue Adresse ein, um es zu ersetzen.
- Aktivieren Sie **Aktuelles TOTP entfernen**, um es zu löschen.

## Was akzeptiert wird { #ce-qui-est-accepte }

| Element | Akzeptiert |
| --- | --- |
| Eingabe | Adresse `otpauth://totp/…` oder Base32-Schlüssel mit mindestens 16 Zeichen (Leerzeichen und Bindestriche werden ignoriert) |
| Ziffern | 6 bis 8 |
| Periode | 15 bis 300 Sekunden |
| Algorithmus | HMAC-SHA-1, SHA-256, SHA-512 |
| Abgelehnt | HOTP-Codes (zählerbasiert), Steam-Codes |

Eine Eingabe in falscher Form wird vor dem Speichern abgelehnt: „Fügen Sie die vom Dienst angegebene Adresse ‚otpauth://totp/…‘ oder den geheimen Schlüssel in Base32 (mindestens 16 Zeichen) ein.“

![Bearbeitungsformular mit der Ablehnungsmeldung für einen fehlerhaften TOTP-Schlüssel](/assets/captures/totp-refuse-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bearbeitungsformular mit der Ablehnungsmeldung für einen fehlerhaften TOTP-Schlüssel](/assets/captures/totp-refuse-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Aus einer KeePass-Datenbank importierte TOTP sind unverändert nutzbar; solche, die Hirzla nicht
umwandeln kann, werden im Importbericht gemeldet. Siehe [Importieren](importer.md).

## Gut zu wissen { #a-savoir }

- Der Code wird vom Kern nach RFC 6238 berechnet. Der Schlüssel verlässt den Kern nie; ein Code
  wird nie protokolliert.
- Passwort und TOTP im selben Tresor aufzubewahren ist praktisch, vereint aber beide Faktoren an
  einem Ort: Wer den Tresor öffnet, hat beide. Für Ihre sensibelsten Konten können Sie das TOTP
  anderswo aufbewahren oder einen Hardware-Sicherheitsschlüssel verwenden.

!!! warning "Einschränkung"
    Die Browsererweiterung füllt keine TOTP-Codes aus, und Auto-Type in
    Anwendungen tippt sie nicht: Kopieren Sie den Code und fügen Sie ihn dann ein.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla totp "Messagerie Proton"            # kopiert den aktuellen Code
hirzla totp "Messagerie Proton" --suivant  # der Code der nächsten Periode
hirzla totp "Messagerie Proton" --definir  # fügt hinzu oder ersetzt (Schlüsseleingabe ohne Echo)
hirzla totp "Messagerie Proton" --retirer
hirzla totp "Forge logicielle" --creer --identifiant marie
```

Siehe [Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md) und
[ADR 0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md)
(auf Französisch).
