---
title: "Passwort-Manager auswählen: die Kriterien"
h1: "Wie wählt man einen Passwort-Manager aus?"
description: "Worauf es bei der Wahl eines Passwort-Managers ankommt: offener Code, lokal oder Cloud, Synchronisierung, Teilen, Audits, Plattformen, Preis."
answer: "Wählen Sie einen Passwort-Manager nach Ihrer Bedrohungslage und Ihrer Nutzung: wo die Geheimnisse gespeichert sind, wer die Schlüssel besitzt, auf welchen Geräten Sie sie brauchen, ob Sie mit anderen teilen und ob Code und Audits öffentlich sind. Kein Werkzeug gewinnt in allen Kriterien; das richtige ist das, dessen Grenzen Sie nicht stören."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 1
translationOf: choisir-un-gestionnaire-de-mots-de-passe
productLinks:
  - href: "/de/open-source-passwort-manager/"
    label: "Hirzla, Open-Source-Passwort-Manager"
  - href: "/de/vergleich/"
    label: "Passwort-Manager im Vergleich"
  - href: "/de/offline-passwort-manager/"
    label: "Ein Tresor, der offline funktioniert"
  - href: "/de/server/"
    label: "Der selbst gehostete Server-Modus"
related:
  - de/wo-passwoerter-speichern
  - de/master-passwort-erstellen
  - de/passwoerter-im-team-teilen
sources:
  - label: "ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (2021, auf Französisch)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "CNIL, Passwörter: Empfehlungen, um die eigene Sicherheit im Griff zu behalten (2022, auf Französisch)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "Cybermalveillance.gouv.fr, Warum und wie man seine Passwörter gut verwaltet (auf Französisch)"
    href: "https://www.cybermalveillance.gouv.fr/tous-nos-contenus/bonnes-pratiques/mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
---

## Warum einen Passwort-Manager verwenden?

Mit einem Passwort-Manager haben Sie für jeden Dienst ein langes, zufälliges und unterschiedliches Passwort, ohne sich eines davon merken zu müssen. Das ist der einzige realistische Weg, nie ein Passwort wiederzuverwenden, und erst die Wiederverwendung macht aus dem Leak einer Website die Kompromittierung all Ihrer Konten.

Die ANSSI (die französische Cybersicherheitsbehörde) empfiehlt in ihren Empfehlungen zur Authentifizierung ausdrücklich, „einen Passwort-Tresor zu verwenden“. Auch Cybermalveillance.gouv.fr, die staatliche französische Hilfeplattform, rät dazu, statt Passwörter aufzuschreiben oder in einer ungeschützten Datei aufzubewahren. Das NIST verlangt in seiner Veröffentlichung SP 800-63B von Websites, Passwort-Manager und das Einfügen aus der Zwischenablage zuzulassen.

Die Frage lautet also nicht „Brauche ich einen Passwort-Manager?“, sondern „Welchen, für welchen Zweck?“.

## Mit Ihrem Bedrohungsmodell beginnen

Der richtige Passwort-Manager hängt davon ab, wovor Sie sich schützen wollen. Bevor Sie Funktionen vergleichen, beantworten Sie vier Fragen:

1. **Wer könnte Ihre Passwörter haben wollen?** Ein Gelegenheitsdieb, Schadsoftware auf Ihrem Rechner, ein Angreifer, der es auf Ihr Unternehmen abgesehen hat, ein Hoster, der kompromittiert werden könnte.
2. **Wo müssen Sie sie verwenden?** Auf einem einzigen Computer, auf mehreren Computern, auf einem Telefon, auf einem Rechner ohne Internetzugang.
3. **Mit wem teilen Sie sie?** Mit niemandem, mit Ihrer Familie, mit einem Team, mit Dienstleistern.
4. **Was wäre am schlimmsten?** Ein Leak (jemand liest Ihre Geheimnisse) oder ein Verlust (Sie kommen nicht mehr an sie heran).

Eine Einzelperson an einem Computer hat nicht dieselben Bedürfnisse wie ein Betriebsteam, das Administratorzugänge teilt. Die folgenden Kriterien wiegen je nach Ihren Antworten unterschiedlich schwer.

## Lokal oder Cloud: Wo liegen Ihre Geheimnisse?

Das ist das erste Kriterium, weil es festlegt, wer eine Kopie Ihrer verschlüsselten Daten besitzt. Es gibt drei große Architekturen:

| Architektur | Wo die verschlüsselte Datenbank liegt | Vorteil | Worauf zu achten ist |
| --- | --- | --- | --- |
| Lokal | Eine Datei auf Ihrem Rechner | Kein Dritter besitzt eine Kopie; funktioniert ohne Netzwerk | Sicherung und Synchronisierung sind Ihre Sache |
| Onlinedienst (Cloud) | Beim Anbieter und zwischengespeichert auf Ihren Geräten | Synchronisierung und Zugriff überall, ohne Aufwand | Sie hängen vom Anbieter und seiner Infrastruktur ab |
| Selbst gehostet | Auf einem Server Ihrer Organisation | Synchronisierung und Teilen ohne externen Dritten | Ein Server muss installiert und betrieben werden |

