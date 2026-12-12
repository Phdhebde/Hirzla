---
title: Beitragen
description: "Zu Hirzla, dem Open-Source-Passwort-Manager, beitragen: Fehler melden, eine Änderung vorschlagen, DCO, Beitragsvereinbarung (CLA) und Regeln."
---

# Beitragen

Diese Seite erklärt, wie Sie ein Problem melden, eine Änderung am Code oder an der
Dokumentation von Hirzla vorschlagen und welche Regeln ein Beitrag einhalten muss, um angenommen
zu werden. Der Code liegt auf [GitHub](https://github.com/Phdhebde/Hirzla), unter der Lizenz
[AGPL-3.0-or-later](../aide/licence.md).

## Einen Fehler melden oder eine Idee vorschlagen { #signaler-un-bogue-ou-proposer-une-idee }

Eröffnen Sie ein Ticket auf [GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) mit
einer der beiden angebotenen Vorlagen (auf Französisch):

- **Signaler un bogue** (*Einen Fehler melden*): ein unerwartetes Verhalten der Anwendung, der
  Befehlszeile, der Erweiterung oder des Servers. Geben Sie die Version an (`hirzla --version`,
  oder Réglages › Sécurité › Coffre (*Einstellungen › Sicherheit › Tresor*), Zeilen „Version du
  noyau“ (*Version des Kerns*) und „Version de l'application“ (*Version der Anwendung*)), das
  System und die Schritte zum Reproduzieren.
- **Proposer une amélioration** (*Eine Verbesserung vorschlagen*): was Sie tun möchten und warum
  das heute schwierig ist.

Fügen Sie niemals ein Geheimnis, eine Datei `.hirzla`, einen Anteil eines Wiederherstellungskits
oder ein nicht durchgesehenes Protokoll in ein Ticket ein.

!!! warning "Eine Sicherheitslücke wird nicht in einem öffentlichen Ticket gemeldet"
    Nutzen Sie die [private Meldung bei GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
    oder schreiben Sie an contact@hirzla.fr mit „Sécurité“ (Sicherheit) im Betreff. Siehe
    [Eine Sicherheitslücke melden](../securite/signaler.md).

Der Maintainer verfolgt die Arbeit in einem internen Werkzeug (Tickets `HIR-NN`). Darum müssen
Sie sich nicht kümmern: Er verknüpft Ihr Ticket oder Ihren Pull-Request selbst.

## Eine Änderung vorschlagen { #proposer-une-modification }

1. Lesen Sie [`CLAUDE.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLAUDE.md) und
   [`CONTRIBUTING.md`](https://github.com/Phdhebde/Hirzla/blob/main/CONTRIBUTING.md) (auf
   Französisch). Die Regeln aus `CLAUDE.md` gelten für alle Beitragenden, ob Mensch oder nicht.
2. Wenn Ihre Änderung eine Designentscheidung berührt, eröffnen Sie zuerst ein ADR (siehe
   unten). Der Code kommt danach.
3. Erstellen Sie einen Zweig ausgehend von `dev`. Benennen Sie ihn nach der Art der Änderung
   und mit einer kurzen Beschreibung, zum Beispiel `fix/import-csv-separateur`. Der Maintainer
   ergänzt bei Bedarf die Ticketkennung.
4. Erstellen Sie Commits im Format [Conventional Commits](https://www.conventionalcommits.org/),
   **auf Englisch**: `feat(crypto): …`, `fix(vault): …`, `docs(adr): …`. Jeder Commit trägt eine
   Zeile `Signed-off-by` (siehe unten).
5. Bevor Sie den Pull-Request eröffnen, lassen Sie die vier Prüfungen durchlaufen
   (Einzelheiten unter [Aus den Quellen bauen](compiler.md)):

    ```sh
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo deny check
    ```

6. Eröffnen Sie den Pull-Request **gegen `dev`**, nie gegen `main`. Füllen Sie die Vorlage aus:
   Gegenstand (mit Nennung des betreffenden ADR), neue Abhängigkeiten einzeln begründet,
   Prüfkästchen und Prüfliste.

### Zweige `dev` und `main` { #branches-dev-et-main }

| Zweig | Aufgabe |
| --- | --- |
| `dev` | Arbeitszweig. Jeder Zweig geht von ihm aus, jeder Pull-Request kehrt zu ihm zurück. |
| `main` | Veröffentlichte Versionen. Nur der Versions-Pull-Request geht von `dev` nach `main`. |

Was in `dev` zusammengeführt ist, ist noch nicht in einer veröffentlichten Version enthalten: Die
Dokumentation kennzeichnet das mit dem Kasten „Nächste Version“.

### Sprache { #langue }

Code, Bezeichner, Kommentare und Commit-Nachrichten sind auf Englisch. Die Dokumentation in
`docs/` und die Oberflächentexte entstehen zuerst auf Französisch, mit dem durch das
[Glossar](../aide/glossaire.md) und das [Erscheinungsbild](charte.md) festgelegten Vokabular.

### Prüfung { #relecture }

Jeder Pull-Request wird anhand dieser Liste geprüft:

- kein Geheimnis in einem Protokoll, einem Fehler, einem `Debug` oder einem Test;
- jedes Geheimnis steckt in einem Typ, der sich selbst überschreibt (`zeroize`);
- Vergleiche von Geheimnissen erfolgen in konstanter Laufzeit;
- jede erwartete Ablehnung hat ihren Negativtest;
- keine neue, nicht begründete Abhängigkeit;
- die betreffende Dokumentation und das ADR sind aktuell.

Jede Änderung an `crates/hirzla-crypto`, an `crates/hirzla-keystore` oder am Tresorformat
erfordert zusätzlich die Prüfung durch den Kryptografie-Verantwortlichen des Projekts.

## DCO: die Zeile `Signed-off-by` { #dco-la-ligne-signed-off-by }

Jeder Commit muss eine Zeile `Signed-off-by` gemäß dem
[Developer Certificate of Origin](https://developercertificate.org) tragen. Sie bestätigt Commit
für Commit, dass Sie berechtigt sind, diesen Code einzureichen.

1. Fügen Sie sie jedem Commit mit `git commit -s` hinzu.
2. Sie muss Ihren echten Namen und die Adresse Ihres GitHub-Kontos enthalten.
3. Um bereits erstellte Commits zu korrigieren: `git rebase --signoff origin/dev`, dann pushen
   Sie Ihren Zweig erneut.

## Beitragsvereinbarung (CLA) { #accord-de-contribution-cla }

Zusätzlich zum DCO verlangt Hirzla die Unterzeichnung einer Beitragslizenzvereinbarung,
[`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md) (auf Französisch), Version 1.1
vom 2026-12-12 (sie ersetzt die Version 1.0 vom 2026-11-17).

**Was die Vereinbarung sagt, zusammengefasst** (maßgeblich ist der Text):

- Sie bleiben Inhaber Ihrer Urheberrechte: Sie räumen eine Lizenz ein, Sie treten nichts ab;
- Sie räumen dem Autor des Projekts eine weltweite, kostenlose, unbefristete und
  unwiderrufliche Lizenz mit dem Recht zur Unterlizenzierung ein, einschließlich des Rechts,
  Ihre Beiträge unter anderen Lizenzen als der AGPL zu verbreiten;
- im Gegenzug verpflichtet sich der Autor, jeden Beitrag stets unter mindestens einer von der
  OSI anerkannten oder von der FSF als frei anerkannten Lizenz anzubieten;
- Sie räumen auch eine Lizenz an Patenten ein, die Ihren Beitrag abdecken würden;
- wenn Ihr Arbeitgeber Rechte an Ihrer Arbeit hält, brauchen Sie seine Erlaubnis;
- die Vereinbarung unterliegt französischem Recht.

Warum ein CLA, obwohl die Lizenz allein die AGPL ist: Es lässt dem Autor die Möglichkeit, die
Lizenz später zu wechseln, ohne jeden Beitragenden ausfindig machen zu müssen
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), auf Französisch).

**Wie es unterzeichnet wird**, laut `CONTRIBUTING.md`:

1. Bei Ihrem ersten Pull-Request veröffentlicht die GitHub-App **CLA Assistant**
   (cla-assistant.io) einen Kommentar mit einem Link zur Vereinbarung.
2. Sie lesen und unterzeichnen sie, indem Sie sich mit Ihrem GitHub-Konto anmelden.
3. Solange sie nicht unterzeichnet ist, bleibt die Prüfung `license/cla` fehlgeschlagen und der
   Pull-Request kann nicht zusammengeführt werden.

## Nicht verhandelbare Regeln { #regles-non-negociables }

Diese Regeln stammen aus `CLAUDE.md`. Ein Beitrag, der eine davon schwächt, wird abgelehnt,
auch „vorübergehend“.

| Regel | Was das für Sie bedeutet |
| --- | --- |
| Keine selbst gebaute Kryptografie | Sie setzen Primitiven aus auditierten Bibliotheken zusammen (`docs/crypto.md`). Sie schreiben nie einen Algorithmus, einen Modus oder eine kryptografische Kodierung von Hand. |
| Alles Asymmetrische ist hybrid | Jeder Schlüsselaustausch und jede Signatur kombiniert einen klassischen und einen Post-Quanten-Algorithmus, und beide müssen halten. Nie ML-KEM oder ML-DSA allein, nie eine Kurve allein. |
| Der Server ist blind | `hirzlad` erhält, speichert und protokolliert kein Geheimnis im Klartext und keinen Schlüssel, der eines entschlüsseln könnte. |
| Schlüssel leben nur im Kern | Oberfläche, Erweiterung und CLI kommunizieren mit `hirzla-core` über den authentifizierten lokalen Kanal und sehen nur das angeforderte Geheimnis. |
| Jedes Geheimnis im Speicher ist typisiert | Ein Geheimnis lebt in einem Typ `secrecy` oder `zeroize`, nie in einem `String`, einem nackten `Vec<u8>`, einem Protokoll, einer Fehlermeldung, einem `Debug` oder einem Test-Snapshot. |
| Kein `unsafe` | Verboten außerhalb von `hirzla-keystore` (Hardwarezugriff), wo jeder Block einen Kommentar `// SAFETY:` trägt. Einzige Ausnahmen: die JNI- und C-Einstiegspunkte der Android- und iOS-Apps (ADR 0080, 0090). Ein Test (`unsafe_policy.rs`) prüft das. |
| Kein nicht konfigurierter ausgehender Netzwerkaufruf | Keine Telemetrie, kein CDN, keine Online-Prüfung. Das Produkt muss in einem isolierten Netzwerk funktionieren. |
| Erst spezifizieren, dann programmieren | Format (`docs/format.md`) und Protokoll (`docs/sync-protocol.md`) werden vor dem Code geschrieben. Eine Formatänderung erfordert ein ADR und eine Versionsnummer. |

Daraus abgeleitete Konventionen:

- ein Fehlertyp pro Crate (`thiserror`), nie `unwrap` oder `expect` außerhalb von Tests;
- eine Fehlermeldung enthält nie geheime Daten oder Einzelheiten, die einem Angreifer nützen;
- offizielle Testvektoren (NIST ACVP oder KAT) für jede Primitive, eigenschaftsbasierte Tests
  für Formate und Zusammenführung, ein Negativtest für jede erwartete Ablehnung;
- jeder Vergleich von Geheimnissen läuft über eine auditierte Funktion mit konstanter Laufzeit
  (`aws_lc_rs::constant_time::verify_slices_are_equal` oder `subtle`), nie über `==`;
- die Versionen der Abhängigkeiten sind in `Cargo.lock` festgelegt, und jede neue Abhängigkeit
  wird im Pull-Request begründet und besteht `cargo deny`.

## Wann ein ADR vorschlagen { #quand-proposer-un-adr }

Ein ADR (Architecture Decision Record) hält eine Entscheidung und ihre Gründe fest. Schlagen Sie
eines vor, und schreiben Sie noch keinen Code, wenn Ihre Änderung:

- die Kryptosuite, das Tresorformat, das Synchronisierungsprotokoll oder das Rollenmodell
  berührt, ohne dass ein bestehendes ADR dies bereits entschieden hat;
- eine Abhängigkeit hinzufügt, die mit Geheimnissen umgeht, Netzwerkzugriffe ausführt oder
  `unsafe` enthält;
- unmöglich erscheint, ohne eine der obigen Regeln zu schwächen.

Dazu:

1. Kopieren Sie [`docs/adr/0000-modele.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md)
   (auf Französisch) unter der nächsten freien Nummer.
2. Füllen Sie die Abschnitte Kontext, Entscheidung, Folgen und verworfene Alternativen aus, mit
   dem Status „proposé“ (vorgeschlagen) und dem Datum.
3. Eröffnen Sie einen Pull-Request `docs(adr): …`, der nur das ADR enthält. Der Maintainer
   entscheidet darüber.

Die Liste der bestehenden Entscheidungen finden Sie unter [Architekturentscheidungen](adr.md).

## Verhaltenskodex { #code-de-conduite }

Das Projekt wendet den [Contributor Covenant 2.1](https://github.com/Phdhebde/Hirzla/blob/main/CODE_OF_CONDUCT.md)
an. Ein Verstoß wird vertraulich an contact@hirzla.fr gemeldet.

## Siehe auch { #voir-aussi }

- [Aus den Quellen bauen](compiler.md)
- [Architektur des Codes](architecture.md)
- [Spezifikationen](specifications.md)
- [Lizenz](../aide/licence.md)
