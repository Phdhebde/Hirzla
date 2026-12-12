---
title: Das Projekt Hirzla
description: "Das Projekt Hirzla, Open-Source-Passwort-Manager mit Post-Quanten-Kryptografie: Herausgeber, Kontakt, Links, Evaluierung und ehrliche Roadmap."
---

# Das Projekt Hirzla

Hirzla ist ein postquantensicherer Passwort-Tresor, frei (AGPL-3.0-or-later) und kostenlos, für
Windows, macOS und Linux. Er wird von einem unabhängigen Herausgeber in Frankreich entwickelt
und gehört zur Produktreihe Hornn, einem Administrations-Bastion (PAM). Diese Seite sagt, wer
hinter dem Projekt steht, wie Sie es erreichen, wie weit seine Evaluierung ist und woran
gearbeitet wird.

Produktvorstellung: [hirzla.fr](https://hirzla.fr/de/).

## Wer Hirzla entwickelt { #qui-developpe-hirzla }

- **Herausgeber und Rechteinhaber**: Max, Herausgeber als Einzelunternehmer (siehe
  [`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE)).
- **Maintainer des Repositorys**: das GitHub-Konto `Phdhebde`, das die Architekturentscheidungen
  trifft und die Beiträge zusammenführt.

## Kontakt { #contact }

| Thema | Wo |
| --- | --- |
| Allgemeine Frage, Presse, Partnerschaft, Lizenz | contact@hirzla.fr |
| Fehler, Verbesserungsidee | [GitHub-Tickets](https://github.com/Phdhebde/Hirzla/issues/new/choose) |
| Sicherheitslücke | [Private Meldung bei GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new) oder contact@hirzla.fr mit „Sécurité“ (Sicherheit) im Betreff. Siehe [Eine Sicherheitslücke melden](../securite/signaler.md). |
| Verhalten, das gegen den Verhaltenskodex verstößt | contact@hirzla.fr, vertraulich |

## Links { #liens }

| Link | Inhalt |
| --- | --- |
| [hirzla.fr](https://hirzla.fr/de/) | Produktvorstellung |
| [docs.hirzla.fr](https://docs.hirzla.fr/de/) | Diese Dokumentation |
| [GitHub-Repository](https://github.com/Phdhebde/Hirzla) | Quellcode, Spezifikationen, Architekturentscheidungen |
| [Neueste Version](https://github.com/Phdhebde/Hirzla/releases/latest) | Installationsprogramme und Prüfdateien |
| [Versionshinweise](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Änderungen und bekannte Einschränkungen jeder Version |
| [Spezifikationen](../contribuer/specifications.md) | Format, Protokoll, Kryptografie, Sicherheitsvorgaben |

## Veröffentlichte Versionen { #versions-publiees }

| Version | Datum | Wichtigste Neuerungen |
| --- | --- | --- |
| 1.0.0 | 2026-11-17 | Erste Version: Self- und Server-Modus, Erweiterung, CLI, `hirzlad`, SSH- und RDP-Verbindungen |
| 1.1.0 bis 1.1.2 | 2026-11-18 und 19 | Windows Hello, Touch ID, FIDO2-Schlüssel, TOTP-Codes, Ordner, verschlüsselter Export eines Schließfachs |
| 1.2.0 | 2026-11-24 | Passkeys, bearbeitbare Adressen und Labels |
| 2.1.0 | 2026-12-01 | Mehrere Tresore pro Gerät, Einrichtung in vier Schritten, Ihre Geräte und Löschung beim Widerruf, an den Arbeitsplatz gebundener Tresor (macOS) |
| 2.2.0 | 2026-12-03 | Löschen eines Tresors, Ressourcengrenzen von `hirzlad` |

Die Version 2.0.0 wurde nie veröffentlicht: Ihre Neuerungen kamen mit 2.1.0. Die Einzelheiten
Version für Version finden Sie unter [Stand der Funktionen](../decouvrir/fonctions.md).

## Evaluierung und Zertifizierung { #evaluation-et-certification }

Hirzla ist nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde)
entwickelt. Es ist bis heute **weder zertifiziert noch qualifiziert**, und es hat **kein Audit
durch einen unabhängigen Dritten** stattgefunden. Das Projekt strebt eine Certification de
sécurité de premier niveau (CSPN) und anschließend eine Qualifizierung an: Das Dossier ist in
Vorbereitung (Sicherheitsvorgaben im Entwurf, Leitfaden für die sichere Installation,
Verzeichnis der Schnittstellen, interne Prüfung), aber die Evaluierung ist verschoben und ihr
Umfang
([ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md), auf Französisch)
ist noch nicht entschieden. Siehe [Tests, Prüfung und Evaluierung](../securite/evaluation.md).

## Roadmap { #feuille-de-route }

Diese Liste sagt ehrlich, was vorankommt und was nicht verfügbar ist. Sie enthält keine Daten:
Nichts wird versprochen.

### Nächste Version { #prochaine-version }

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).

- **Nur noch Lizenz AGPL-3.0-or-later**, Beitragsvereinbarung in Version 1.1 (für das
  Repository bereits in Kraft).
- **Erweiterung**: Wahl des Schließfachs und des Ordners beim Speichern von Zugangsdaten oder
  eines Passkeys; generiertes Passwort wird gespeichert und dann in der Seite ausgefüllt
  (**Enregistrer et remplir** (*Speichern und ausfüllen*)); zuverlässigere Aktivierung der
  Passkeys.
- **Organisationsrichtlinie** (ADR 0086): Kontotypen und den Arbeitsplätzen auferlegte Regeln,
  über die Befehlszeile (`hirzla organisation`) und auf Serverseite (Richtlinien-Schließfach);
  die Anwendung zeigt bisher nur die Ablehnungsmeldungen an.

### In Entwicklung { #en-developpement }

!!! note "In Entwicklung"
    Nicht in den veröffentlichten Dateien: Die Android- und iOS-Apps existieren im Repository,
    aber keine Version enthält sie. Sie lassen sich nur über ein Entwicklerverfahren
    installieren, und die Android-App hat noch keinen Signaturschlüssel für die Auslieferung
    (ADR 0083, vorgeschlagen).

### Noch nicht verfügbar { #pas-encore-disponible }

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0084, 0086, 0091, 0094…), aber noch nicht implementiert oder noch nicht
    zusammengeführt.

- Update aus einer konfigurierten Quelle (ADR 0094, in Prüfung, außerhalb des
  Entwicklungszweigs).
- Bildschirme „Organisation“ in der Anwendung (ADR 0086).
- Zustimmung eines zweiten Geräts vor jeder Entsiegelung (ADR 0084, vorgeschlagen).
- Abmeldung vom Server beim Löschen eines Tresors (ADR 0091, Teil B).
- Anzeigen und Hinzufügen von Dateianhängen in der Anwendung.
- Automatisches Ausfüllen unter macOS und unter Wayland; Eingabe eines TOTP-Codes (ADR 0072).
- Entsperren über den TPM-Chip (Prototyp außerhalb der veröffentlichten Versionen, ADR 0052).
- Köder-Zugangsdaten, die einen Diebstahl melden.
- Auf Serverseite: Replikation auf drei Knoten (ADR 0029), Siegel per HSM oder TPM, Versand des
  Protokolls an ein SIEM per syslog über TLS (ADR 0022), sauberes Beenden bei `SIGTERM`
  (ADR 0093).
- Signierte Installationsprogramme: Authenticode für Windows (SignPath, nicht aktiv),
  Apple-Signatur für macOS (keine), Erweiterung in den Stores der Browser.

Die bekannten Einschränkungen jeder Version sind in den
[Versionshinweisen](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) und unter
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md) aufgeführt.

## Beitragen { #contribuer }

Der Code steht Beiträgen offen: siehe [Beitragen](../contribuer/index.md) und
[Lizenz](licence.md).
