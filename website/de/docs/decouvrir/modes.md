---
title: Self-Modus und Server-Modus
description: Hirzla läuft eigenständig und offline (Self-Modus) oder verbunden mit einem selbst gehosteten Server hirzlad (Server-Modus), um Schließfächer zu teilen.
---

# Self-Modus und Server-Modus

Hirzla hat zwei Modi. Im **Self-Modus** lebt Ihr Tresor auf Ihrem Rechner, ohne Server und ohne
Konto, und Hirzla öffnet keine Netzwerkverbindung. Im **Server-Modus** ist derselbe Tresor mit
einem Server `hirzlad` verbunden, den Ihre Organisation betreibt; dieser synchronisiert und teilt
Schließfächer, ohne ihren Inhalt lesen zu können.

Die Anwendung, das Tresorformat und die Verschlüsselung sind in beiden Modi dieselben.

| | Self-Modus | Server-Modus |
| --- | --- | --- |
| Für wen | Eine Person, ein isolierter Rechner | Ein Team, eine Organisation, ein sensibler Standort |
| Wo die Geheimnisse liegen | Im lokalen Tresor des Rechners | Im lokalen Tresor jedes Geräts; die **geteilten Schließfächer** haben zusätzlich eine verschlüsselte Kopie auf dem Server |
| Persönliches Schließfach | Auf dem Rechner | Auf jedem Gerät, nie an den Server gesendet |
| Server | Keiner | `hirzlad`, betrieben von Ihrer Organisation (Linux x86-64) |
| Netzwerk | Keines | Nur zum verbundenen Server, während einer Synchronisierung oder einer Freigabeaktion |
| Freigabe | Nein | Geteilte Schließfächer, sechs Rollen, Zustimmungen mehrerer Personen |
| Administration | Keine | Konten, Einladungen, Siegel des Servers, Audit-Protokoll |

## Self-Modus: ein Tresor für Sie { #mode-self-un-coffre-pour-vous }

Sie installieren die Anwendung, wählen ein Master-Passwort, und Ihr Tresor wird zu einer
verschlüsselten Datei auf Ihrem Rechner. Es gibt weder Konto noch Server. Sie sichern ihn wie
jede andere Datei und erstellen ein Wiederherstellungskit für den Fall, dass Sie das
Master-Passwort vergessen.

Diesen Modus wählen Sie für die persönliche Nutzung oder auf einem Rechner, der nicht
kommunizieren darf.

[Erste Schritte](../utiliser/index.md){ .md-button }

## Server-Modus: teilen, ohne seine Geheimnisse anzuvertrauen { #mode-serveur-partager-sans-confier-ses-secrets }

Ihre Organisation betreibt einen Server `hirzlad`. Jedes Gerät behält seinen vollständigen Tresor
und synchronisiert **geteilte Schließfächer** über diesen Server.

