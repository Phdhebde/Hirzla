---
title: "Passwörter im Team sicher teilen"
h1: "Wie teilt man Passwörter im Team, ohne sie offenzulegen?"
description: "Passwörter im Team teilen ohne E-Mail und Tabelle: Ende-zu-Ende-Verschlüsselung, minimale Rechte, Rollen, Widerruf, Rotation, Audit-Protokoll."
answer: "Um Passwörter im Team zu teilen, ohne sie offenzulegen, nutzen Sie ein Werkzeug, das sie für jede berechtigte Person Ende-zu-Ende verschlüsselt, mit Rollen, Widerruf und Audit-Protokoll, niemals eine E-Mail, einen Messenger oder eine Tabelle. Verlässt jemand das Team, ändern Sie bei den betroffenen Diensten die Passwörter, die diese Person lesen konnte."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 5
translationOf: partager-des-mots-de-passe-en-equipe
productLinks:
  - href: "/de/server/"
    label: "Der Server-Modus: ein selbst gehosteter blinder Server"
  - href: "/de/unternehmen/"
    label: "Hirzla für Teams und Unternehmen"
  - href: "/de/sicherheit/"
    label: "Sicherheitsmodell von Hirzla"
related:
  - de/passwort-manager-auswaehlen
  - de/anssi-cnil-empfehlungen
  - de/nach-einem-passwort-leak
sources:
  - label: "ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (2021, auf Französisch)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "Cybermalveillance.gouv.fr, Warum und wie man seine Passwörter gut verwaltet (auf Französisch)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "RFC 9162, Certificate Transparency Version 2.0 (Merkle-Baum)"
    href: "https://www.rfc-editor.org/rfc/rfc9162"
  - label: "Hirzla, Rollen und Rechte (docs/roles.md, auf Französisch)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md"
  - label: "Hirzla, Transparenzprotokoll der Schlüssel (docs/transparence.md, auf Französisch)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md"
---

## Warum das Teilen eine Schwachstelle ist

Das Teilen von Passwörtern ist oft das schwächste Glied eines Teams, weil es unter Zeitdruck mit dem nächstbesten Werkzeug geschieht. Ein Zugang zum Router, zum Konto eines Lieferanten oder zu einer Administrationskonsole landet in einer E-Mail, einer Chatnachricht oder einer Tabelle und bleibt dort jahrelang.

Viele Zugänge können jedoch nicht personenbezogen sein: das einzige Konto eines Dienstes, ein Netzwerkgerät, ein Notfallkonto. Ratgeber für Privatanwender wiederholen „Teilen Sie Ihre Passwörter niemals“; für Ihre persönlichen Konten stimmt das. Bei gemeinsamen Konten lautet die Frage, wie man teilt, **ohne offenzulegen**.

## Was Sie nicht tun sollten

Die üblichen Kanäle hinterlassen Klartextkopien außerhalb jeder Kontrolle. Die Tabelle fasst die häufigsten zusammen.

| Kanal | Warum das riskant ist |
| --- | --- |
| E-Mail | Kopien beim Absender, beim Empfänger, auf den Mailservern und in den Sicherungen; Weiterleitung möglich; kein Widerruf |
| Messenger | Verlauf wird aufbewahrt und auf mehreren Geräten synchronisiert, manchmal beim Anbieter; leicht durchsuchbar |
| Tabelle oder geteiltes Dokument | Eine einzige Datei, die alles enthält, oft breit geteilt, ohne Spur, wer was gelesen hat |
| Haftzettel, Whiteboard | Für alle Besucher lesbar, versehentlich fotografiert |
| Am Telefon diktiertes, dann notiertes Passwort | Unkontrollierte Kopie beim Empfänger |

Selbst verschlüsselt schützt eine per E-Mail verschickte Datei nichts, wenn ihr Passwort in derselben Nachricht steht. Und in all diesen Fällen ist es unmöglich, einer Person den Zugriff zu entziehen: Sie behält ihre Kopie.

## Die Grundsätze sicheren Teilens

Sicheres Teilen beruht auf fünf Grundsätzen, die unabhängig vom Werkzeug gelten.

### Ende-zu-Ende-Verschlüsselung

