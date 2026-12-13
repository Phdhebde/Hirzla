---
title: Architektur des Codes
description: "Architektur des Passwort-Managers Hirzla: Rust-Crates, Anwendungen, Abhängigkeiten, isolierter Kern, blinder Server und Vertrauensgrenzen."
---

# Architektur des Codes

Diese Seite stellt den Aufbau des Hirzla-Repositorys vor: die Rust-Bibliotheken (Crates), die
Anwendungen, die sie zusammensetzen, die Richtung der Abhängigkeiten zwischen ihnen, die
Prozesse, die auf einem Arbeitsplatz und auf dem Server laufen, und die Vertrauensgrenzen, die
sie voneinander trennen.

In einem Satz: Schlüssel und Geheimnisse im Klartext existieren nur in einem Prozess, dem Kern
`hirzla-core`, auf dem Arbeitsplatz; Oberfläche, Erweiterung und Befehlszeile kommunizieren mit
ihm, ohne seine Schlüssel zu sehen, und der Server `hirzlad` erhält nur verschlüsselte Blöcke.

## Bibliotheken (`crates/`) { #bibliotheques-crates }

| Crate | Aufgabe |
| --- | --- |
| `hirzla-crypto` | Hybride Suiten, Umschläge, Ableitung, Shamirs Geheimnisteilung, TOTP. Rein, ohne Ein- oder Ausgabe und ohne Abhängigkeit von einem anderen Modul des Repositorys. |
| `hirzla-vault` | Tresorformat `.hirzla` (SQLite), Schließfächer, Geheimnisse, Ordner, Verlauf, Lesen von KeePass-Datenbanken. |
| `hirzla-access` | Rollen, signierte Zuweisungen, Transparenzprotokoll der Schlüssel. Verwendet das kanonische CBOR und die Strukturen von `hirzla-vault` wieder (ADR 0020). |
| `hirzla-sync` | Verschlüsselte Operationen, deterministische Zusammenführung, Synchronisierungsprotokoll; hybrider TLS-1.3-Netzwerkclient hinter dem Feature `net`. |
| `hirzla-keystore` | Hardwarezugriff: Windows Hello, Secure Enclave und Touch ID, FIDO2, Härtung der Prozesse, TPM-Prototypen. Einziges Crate, in dem `unsafe` erlaubt ist. |
| `hirzla-audit` | Verkettetes und signiertes Audit-Protokoll, Kontrollpunkte, Export, Werkzeug `hirzla-audit-verify`. |
| `hirzla-core` | Der Kern: setzt alles zusammen, läuft als isolierter Prozess, einziger Besitzer der Schlüssel, stellt die lokale API bereit. |

## Anwendungen (`apps/`) und weitere Ordner { #applications-apps-et-autres-dossiers }

| Ordner | Produkt | Aufgabe |
| --- | --- | --- |
| `apps/cli` | `hirzla` | Befehlszeile, Client des Kerns. |
| `apps/server` | `hirzlad` | Blinder Server: Weiterleitung der Operationen, Verzeichnis, Protokoll, Richtlinien, Audit-Protokoll, Administration (`hirzlad admin`). |
| `apps/desktop` | Arbeitsplatzanwendung | Tauri 2. Ein Rust-Prozess als Client des Kerns und eine isolierte Webansicht in HTML, CSS und JavaScript ohne Framework. |
| `apps/extension` | Erweiterung | Firefox und Chromium-Browser, Manifest V3, standardmäßig ohne Content-Script. |
| `apps/native-host` | `hirzla-native-host` | Native-Messaging-Host: übersetzt die Nachrichten der Erweiterung für den Kern, unter einem eingeschränkten Profil „Browser“. |
| `apps/release-signer` | `hirzla-signer` | Werkzeug des Herausgebers: Herausgeberschlüssel, Client-Manifeste, Aktualisierungspakete. Wird nie an Arbeitsplätze ausgeliefert (ADR 0043). |
| `apps/mobile` | Android-App | In Entwicklung (ADR 0080): `core` (Kern für den Dienst `:core`), `src-tauri` (Oberfläche), `vaults` (Tresore des Smartphones, mit iOS geteilt). |
| `apps/ios` | iOS-App | In Entwicklung (ADR 0090): `core` (Kern in einem Thread der Anwendung und C-ABI `hirzla.h`), SwiftUI-Oberfläche. |
| `sdk/go` | Go-Client | Client für den Gateway-Agenten des Hornn-Bastions (Maschinenmitglied), ohne Kryptografie oder Abhängigkeit. |
| `fuzz/` | `cargo-fuzz`-Ziele | Außerhalb des Workspace. |
| `docs/` | Spezifikationen und ADR | Siehe [Spezifikationen](specifications.md) und [Architekturentscheidungen](adr.md). |
| `website/`, `brand/` | diese Website, das Erscheinungsbild | Siehe [Erscheinungsbild und Vokabular](charte.md). |

!!! note "In Entwicklung"
    Nicht in den veröffentlichten Dateien: Die Android-App (`apps/mobile`) und die iOS-App
    (`apps/ios`) sind in keiner veröffentlichten Version enthalten.

## Richtung der Abhängigkeiten { #sens-des-dependances }

Ein Pfeil `A ← B` bedeutet „B hängt von A ab“.

