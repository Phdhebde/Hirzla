---
title: Passkeys
description: "Passkeys im Hirzla-Tresor über die Browsererweiterung erstellen und nutzen: Aktivierung, Anmeldung, Schutz vor Phishing und Einschränkungen."
---

# Passkeys

Hirzla kann Ihre Passkeys (Standard WebAuthn) im Tresor erstellen und aufbewahren und sie dann
nutzen, um Sie bei Websites anzumelden. Alles läuft über die Browsererweiterung, und der Modus ist
**standardmäßig deaktiviert**. Der private Schlüssel verlässt den Kern nie: Er signiert für die
Website, nachdem Sie geklickt haben. Verfügbar seit Version 1.2.0.

Sie benötigen die Hirzla-Erweiterung und ihren nativen Host: siehe
[Erweiterung installieren](../installer/extension.md).

## Passkey-Modus aktivieren { #activer-le-mode-cles-dacces }

1. Öffnen Sie das Fenster der Erweiterung (Hirzla-Symbol oder ++alt+shift+h++).
2. Klicken Sie in der Karte **Clés d'accès** (*Passkeys*), die „Désactivées : Hirzla ne lit aucune
   page.“ (*Deaktiviert: Hirzla liest keine Seite.*) anzeigt, auf **Activer** (*Aktivieren*).
3. Der Browser fragt Sie, ob Sie die Erweiterung auf allen `https`-Websites zulassen: Stimmen Sie
   zu.
4. Die Karte zeigt „Activées : Hirzla propose ses clés d'accès sur les sites en https.“
   (*Aktiviert: Hirzla bietet seine Passkeys auf https-Websites an.*).

Um die Anmeldeanfragen der Websites zu sehen, muss die Erweiterung ein kleines Skript in jede
`https`-Seite einfügen (nur im Hauptframe). Deshalb ist der Modus standardmäßig deaktiviert:
Solange er es ist, liest Hirzla keine Seite. **Désactiver** (*Deaktivieren*) entfernt diese
Skripte und gibt die Berechtigung an den Browser zurück.

!!! warning "Einschränkung"
    In Version 2.2.0 schließt die Berechtigungsabfrage des Browsers das Fenster der Erweiterung
    oft, bevor die Aktivierung abgeschlossen ist. Zeigt die Karte beim erneuten Öffnen noch
    „Désactivées“, klicken Sie erneut auf **Activer**: Die Berechtigung ist bereits erteilt, es
    wird nicht noch einmal gefragt. Laden Sie danach die bereits geöffneten Tabs neu.

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).
    Die Erweiterung aktiviert den Modus auch dann, wenn die Abfrage des Browsers ihr Fenster
    schließt, und erweitert ihn auf bereits geöffnete `https`-Tabs.

## Passkey erstellen { #creer-une-cle-dacces }

1. Wählen Sie bei entsperrtem Tresor auf der Website, dass Sie einen Passkey erstellen möchten
   (oft in den Sicherheitseinstellungen Ihres Kontos).
2. Ein Hirzla-Fenster „Nouvelle clé d'accès“ (*Neuer Passkey*) öffnet sich: „Créer une clé
   d'accès Hirzla pour ce site :“ (*Einen Hirzla-Passkey für diese Website erstellen:*) mit dem
   Namen der Website und des Kontos.
3. Prüfen Sie die oben angezeigte Website und klicken Sie dann auf **Créer la clé d'accès**
   (*Passkey erstellen*).

Der Passkey wird im persönlichen Schließfach Ihres Tresors abgelegt (bei mehreren entsperrten
Tresoren: im Standardtresor, falls er entsperrt ist, sonst im ersten entsperrten Tresor). Wie das
gesamte persönliche Schließfach bleibt er auf diesem Gerät: Im Server-Modus wird er nicht an den
Server gesendet.

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).
    Das Erstellungsfenster bietet die Listen „Casier“ (*Schließfach*) und „Dossier“ (*Ordner*)
    an, um zu wählen, wo der Passkey abgelegt wird.

## Mit einem Passkey anmelden { #se-connecter-avec-une-cle-dacces }

1. Wählen Sie auf der Website die Anmeldung mit einem Passkey.
2. Das Fenster „Connexion par clé d'accès“ (*Anmeldung per Passkey*) listet Ihre Konten für diese
   Website auf: „Se connecter avec :“ (*Anmelden mit:*). Bei mehreren Tresoren zeigt jedes Konto
   „Coffre : alias“ (*Tresor: Alias*).
3. Klicken Sie neben dem gewünschten Konto auf **Utiliser** (*Verwenden*).

Weitere Schaltflächen:

| Schaltfläche | Wirkung |
| --- | --- |
| **Utiliser un autre appareil** (*Anderes Gerät verwenden*) | Gibt die Kontrolle an den Browser zurück, der seinen eigenen Authenticator anbietet (Telefon, Sicherheitsschlüssel, System). |
| **Annuler** (*Abbrechen*) | Lehnt die Anfrage ab; die Website erhält eine Ablehnung. |
| **Réessayer** (*Erneut versuchen*) | Nach einer Fehlermeldung, zum Beispiel sobald der Tresor entsperrt ist. |