Das Passwort muss auf dem Rechner der teilenden Person verschlüsselt und erst auf den Rechnern der Berechtigten entschlüsselt werden. Der Server oder Dienst, der die Daten transportiert, darf es niemals lesen können. Das nennt man [Ende-zu-Ende-Verschlüsselung](/de/glossar/#chiffrement-de-bout-en-bout): Ein kompromittierter Hoster liefert dann nur unlesbare Daten.

### Minimale Rechte

Jede Person darf nur auf die Passwörter zugreifen, die sie braucht. In der Praxis gruppiert man die Geheimnisse nach Bereich (Netzwerk, Buchhaltung, Produktion) und gewährt Zugriff auf die Gruppe, statt alles in einen einzigen gemeinsamen Tresor zu legen.

### Getrennte Rollen

Ein Passwort lesen, es ändern, es mit anderen teilen und die Zugriffe verwalten sind vier verschiedene Rechte. Wer einen Zugang benutzen muss, braucht nicht die Möglichkeit, ihn an jemand anderen weiterzugeben. Ein Prüfer muss unter Umständen wissen, wer worauf zugegriffen hat, ohne ein einziges Geheimnis zu sehen.

### Widerruf und Rotation

Einer Person den Zugriff zu entziehen, muss jederzeit möglich sein und das Lesen **künftiger** Geheimnisse verhindern. Doch nichts kann löschen, was sie bereits gelesen hat: Wer ein Passwort lesen konnte, konnte es kopieren. Der einzige wirkliche Schutz nach einem Weggang ist die **Rotation**: bei jedem Dienst das Passwort ändern, das die Person kannte.

### Ein Audit-Protokoll

Ein [Audit-Protokoll](/de/glossar/#journal-d-audit) zeigt, wer was hinzugefügt, geändert, geteilt oder entfernt hat, und wann. Es muss gegen nachträgliche Änderung geschützt sein und darf keinen einzigen Geheimniswert enthalten, sonst wird es selbst zum Leak.

## Wie Hirzla es macht: der Server-Modus

Hirzla teilt Passwörter im Server-Modus über **Schließfächer**, mit einem `hirzlad`-Server, den Ihre Organisation selbst hostet. Ein Schließfach ist eine Gruppe von Geheimnissen mit denselben Mitgliedern. Das Teilen läuft über keinen Dienst des Herausgebers.

### Ein blinder Server

Der `hirzlad`-Server empfängt, speichert und protokolliert kein Geheimnis im Klartext und keinen Schlüssel, der eines entschlüsseln könnte. Er legt verschlüsselte und signierte Blöcke ab und verteilt sie weiter. Jeder Rechner behält eine vollständige Kopie seiner Schließfächer und funktioniert offline; Änderungen werden bei der erneuten Verbindung zusammengeführt, ohne Konflikte, die von Hand gelöst werden müssten. Der Server baut keine ausgehende Verbindung auf. Er sieht dagegen Metadaten: Kennungen, Größen, Verbindungszeiten, Abfolge der Operationen, aber keinen Inhalt und keinen Schließfachnamen. Siehe [der blinde Server](/de/glossar/#serveur-aveugle).

### Rechte sind Schlüssel

In Hirzla heißt Zugriff auf ein Schließfach gewähren, den Schlüssel dieses Schließfachs für die Geräte der Person zu verschlüsseln. Das Leserecht ist keine Zeile in einer Datenbank, die der Server ändern könnte: Ohne den Schlüssel liest man nichts. Der Server kann sich also weder selbst ein Recht gewähren noch eines vergeben. Der Serveradministrator verwaltet die Konten und hat auf kein Schließfach Zugriff.

Beim Hinzufügen eines Mitglieds lässt Hirzla Sie den **Fingerabdruck** seines Schlüssels mündlich abgleichen, damit Sie sicher sind, dass Sie für die richtige Person verschlüsseln und nicht für einen untergeschobenen Schlüssel.

### Die Rollen eines Schließfachs

Fünf Rollen decken die üblichen Bedürfnisse ab:

| Rolle | Lesen | Schreiben | Teilen | Rollen verwalten |
| --- | --- | --- | --- | --- |
| Eigentümer | Ja | Ja | Ja | Ja |
| Verwalter | Ja | Ja | Ja | Nein |
| Bearbeiter | Ja | Ja | Nein | Nein |
| Leser | Ja | Nein | Nein | Nein |
| Prüfer | Nein | Nein | Nein | Nein (sieht das Protokoll des Schließfachs, ohne Werte) |

Teilen heißt, die Rollen Bearbeiter, Leser oder Prüfer zuzuweisen; nur ein Eigentümer ernennt einen Eigentümer oder Verwalter. Um ein einzelnes Geheimnis zu teilen, legt man es in ein eigenes Schließfach: Wer den Schlüssel eines Schließfachs hat, liest alle seine Geheimnisse.

### Entscheidungen zu mehreren: das Quorum

Manche Entscheidungen kann nicht eine einzelne Person treffen. Ein Eigentümer entfernt allein einen Eigentümer, der nach ihm ernannt wurde; einen **dienstälteren** Eigentümer zu entfernen oder herabzustufen oder die Regel selbst zu ändern, erfordert die signierte Zustimmung mehrerer Eigentümer: ein [Quorum](/de/glossar/#quorum) von standardmäßig 2, pro Schließfach von 2 bis 16 einstellbar. Mit zwei Eigentümern und dem Standard-Quorum kann der jüngere den älteren nicht entfernen: Dazu muss ein dritter ernannt werden.

### Die Quarantäne

Eine Änderung, die von einem bereits entfernten Mitglied oder Gerät stammt, kann legitim sein (offline vor dem Entfernen geschrieben) oder nicht. Hirzla entscheidet das nicht allein: Sie kommt in [Quarantäne](/de/glossar/#quarantaine), wird weder angewendet noch verbreitet, und ein Eigentümer nimmt sie an oder lehnt sie ab. Fällt innerhalb der Frist des Schließfachs, standardmäßig 7 Tage, keine Entscheidung, wird sie abgelehnt.

### Das Transparenzprotokoll der Schlüssel

In einem Ende-zu-Ende-System verteilt der Server die öffentlichen Schlüssel; würde er einen davon austauschen, könnte er das nächste Teilen abfangen. Hirzla schützt sich davor mit einem [Transparenzprotokoll](/de/glossar/#registre-de-transparence), das nur Ergänzungen zulässt und als Merkle-Baum nach RFC 9162 aufgebaut ist. Jeder Rechner repliziert und prüft es selbst, umhüllt einen Schließfachschlüssel nur für einen im Protokoll eingetragenen Schlüssel und warnt, wenn ein unbekanntes Gerät unter dem Namen seines Mitglieds eingetragen wird. Ein ausgetauschter Schlüssel oder voneinander abweichende Ansichten, die zwei Rechnern präsentiert werden, werden so erkennbar.

### Widerruf und Protokoll

Ein Mitglied zu entfernen rotiert den Schlüssel des Schließfachs: Die Geheimnisse werden unter einem neuen Schlüssel neu versiegelt, den die entfernte Person nicht erhält. Ein verlorenes Gerät kann einzeln widerrufen werden, ohne die anderen Geräte seines Eigentümers zu berühren. Der Server führt ein verkettetes und signiertes Audit-Protokoll, das sich in Ihr Überwachungswerkzeug exportieren lässt und keinen Geheimniswert enthält.

## Die Grenzen, die Sie kennen sollten

Kein Werkzeug zum Teilen kann zurückholen, was bereits gelesen wurde. Das tut Hirzla nicht oder noch nicht:

- **Eine entfernte Person behält, was sie bereits gelesen hat.** Die Rotation des Schließfachschlüssels schützt künftige Werte, nicht die, die sie gesehen oder kopiert hat. Ändern Sie nach dem Entfernen bei den betroffenen Diensten die Passwörter, die sie lesen konnte.
- **Teilen erfordert einen Server.** Ohne `hirzlad` können Sie einer Kollegin oder einem Kollegen nur eine verschlüsselte Kopie eines Schließfachs übergeben, einmalig und nicht synchronisiert, deren Passwort über einen anderen Kanal übermittelt wird. Eine übergebene Kopie lässt sich nicht zurückholen.
- **Den Server betreiben Sie selbst.** `hirzlad` läuft unter Linux x86-64; Installation, Zertifikate und die Verwahrung der Anteile seines Siegels liegen bei Ihnen.
- **Keine veröffentlichte mobile App und keine Weboberfläche.** Die Teammitglieder nutzen die Desktop-Anwendung (Windows, macOS mit Apple-Chip, Linux), die Erweiterung oder die Befehlszeile. Die Anwendung ist derzeit nur auf Französisch verfügbar.
- **Bisher kein veröffentlichtes unabhängiges externes Audit.** Hirzla wurde nach den Empfehlungen der ANSSI (der französischen Cybersicherheitsbehörde) entwickelt. Es ist bisher weder zertifiziert noch qualifiziert.

## Womit Sie anfangen

Erfassen Sie zuerst die geteilten Zugänge Ihres Teams und die Orte, an denen sie herumliegen (E-Mails, Tabellen, Messenger), gruppieren Sie sie dann nach Bereich und legen Sie fest, wer jeden einzelnen lesen, ändern und verwalten soll. Sobald die Geheimnisse in ein geeignetes Werkzeug umgezogen sind, ändern Sie diejenigen, die im Klartext kursiert sind: Sie müssen als offengelegt gelten.

Für Hirzla stellt die Seite [Server-Modus](/de/server/) die Architektur vor, die Seite [Hirzla für Unternehmen](/de/unternehmen/) die Nutzung im Team, und die Dokumentation beschreibt [das Teilen eines Schließfachs](https://docs.hirzla.fr/de/equipe/casiers-partages/) und [die Installation des Servers](https://docs.hirzla.fr/de/administrer/). Die Ratgeber [Empfehlungen von ANSSI und CNIL](/de/ratgeber/anssi-cnil-empfehlungen/) und [Was tun nach einem Passwort-Leak?](/de/ratgeber/nach-einem-passwort-leak/) ergänzen diesen.