```text
crypto ← vault ← access ← sync ← core ← apps/*
crypto ← audit ← apps/server
crypto ← keystore ← core
```

Regeln:

- `hirzla-crypto` hängt von keinem anderen Modul des Repositorys ab;
- `hirzla-access` verwendet das kanonische CBOR von `hirzla-vault` wieder (ADR 0020);
- `hirzlad` (`apps/server`) hängt von `access`, `audit`, `crypto`, `sync` und `vault` ab, aber
  **nicht** vom Kern: Er hat keine Möglichkeit, ein Geheimnis zu entsiegeln;
- die Clients (`apps/cli`, `apps/desktop`, `apps/native-host`) gehen über `hirzla-core` und
  seine lokale API.

## Prozesse eines Arbeitsplatzes { #processus-dun-poste }

| Prozess | Sieht Klartext | Kommuniziert mit |
| --- | --- | --- |
| `hirzla-core`, einer pro entsperrtem Tresor (höchstens 16, ADR 0085) | Ja, im Speicher | Seinen lokalen Clients; dem angebundenen Server, während einer Synchronisierung |
| Arbeitsplatzanwendung: Rust-Prozess | Das angeforderte Geheimnis, solange es kopiert oder angezeigt wird | Dem Kern |
| Arbeitsplatzanwendung: Webansicht | Nur das angezeigte Geheimnis | Ihrem Rust-Prozess, über deklarierte Befehle |
| `hirzla` (CLI) | Das angeforderte Geheimnis | Dem Kern |
| `hirzla-native-host` | Das ausgefüllte Geheimnis, für die geprüfte Herkunft | Dem Kern (Browserprofil) und der Erweiterung |
| Erweiterung | Das in die Seite ausgefüllte Geheimnis | Dem nativen Host |

Der Kern läuft in seinem eigenen Prozess (ADR 0007). Er schützt sich je nach System: unter
Linux kein Speicherabbild und kein Tracing durch denselben Nutzer sowie gesperrter Speicher,
sofern die Grenze es zulässt; unter macOS Abweisen des Debuggers; unter Windows eine restriktive
Zugriffssteuerungsliste für den Prozess. Einzelheiten und Grenzen finden Sie unter
[Bedrohungsmodell](../securite/modele-de-menace.md).

!!! note "In Entwicklung"
    Unter iOS läuft der Kern in einem Thread der Anwendung und nicht in einem separaten Prozess
    (ADR 0090). Unter Android läuft er in einem separaten Dienst `:core` (ADR 0080).

## Vertrauensgrenzen { #frontieres-de-confiance }

| Grenze | Schutz |
| --- | --- |
| Client ↔ Kern | Lokaler Kanal: Unix-Socket in einem Verzeichnis mit `0700` unter Linux und macOS, Named Pipe unter Windows, nie TCP. Der Kern prüft den Nutzer der Gegenseite und dann ihre ausführbare Datei anhand des mit dem Herausgeberschlüssel signierten Client-Manifests (ADR 0015, 0042). Jeder Client prüft auch den Kern, bevor er irgendetwas sendet (ADR 0055). |
| Erweiterung ↔ Kern | Zusätzlich: Der native Host erhält ein eingeschränktes Profil. Keine Liste des Tresors, kein Lesen außerhalb der exakten Herkunft der Seite, kein Master-Passwort (ADR 0026). |
| Arbeitsplatz ↔ Server | TLS 1.3 mit hybridem Schlüsselaustausch, danach Authentifizierung über die hybriden Schlüssel von Server und Gerät, an die Sitzung gebunden. Jeder Inhalt ist bereits Ende-zu-Ende-verschlüsselt, bevor er in den Kanal gelangt (ADR 0003, 0032). |
| Administration des Servers | Eigener Port, Client-Zertifikat erforderlich, Werkzeug `hirzlad admin` (ADR 0028, 0053). |
| Server ↔ Siegel | Der Wurzelschlüssel des Servers wird mit Shamir auf Treuhänder aufgeteilt; der Server startet versiegelt und wartet auf ein Quorum von Anteilen. |
| Herausgeber ↔ Arbeitsplatz | Client-Manifest, Aktualisierungspakete und Versionsmitteilungen, signiert mit dem hybriden Herausgeberschlüssel; keine Online-Widerrufsprüfung. Die Suche nach neuen Versionen der Anwendung ist standardmäßig deaktiviert (ADR 0042, 0043, 0063, 0094). |

## Weiterführend { #pour-aller-plus-loin }

- [`docs/architecture.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md)
  (auf Französisch), das maßgebliche Architekturdokument;
- [`docs/api-locale.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md)
  (auf Französisch), das Protokoll zwischen den Clients und dem Kern;
- [Blinder Server und Schlüsseltransparenz](../securite/serveur-aveugle.md).

!!! warning "Einschränkung"
    `docs/architecture.md` beschreibt auch das vollständige Zielbild des Produkts. Manche
    Elemente darin sind noch nicht implementiert: Köder-Zugangsdaten, Replikation von `hirzlad`
    auf drei Knoten, Siegel des Servers per HSM oder TPM, syslog-Transport über TLS zu einem
    SIEM. Sehen Sie im [Stand der Funktionen](../decouvrir/fonctions.md) nach, bevor Sie sich
    darauf verlassen.