Hirzla lässt den Browser allein antworten, ohne sein Fenster zu öffnen, wenn der Modus deaktiviert
ist, wenn der Kern nicht antwortet, wenn es keinen Tresor gibt oder wenn der Tresor entsperrt ist,
aber kein Hirzla-Konto für diese Website existiert. Ist der Tresor gesperrt, öffnet sich das
Fenster und fordert Sie auf, ihn zu entsperren.

### Häufige Meldungen { #messages-frequents }

| Meldung | Was tun |
| --- | --- |
| „Le coffre est verrouillé. Ouvrez-le dans Hirzla, puis cliquez sur Réessayer.“ (*Der Tresor ist gesperrt. Entsperren Sie ihn in Hirzla und klicken Sie dann auf Erneut versuchen.*) | Entsperren Sie den Tresor in der Anwendung, dann **Réessayer**. |
| „Ce site demande une vérification récente…“ (*Diese Website verlangt eine kürzliche Überprüfung …*) | Die Website verlangt, dass Sie Ihre Identität vor Kurzem nachgewiesen haben. Sperren Sie den Tresor in Hirzla und entsperren Sie ihn wieder, dann **Réessayer**. |
| „Une clé d'accès Hirzla existe déjà pour ce compte sur ce site.“ (*Für dieses Konto auf dieser Website gibt es bereits einen Hirzla-Passkey.*) | Verwenden Sie den vorhandenen Passkey. |
| „Ce site demande un algorithme que Hirzla ne prend pas en charge.“ (*Diese Website verlangt einen Algorithmus, den Hirzla nicht unterstützt.*) | Verwenden Sie ein anderes Gerät. |
| „Hirzla ne répond pas. Ouvrez l'application Hirzla, puis cliquez sur Réessayer.“ (*Hirzla antwortet nicht. Öffnen Sie die Hirzla-Anwendung und klicken Sie dann auf Erneut versuchen.*) | Starten Sie die Anwendung. |

Hirzla meldet der Website eine Benutzerüberprüfung nur, wenn der Tresor vor weniger als 5 Minuten
mit dem Master-Passwort oder einer Hardware-Methode entsperrt wurde.

## Schutz vor Phishing { #protection-contre-lhameconnage }

Ein Passkey ist an eine Domain gebunden. Der **Kern** prüft vor jeder Signatur:

- dass die Seite über `https` ausgeliefert wird;
- dass die Domain des Passkeys die Website selbst oder eine übergeordnete Domain ist
  (`exemple.fr` für `compte.exemple.fr`);
- dass diese Domain kein öffentliches Suffix ist (`fr`, `co.uk`, `github.io` …), anhand einer in
  jeder Hirzla-Version fest hinterlegten Liste, ohne Netzwerkzugriff.

Maßgeblich ist der Ursprung, den der Browser angibt, nie der, den die Seite behauptet. Eine
gefälschte Website unter einem anderen Domainnamen kann daher keinen Passkey der echten Website
signieren lassen, selbst wenn die Erweiterung oder der native Host kompromittiert wären. Das
Hirzla-Fenster zeigt die vom Browser gesehene Website („Site vu par le navigateur, en https“,
*Vom Browser gesehene Website, über https*) oder die Domain des Passkeys; die Seite kann in diesem
Fenster weder zeichnen noch klicken.

## In der Anwendung { #dans-lapplication }

Ein Passkey erscheint in der Liste mit dem Typ „Clé d'accès“ (*Passkey*; unter dem Filter
**Tout**, *Alle*). Seine Detailansicht zeigt „Site“ (*Website*), „Identifiant“ (*Benutzername*),
„Nom affiché“ (*Anzeigename*) und erinnert an:

- „Clé privée“ (*Privater Schlüssel*): im Tresor aufbewahrt, nie angezeigt oder kopiert; er
  signiert nur für diese Website, über die Hirzla-Erweiterung;
- „Protection“ (*Schutz*): Ein in einem Tresor aufbewahrter Passkey ist weniger geschützt als ein
  Hardware-Sicherheitsschlüssel: Er ist so exponiert wie eine Datei auf Ihrem Rechner.

Sie können ihn wie jedes Geheimnis als Favorit markieren, in den Papierkorb verschieben oder
löschen. Er lässt sich nicht bearbeiten, und die Anwendung kann keinen erstellen. Die
Befehlszeile listet ihn auf (`hirzla ls`), signiert aber nie.

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    - Ein Passkey in einem Software-Tresor ist weniger geschützt als ein
      Hardware-Sicherheitsschlüssel: Schadsoftware, die Ihre Sitzung kontrolliert, während der
      Tresor entsperrt ist, kann ihn verwenden.
    - Nur der Hauptframe der Seite wird bedient: Eine Passkey-Anmeldung in einem eingebetteten
      Frame läuft über den Browser.
    - Das Aktivieren des Modus fügt ein Skript in jede `https`-Seite ein, und eine Seite kann
      erkennen, dass der Modus aktiviert ist.
    - Nur die Algorithmen ES256 und Ed25519. Kein Import oder Export von Passkeys zu einem
      anderen Passwort-Manager.
    - Hirzla ist nicht als Passkey-Anbieter des Systems (Windows, macOS) registriert: Es
      funktioniert nur in dem Browser, in dem die Erweiterung installiert ist.
    - Der Passkey-Modus liegt außerhalb der für die CSPN-Evaluierung vorgesehenen Konfiguration.

Die genaue Funktionsweise beschreibt
[ADR 0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md)
(auf Französisch).
