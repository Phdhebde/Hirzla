---
title: Lizenz AGPL-3.0-or-later
description: "Lizenz von Hirzla: nur AGPL-3.0-or-later, was sie erlaubt, hirzlad ohne Formalitäten im Unternehmen einsetzen, Apache-2.0-Historie und CLA."
---

# Lizenz AGPL-3.0-or-later

!!! note "Übersetzung zur Information"
    Diese Übersetzung dient nur zur Information. Maßgeblich ist die
    [französische Fassung dieser Seite](https://docs.hirzla.fr/aide/licence/).

Hirzla ist freie Software, die unter der **GNU Affero General Public License, Version 3 oder
später** (`AGPL-3.0-or-later`) verbreitet wird. Seit dem 12. Dezember 2026 ist dies seine
einzige Lizenz
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), auf Französisch),
für alle dieselbe und kostenlos. Sie dürfen die Software nutzen, untersuchen, verändern und
weiterverbreiten, privat wie beruflich.

!!! note "Keine Rechtsberatung"
    Diese Seite fasst die Lizenz zusammen, um Ihnen zu helfen. Sie ersetzt weder den Text der
    [Lizenz](https://github.com/Phdhebde/Hirzla/blob/main/LICENSE) noch
    [`LICENSING.md`](https://github.com/Phdhebde/Hirzla/blob/main/LICENSING.md). Wenden Sie sich
    im Zweifel an Ihre Rechtsabteilung.

## Was die AGPL erlaubt und verlangt { #ce-que-lagpl-permet-et-demande }

| Sie | Was die Lizenz verlangt |
| --- | --- |
| nutzen Hirzla, allein oder im Unternehmen, ohne es zu verändern | Nichts. |
| untersuchen den Code, kompilieren ihn | Nichts. |
| **verbreiten** Hirzla, verändert oder nicht (Installationsprogramm, Image, Appliance) | Den entsprechenden Quellcode unter derselben Lizenz bereitstellen, mit den Hinweisen aus `LICENSE` und `NOTICE`. |
| **verändern** Hirzla und lassen Nutzer es **über ein Netzwerk** verwenden | Ihnen den Quellcode Ihrer veränderten Version anbieten (Ziffer 13 der AGPL). Das unterscheidet die AGPL von der GPL. |

## `hirzlad` in Ihrer Organisation einsetzen { #deployer-hirzlad-dans-votre-organisation }

Das ist der häufigste Fall: Sie installieren den Server `hirzlad` und die Hirzla-Arbeitsplätze
für Ihre Teams auf Ihrer eigenen Infrastruktur.

- **Unveränderte Version** (veröffentlichte Dateien oder unverändert aus dem Repository
  kompiliert): keine Formalitäten. Ziffer 13 betrifft nur veränderte Versionen, und der
  Quellcode bleibt im öffentlichen Repository verfügbar.
- **Konfiguration** (Optionen von `hirzlad`, Rollen, Organisationsrichtlinie): Das ist keine
  Veränderung des Programms.
- **Veränderte Version, die nur Ihre Beschäftigten nutzen**: Ihre Nutzer interagieren über das
  Netzwerk mit `hirzlad`; bieten Sie ihnen den Quellcode Ihrer Version an (ein internes
  Repository genügt).
- **Veränderte Version, die Dritten angeboten wird** (Kunden, eigenständige
  Tochtergesellschaften, Öffentlichkeit): Veröffentlichen Sie den Quellcode Ihrer Version unter
  der AGPL.

## Preis { #prix }

Hirzla ist kostenlos, ohne Abonnement und ohne kostenpflichtige Version. Das optionale Angebot
einer kommerziellen Lizenz wurde zurückgezogen; es wird keine andere Lizenz angeboten. Der
Herausgeber kann Dienstleistungen anbieten (Hosting, Support, Integration), die an der Lizenz
der Software nichts ändern.

## Marke { #marque }

Die Lizenz gewährt keine Rechte am Namen „Hirzla“, seinem Logo oder dem Erscheinungsbild aus dem
Ordner `brand/` (die AGPL erlaubt dies, Ziffer 7 e). Eine von Dritten verbreitete abgeleitete
Version trägt einen anderen Namen, sofern der Herausgeber nicht zustimmt.

## Historie { #historique }

| Zeitraum | Lizenz | Was davon bleibt |
| --- | --- | --- |
| Bis 2026-11-15 | keine Lizenz veröffentlicht | Entfällt. |
| Vom 2026-11-15 bis 2026-11-17 | Apache-2.0 ([ADR 0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md), auf Französisch) | Die vor dem 2026-11-17 veröffentlichten Commits bleiben für diejenigen, die sie erhalten haben, unter Apache-2.0 verfügbar. |
| Vom 2026-11-17 bis 2026-12-12 | AGPL, optional mit einer kommerziellen Lizenz des Autors ([ADR 0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md), auf Französisch) | Die Versionen 1.0.0 bis 2.2.0 bleiben unter der AGPL. Die kommerzielle Option ist zurückgezogen. |
| Seit 2026-12-12 | Nur AGPL-3.0-or-later ([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), auf Französisch) | Aktuelle Lizenz. |

Der Grund für den Wechsel zur alleinigen AGPL: eine kostenlose Authenticode-Signatur der
Windows-Installationsprogramme durch die SignPath Foundation zu erhalten, die dafür ein Projekt
ohne kommerzielle Doppellizenz verlangt.

!!! warning "Einschränkung"
    Die auf GitHub veröffentlichten Versionshinweise zu 2.1.0 und 2.2.0 erwähnen noch die
    Doppellizenz aus AGPL und kommerzieller Lizenz. Sie stammen aus der Zeit vor ADR 0095: Die
    geltende Lizenz ist allein die AGPL-3.0-or-later. Die Authenticode-Signatur ist noch nicht
    aktiv.

## Komponenten Dritter { #composants-tiers }

Die Software enthält Komponenten unter anderen, kompatiblen Lizenzen, die in
[`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE) aufgeführt sind, zum Beispiel die
französische Wortliste des Passphrasen-Generators (MIT-Lizenz). Die Lizenzen der
Rust-Abhängigkeiten werden bei jeder Änderung mit `cargo deny` geprüft.

## Beiträge und Beitragsvereinbarung { #contributions-et-accord-de-contribution }

Beiträge werden unter zwei Bedingungen angenommen: eine Zeile `Signed-off-by` in jedem Commit
(DCO) und die Unterzeichnung der Beitragslizenzvereinbarung
([`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), Version 1.1, auf Französisch).
Sie behalten Ihre Urheberrechte und gewähren dem Autor eine Lizenz, die ihm die Wahl der
künftigen Projektlizenz überlässt, verbunden mit der Verpflichtung, jeden Beitrag stets unter
einer freien Lizenz anzubieten. Einzelheiten und aktueller Stand der Vereinbarung:
[Beitragen](../contribuer/index.md#accord-de-contribution-cla).

!!! warning "Einschränkung"
    Die Lizenzwahl für das Go-SDK (`sdk/go`) ist noch offen: Unter der AGPL bindet es
    Programme Dritter, die es einbinden. Eine Linking-Ausnahme oder eine freizügige Lizenz muss
    durch ein ADR entschieden werden.

## Kontakt { #contact }

Fragen zur Lizenz: contact@hirzla.fr. Rechteinhaber: Max, Herausgeber als Einzelunternehmer
(siehe `NOTICE`).