![Server-Ansicht von Hirzla: die Liste der geteilten Schließfächer mit Ihrer Rolle und dem Zustand jedes Schließfachs](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Server-Ansicht von Hirzla: die Liste der geteilten Schließfächer mit Ihrer Rolle und dem Zustand jedes Schließfachs](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

- **Der Server ist blind.** Er empfängt verschlüsselte und signierte Operationen, speichert sie
  und verteilt sie weiter. Er besitzt keinen Schlüssel, der ein Geheimnis entsiegeln könnte. Er
  sieht jedoch Metadaten: Größen, Zeitpunkte, Kennungen der Mitglieder und Schließfächer (siehe
  [Blinder Server](../securite/serveur-aveugle.md)).
- **Rechte sind Schlüssel.** Zugang zu einem Schließfach geben heißt, den Schlüssel des
  Schließfachs für die betreffende Person zu verschlüsseln. Der Server kann das nicht an ihrer
  Stelle tun.
- **Offline zuerst.** Sie lesen und ändern Ihre Schließfächer ohne Netzwerk. Die Änderungen gehen
  bei der nächsten Synchronisierung hinaus (standardmäßig alle 5 Minuten) und werden ohne
  Konfliktdialog zusammengeführt. Ein Schreibvorgang, der gleichzeitig mit dem Entzug eines Rechts
  erfolgt, kommt in **Quarantäne** und wartet auf die Entscheidung eines Eigentümers.
- **Alles wird nachvollzogen.** Der Server führt ein verkettetes und signiertes Audit-Protokoll
  ohne jeden Geheimniswert, das sich als Datei exportieren lässt (CEF, JSON) und mit
  `hirzla-audit-verify` offline überprüft werden kann.

### Die Rollen eines Schließfachs { #les-roles-dun-casier }

| Rolle | Lesen | Schreiben | Teilen | Rollen verwalten |
| --- | --- | --- | --- | --- |
| Eigentümer | Ja | Ja | Alle Rollen | Ja: ändert, entzieht, legt das Quorum fest |
| Verwalter | Ja | Ja | Bearbeiter, Leser, Nutzer ohne Einsicht, Prüfer | Nein, und entfernt niemanden |
| Bearbeiter | Ja | Ja | Nein | Nein |
| Leser | Ja | Nein | Nein | Nein |
| Nutzer ohne Einsicht | Nein | Nein | Nein | Nein |
| Prüfer | Nein | Nein | Nein | Nein |

!!! warning "Einschränkung"
    Die Rolle **Nutzer ohne Einsicht** ist nur mit dem Gateway des Bastions Hornn sinnvoll,
    das noch nicht integriert ist. Die Rolle **Prüfer** ist dafür vorgesehen, das Protokoll des
    Schließfachs ohne jeden Wert einzusehen, aber noch zeigt keine Ansicht es an.

Der Administrator des Servers verwaltet Konten und Einladungen. Er hat keinen Zugang zu einem
Schließfach und kann sich diesen auch nicht verschaffen. Siehe
[Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md).

### Mehrere Geräte für dieselbe Person { #plusieurs-appareils-pour-une-meme-personne }

Seit 2.1.0 kann ein weiteres Gerät (zum Beispiel ein zweiter Rechner) Ihrem Konto beitreten: Es
erhält Ihre geteilten Schließfächer, nicht Ihr persönliches Schließfach, und behält sein eigenes
Master-Passwort. Auf einem Rechner nutzt das beitretende Gerät die Kommandozeile
(`hirzla coffres enroler`); die Bestätigung erfolgt in der Anwendung unter
**Serveur › Ajouter un appareil** (*Server › Gerät hinzufügen*). Siehe
[Ihre Geräte](../equipe/appareils.md).

## Vom einen zum anderen wechseln { #passer-de-lun-a-lautre }

Ein Tresor im Self-Modus wird in der Anwendung mit einem Server verbunden
(**Serveur › Rejoindre un serveur** (*Server › Einem Server beitreten*)), mit dem
Einladungslink, den Ihnen der Administrator gegeben hat. Ihre Geheimnisse bleiben in Ihrem
persönlichen Schließfach, das nicht an den Server gesendet wird; die geteilten Schließfächer kommen
hinzu. Siehe [Einem Server beitreten](../equipe/index.md).

!!! warning "Einschränkung"
    Es gibt keine Operation, um einen Server zu verlassen und zum Self-Modus zurückzukehren. Um
    beide Nutzungen getrennt zu halten, registrieren Sie einen zweiten Tresor auf demselben Gerät
    ([Mehrere Tresore](../utiliser/plusieurs-coffres.md)).

!!! info "Nächste Version"
    Auf dem Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).
    Kontotypen (intern, externer Dienstleister, Maschine) und eine von den Eigentümern signierte
    Organisationsrichtlinie, nur über die Kommandozeile. Siehe
    [Kontotypen und Organisationsrichtlinie](../equipe/organisation.md).

## Welchen wählen? { #lequel-choisir }

- Sie sind allein, oder Ihr Rechner ist isoliert: **Self-Modus**.
- Sie müssen Zugangsdaten mit mehreren Personen teilen, wissen, wer worauf Zugriff hat, und das
  nachvollziehbar festhalten: **Server-Modus**.
- Sie haben beide Bedürfnisse: je einen Tresor jeder Art auf demselben Gerät, jeder mit seinem
  eigenen Master-Passwort.
