---
title: Spezifikationen
description: "Spezifikationen von Hirzla auf GitHub: Tresorformat, Synchronisierungsprotokoll, lokale API, Post-Quanten-Kryptografie, Sicherheitsvorgaben."
---

# Spezifikationen

Diese Seite verweist auf die Spezifikationen von Hirzla im Ordner
[`docs/`](https://github.com/Phdhebde/Hirzla/tree/main/docs) des Repositorys und sagt, wozu jede
dient. Sie sind auf Französisch verfasst; die folgenden Links führen daher alle zu Dokumenten
auf Französisch. Tresorformat und Protokoll werden geschrieben, bevor sie implementiert werden;
eine Formatänderung erfordert ein ADR und eine Versionsnummer.

!!! warning "Einschränkung"
    Manche Dokumente stammen vom 15. November 2026 und hinken dem Code in einigen Punkten
    hinterher (Hardware-Entsperren, Einfrieren, Quarantäne, Zustimmungen, inzwischen
    ausgeliefert), oder sie beschreiben das vollständige Zielbild des Produkts statt des
    Bestehenden. Bei Widersprüchen ist der Code maßgeblich. Der
    [Stand der Funktionen](../decouvrir/fonctions.md) sagt, was ausgeliefert ist.

## Formate und Protokolle { #formats-et-protocoles }

| Dokument | Inhalt |
| --- | --- |
| [Tresorformat](https://github.com/Phdhebde/Hirzla/blob/main/docs/format.md) | Die Datei `.hirzla`: Header, Entsperrmethoden, Schlüsselhierarchie, Schließfächer, Geheimnisse, Ordner, Operationen, kanonische CBOR-Kodierung, Grenzen. `FORMAT_VERSION` ist 3 für einen neuen Tresor und 4 für einen an den Arbeitsplatz gebundenen Tresor. |
| [Synchronisierungsprotokoll](https://github.com/Phdhebde/Hirzla/blob/main/docs/sync-protocol.md) | Nachrichten zwischen Arbeitsplatz und `hirzlad`, an die TLS-Sitzung gebundene Authentifizierung, deterministische Zusammenführung, Verdichtung, Widerruf, Registrierung eines Geräts. |
| [Lokale API des Kerns](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) | Der Kanal zwischen den Clients (Anwendung, CLI, nativer Host) und `hirzla-core`: Frames, Operationen, Fehlercodes, Profile. Die Nummer im Kopf des Dokuments ist nicht die der neuesten API-Version: Jeder Abschnitt gibt die Version an, die ihn eingeführt hat. |
| [Transparenzprotokoll](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) | Das nur erweiterbare Protokoll der öffentlichen Schlüssel: Merkle-Baum, signierte Köpfe, Nachweise, was jeder Arbeitsplatz prüft und welche Warnungen er auslöst. |
| [Audit-Ereignisse](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) | Katalog der Ereignisse des Protokolls, Kodierung, Hash-Kette, signierte Kontrollpunkte, Offline-Prüfung, Exportformate (JSON, CEF, syslog). |
| [Hornn-Integration](https://github.com/Phdhebde/Hirzla/blob/main/docs/integration-hornn.md) | Wie der Agent des Hornn-Bastions ein Geheimnis nutzt, ohne dass der Nutzer es sieht: Maschinenmitglied, signierte Sitzungsfreigabe. |

## Sicherheit { #securite }

| Dokument | Inhalt |
| --- | --- |
| [Kryptografie](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) | Hybride Suite V1 (P-384 mit ML-KEM-1024, P-384 mit ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id), hybrider Kombinierer, Domänentrennung, Schlüsselhierarchie. |
| [Bedrohungsmodell](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) | Werte, Angreifer, was geschützt ist und was nicht. Öffentliche Zusammenfassung: [Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md). |
| [Sicherheitsvorgaben](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) | Entwurf v2 des Eingangsdokuments einer CSPN-Evaluierung: Umfang, Annahmen, Bedrohungen, Sicherheitsfunktionen. Hirzla ist weder zertifiziert noch qualifiziert. |
| [Rollen und Rechte](https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md) | Die sechs Rollen, die drei Ebenen (Organisation, Schließfach, Geheimnis), die Gruppen und ihre Umsetzung in Schlüssel und Signaturen. |
| [Architektur](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md) | Komponenten, Abläufe und Vertrauensgrenzen. Zusammenfassung: [Architektur des Codes](architecture.md). |

## Evaluierung { #evaluation }

Der Ordner [`docs/evaluation/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/evaluation)
bereitet eine mögliche CSPN-Evaluierung vor. Er ersetzt weder eine Zertifizierung noch ein Audit.

| Dokument | Inhalt |
| --- | --- |
| [Leitfaden für sichere Installation und Nutzung](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/guide-agd.md) | Für die Evaluierung angestrebte Konfiguration unter Linux x86-64: Installation, Server, Betrieb. |
| [Zu testende Schnittstellen](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/interfaces.md) | Alle Oberflächen, über die externe Daten hereinkommen, mit ihren Grenzen, dem Code, der sie dekodiert, und dem zugehörigen Fuzzing-Ziel. |
| [Abhängigkeiten von Dritten](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/dependances.md) | Verzeichnis der festgelegten Abhängigkeiten und ihres Status. |
| [Interne Prüfung](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md) | Vom Projekt selbst durchgeführte Sicherheitsprüfungen (November und Dezember 2026). Das ist kein externes Audit. |
| [Plan für manuelle Tests](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md) | Fälle, die vor einer Version auf echten Maschinen durchzuspielen sind. |

Siehe auch [Tests, Prüfung und Evaluierung](../securite/evaluation.md).

## Auslieferung und Hardware { #livraison-et-materiel }

| Dokument | Inhalt |
| --- | --- |
| [Auslieferung](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) | Erstellung, Signatur und Veröffentlichung der Installationsprogramme; reproduzierbarer Build; Client-Manifest. Manche Abschnitte beschreiben nicht umgesetzte Pläne (AppImage, signierte Paketquellen). |
| [Leitfaden des Herausgebers](https://github.com/Phdhebde/Hirzla/blob/main/docs/guide-signature.md) | Was der Herausgeber selbst tut, um eine Version zu signieren und zu veröffentlichen. |
| [Prototypen für Hardwareschutz](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md) | Ergebnisse und manuelle Tests für TPM, Secure Enclave, Windows Hello, FIDO2. |
| [Auf einem Smartphone installieren](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md) | Entwicklerverfahren für Android und iOS. |
| [Herausgeberschlüssel](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) | Hybrider öffentlicher Schlüssel des Herausgebers, in Hexadezimal. Sein Fingerabdruck steht in `SECURITY.md`. |

## Referenz { #reference }

| Dokument | Inhalt |
| --- | --- |
| [Glossar](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) | Die festgelegten französischen Begriffe und ihr Name im Code. Öffentliche Fassung: [Glossar](../aide/glossaire.md). |
| [Architekturentscheidungen](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) | Eine Datei pro Entscheidung. Tabelle: [Architekturentscheidungen](adr.md). |
| [Versionshinweise](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Änderungen und bekannte Einschränkungen jeder Version. |

Die Dokumente `docs/installation.md`, `docs/feuille-de-route.md` und `docs/PROMPTS.md` sind
historisch oder in mehreren Punkten veraltet; diese Website ersetzt sie für Installation und
Nutzung.