In allen drei Fällen verschlüsselt ein guter Passwort-Manager die Geheimnisse **auf dem Gerät**, bevor irgendetwas übertragen wird, mit einem aus Ihrem Master-Passwort abgeleiteten Schlüssel: Das ist die [Ende-zu-Ende-Verschlüsselung](/de/glossar/#chiffrement-de-bout-en-bout). Prüfen Sie das in der technischen Dokumentation, nicht nur auf der Startseite. Ein Dienst, der Ihr Master-Passwort „zurücksetzen“ und Ihnen Ihre Daten zurückgeben kann, besitzt auf die eine oder andere Weise etwas, womit er sie entschlüsseln kann.

## Synchronisierung und Geräte

In der Praxis gibt oft die Synchronisierung den Ausschlag. Stellen Sie sich drei Fragen:

- **Welche Plattformen?** Windows, macOS, Linux, Android, iOS. Prüfen Sie die Mindestversionen und bei macOS die unterstützten Prozessoren.
- **Wie wird synchronisiert?** Über den Dienst des Anbieters, über Ihren eigenen Server oder durch Kopieren einer Datei (synchronisierter Ordner, USB-Stick).
- **Was passiert offline?** Ein guter Passwort-Manager behält eine lokale Kopie, die ohne Netzwerk nutzbar ist, und führt Änderungen bei der Rückkehr zusammen.

## Browsererweiterung und Ausfüllen

Die Browsererweiterung erspart das Kopieren und Einfügen von Passwörtern, ist aber auch eine Angriffsfläche. Sehen Sie sich an, wie sie entscheidet, ein Feld auszufüllen:

- **Ausfüllen auf Anforderung oder automatisch?** Automatisches Ausfüllen beim Laden der Seite ist bequemer, aber exponierter: Eine präparierte Seite oder ein unsichtbares Feld kann ein Passwort erhalten, ohne dass Sie es bemerken.
- **Abgleich der Adresse.** Eine Erweiterung, die die exakte Herkunft (Host und `https`) prüft, schützt besser vor Phishing als ein ungefährer Abgleich des Domainnamens.
- **Vertrieb.** Eine in den Stores der Browser veröffentlichte Erweiterung lässt sich einfach installieren und aktualisieren; eine manuelle Installation erfordert mehr Schritte.

## Teilen

Wenn Sie Passwörter teilen müssen, muss der Passwort-Manager das ermöglichen, ohne die Geheimnisse im Klartext offenzulegen. Prüfen Sie, ob das Teilen Ende-zu-Ende-verschlüsselt bleibt, ob es Rollen gibt (nur lesen, schreiben, verwalten), ob sich ein Zugriff entziehen lässt und ob ein Protokoll zeigt, wer was getan hat. Der Ratgeber [Passwörter im Team teilen, ohne sie offenzulegen](/de/ratgeber/passwoerter-im-team-teilen/) erläutert diese Grundsätze im Einzelnen.

## Transparenz: offener Code und Audits

Ein Passwort-Manager verlangt von Ihnen vollständiges Vertrauen; Transparenz erlaubt es, dieses Vertrauen zu überprüfen, statt es vorauszusetzen. Drei Punkte zählen:

- **Ist der Code öffentlich?** Offener Quellcode erlaubt jedem, die Verschlüsselung, das Fehlen von Telemetrie und das tatsächliche Verhalten der Software zu prüfen. Er garantiert nicht, dass es keine Sicherheitslücke gibt, aber er ermöglicht es, danach zu suchen.
- **Gibt es veröffentlichte externe Audits?** Ein Audit durch ein unabhängiges Unternehmen mit öffentlichem Bericht ist ein starkes Signal. Achten Sie auf Datum und Umfang: Ein fünf Jahre altes Audit einer anderen Version sagt heute wenig aus.
- **Sind die Algorithmen Standard?** Seien Sie misstrauisch gegenüber jeder „proprietären Kryptografie“. Suchen Sie nach veröffentlichten und anerkannten Primitiven: AES-256-GCM für die Verschlüsselung, [Argon2id](/de/glossar/#argon2id) oder ein Äquivalent für die Ableitung des Schlüssels aus dem Master-Passwort.

Achten Sie auch auf die Lieferkette: veröffentlichte Prüfsummen, signierte Installationsprogramme, Herkunftsnachweis, Software-Stückliste (SBOM).

## Preis und Fortbestand

Der Preis zählt weniger als der Fortbestand Ihrer Daten. Kostenlos, Abonnement oder Lizenz: Fragen Sie sich vor allem, was passiert, wenn der Anbieter verschwindet oder seine Bedingungen ändert. Können Sie Ihre Geheimnisse in ein offenes Format exportieren? Funktioniert die Software auch ohne den Dienst des Anbieters? Ein dokumentiertes Format und eine Import- und Exportfunktion sind Ihre Versicherung.

## Wiederherstellung bei Vergessen

Ein gut konzipierter Passwort-Manager kann Ihr Master-Passwort nicht für Sie wiederherstellen. Er muss daher einen Ausweg bieten, den Sie kontrollieren: ein Wiederherstellungskit oder einen Wiederherstellungsschlüssel, idealerweise auf mehrere Vertrauenspersonen aufteilbar. Prüfen Sie, ob es diesen Ausweg gibt, bevor Sie Ihre Geheimnisse hineinlegen. Siehe [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/).

## Checkliste

Diese Tabelle fasst die Fragen zusammen, die Sie jedem Passwort-Manager stellen sollten, den Sie in Betracht ziehen.

| Kriterium | Zu stellende Frage | Warum |
| --- | --- | --- |
| Ende-zu-Ende-Verschlüsselung | Werden die Geheimnisse auf dem Gerät verschlüsselt, bevor irgendetwas übertragen wird? | Sonst kann der Hoster sie lesen |
| Ableitung des Master-Passworts | Welcher Algorithmus (Argon2id, scrypt, PBKDF2) und mit welchen Parametern? | Er bremst Versuche an einer gestohlenen Kopie |
| Quellcode | Ist er öffentlich und unter freier Lizenz? | Auch von anderen als dem Anbieter überprüfbar |
| Audits | Ist ein aktuelles externes Audit veröffentlicht? | Unabhängiger Blick |
| Speicherung | Lokal, Cloud oder selbst gehostet? | Wer eine Kopie besitzt |
| Offline | Funktioniert er ohne Netzwerk? | Verfügbarkeit, isolierte Rechner |
| Plattformen | Werden Ihre Systeme und Telefone unterstützt? | Täglicher Gebrauch |
| Erweiterung | Ausfüllen auf Anforderung, auf der exakten Herkunft? | Phishing, präparierte Seiten |
| Teilen | Rollen, Widerruf, Protokoll? | Arbeit im Team |
| Wiederherstellung | Welcher Ausweg, wenn Sie das Master-Passwort vergessen? | Sonst endgültiger Verlust |
| Import und Export | Offene Formate (CSV, KDBX)? | Eines Tages das Werkzeug wechseln |
| Telemetrie | Sendet die Software Daten an den Anbieter? | Vertraulichkeit |

## Wo Hirzla steht

Hirzla ist ein freier (AGPL-3.0) und kostenloser Passwort-Manager für Windows, macOS (Apple-Chip) und Linux. Er erfüllt manche Kriterien dieses Ratgebers gut und andere noch nicht; hier beide Spalten.

**Was Hirzla tut:**

- Lokaler verschlüsselter Tresor, ohne Konto und ohne Telemetrie, [vollständig offline](/de/offline-passwort-manager/) nutzbar (Self-Modus).
- Synchronisierung und Teilen über einen Server, den Sie selbst hosten, `hirzlad`, der kein Geheimnis entsiegeln kann ([Server-Modus](/de/server/)).
- Master-Passwort mit Argon2id abgeleitet (mindestens 64 MiB Speicher, pro Rechner kalibriert), Verschlüsselung mit AES-256-GCM, hybrider klassischer und [Post-Quanten-](/de/post-quanten/)Schlüsselaustausch.
- Vollständig veröffentlichter Code, Primitive aus auditierten Bibliotheken, Wiederherstellungskit mit Anteilen, Import aus KeePass (KDBX 3.1 und 4) und CSV.
- Erweiterung für Firefox und Chromium, die auf Anforderung und auf der exakten Herkunft ausfüllt.

**Was Hirzla heute nicht tut:**

- Die mobilen Apps für Android und iOS sind in Entwicklung und noch nicht veröffentlicht.
- Die Erweiterung ist nicht in den Stores der Browser: Sie wird von Hand installiert.
- Keine Weboberfläche, kein vom Herausgeber gehosteter Dienst.
- Bisher kein veröffentlichtes unabhängiges externes Audit. Hirzla wurde nach den Empfehlungen der ANSSI entwickelt. Es ist bisher weder zertifiziert noch qualifiziert.
- Die Installationsprogramme sind weder mit Authenticode noch von Apple signiert: Windows und macOS zeigen bei der Installation eine Warnung an.
- Die Oberfläche der Anwendung ist derzeit nur auf Französisch verfügbar.

Wenn Sie schon heute ein Telefon brauchen, erfüllt Hirzla Ihren Bedarf noch nicht. Wenn Sie einen lokalen oder selbst gehosteten Tresor ohne Abhängigkeit von einem Onlinedienst suchen, lohnt sich ein Vergleich mit den anderen. Der [Vergleich der Passwort-Manager](/de/vergleich/) stellt Hirzla anderen Werkzeugen gegenüber, und die Seite [Hirzla, Open-Source-Passwort-Manager](/de/open-source-passwort-manager/) beschreibt, was er enthält.

## Und dann?

Ist das Werkzeug gewählt, bleiben zwei Entscheidungen: wo die Datenbank und ihre Sicherungen liegen und welches Master-Passwort Sie wählen. Die Ratgeber [Wo speichert man Passwörter sicher?](/de/ratgeber/wo-passwoerter-speichern/) und [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/) beantworten diese Fragen. Für die Installation von Hirzla beschreibt die Dokumentation [die Installation auf jedem System](https://docs.hirzla.fr/de/installer/).
