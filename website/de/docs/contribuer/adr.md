---
title: Architekturentscheidungen (ADR)
description: "Alle Architekturentscheidungen (ADR) von Hirzla, dem postquantensicheren Passwort-Manager: Nummer, Titel, tatsächlicher Status, Link und Zusammenfassung."
---

# Architekturentscheidungen (ADR)

Diese Seite listet alle Architekturentscheidungen (ADR) des Hirzla-Repositorys auf, mit ihrem
tatsächlichen Status am 22. Dezember 2026 und einer einzeiligen Zusammenfassung. Jedes ADR ist
eine Datei in
[`docs/adr/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) (auf Französisch): Kontext,
Entscheidung, Folgen und verworfene Alternativen.

Ein „angenommenes“ ADR ist nicht unbedingt implementiert oder ausgeliefert: Der
[Stand der Funktionen](../decouvrir/fonctions.md) sagt, was in einer veröffentlichten Version
verfügbar ist.

## Status { #statuts }

| Status | Bedeutung |
| --- | --- |
| vorgeschlagen | Verfasst, vom Maintainer noch nicht entschieden. Nichts ist garantiert. |
| angenommen | Entscheidung getroffen. Der Text nennt manchmal einen Vorbehalt („im Grundsatz“, „zu bestätigen“). |
| ersetzt | Zugunsten eines neueren ADR aufgegebene Entscheidung, für die Historie aufbewahrt. |

## Ausstehende Entscheidungen { #decisions-en-attente }

Diese ADR sind nicht oder nicht vollständig entschieden:

| ADR | Gegenstand | Stand |
| --- | --- | --- |
| 0050 | Umfang der CSPN-Evaluierung | vorgeschlagen |
| 0060 | Gesperrter und überschriebener Allokator für den Kern | vorgeschlagen, nichts ist implementiert |
| 0083 | Signatur der Android-App | vorgeschlagen |
| 0091 | Einen Tresor löschen, Teil B (Abmeldung vom Server) | Teil A angenommen und ausgeliefert, Teil B vorgeschlagen |
| 0093 | Kontingente und Beenden von `hirzlad` | vorgeschlagen; Punkte 1 bis 3, 6 und 7 implementiert, Punkte 4 und 5 zu entscheiden |
| 0097 | Nicht angebundener Code, Konsistenzbeweis, Länge des Master-Passworts | Punkt 4 (12 Zeichen, vom Kern erzwungen) angenommen und implementiert; Punkte 1 bis 3 vorgeschlagen |
| 0098 | Android: „Meinem Konto beitreten“ über den als QR-Code gelesenen Einladungslink öffnen | angenommen und implementiert; Öffnen über die Kamera und Lesen eines dichten Codes auf einem echten Telefon **nicht geprüft** |

Mit Vorbehalt angenommen: 0011 und 0088 „im Grundsatz“; 0051 bis 0056 und 0061 „Empfehlung
umgesetzt, vom Maintainer zu bestätigen“. Angenommen, aber nicht implementiert: 0017, 0022
(TLS-Transport), 0029, 0030, 0084.

## Alle ADR { #tous-les-adr }

| Nr. | Titel | Status | Zusammenfassung |
| --- | --- | --- | --- |
| [0000](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md) | Vorlage | Vorlage | Zu kopieren, um eine Entscheidung vorzuschlagen. |
| [0001](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0001-rust-et-tauri.md) | Rust für das gesamte Produkt, Tauri für die Oberfläche | angenommen | Jeder Code, der mit Geheimnissen umgeht, ist in Rust; Tauri 2 für die Anwendung. |
| [0002](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0002-suite-hybride.md) | Hybride Kryptosuite V1 | angenommen, vor dem Einfrieren anhand der Leitfäden der ANSSI (die französische Cybersicherheitsbehörde) erneut zu prüfen | P-384 + ML-KEM-1024, P-384 + ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id. |
| [0003](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0003-serveur-aveugle.md) | Ende-zu-Ende-Verschlüsselung, blinder Server | angenommen | Jede Ver- und Entschlüsselung findet im Kern statt; `hirzlad` hat keinen nutzbaren Schlüssel. |
| [0004](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0004-roles-portes-par-des-cles.md) | Rollen werden durch Schlüssel getragen | angenommen | Lesen heißt, den Schließfachschlüssel zu besitzen; Schreiben und Verwalten heißt, zugelassene Operationen zu signieren. |
| [0005](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0005-synchronisation-par-operations.md) | „Local-first“-Synchronisierung über ein Protokoll verschlüsselter Operationen | angenommen, Protokoll zu spezifizieren | Verschlüsselte und signierte Operationen, deterministische Zusammenführung auf jedem Arbeitsplatz. |
| [0006](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0006-deverrouillage-materiel.md) | An Hardware gebundenes Entsperren | angenommen, als Prototyp umzusetzen; ergänzt durch 0011 | Chip des Arbeitsplatzes oder FIDO2-Schlüssel, Passwort und Argon2id als Rückfall. |
| [0007](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0007-noyau-isole.md) | Der Kern läuft in seinem eigenen Prozess | angenommen | Isolierter Kern, authentifizierter lokaler Kanal, geschützter Speicher. |
| [0008](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0008-transparence-des-cles.md) | Schlüsseltransparenz | angenommen, geändert | Nur erweiterbares Protokoll, geprüft vor jedem Umhüllen eines Schlüssels. |
| [0009](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0009-bibliotheques-cryptographiques.md) | Kryptografische Bibliotheken | angenommen | AWS-LC über `aws-lc-rs` als Grundlage. |
| [0010](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0010-mecanismes-imposes-par-des-tiers.md) | Von Dritten vorgegebene kryptografische Mechanismen | angenommen | TOTP, Passkeys und andere Interoperabilitätsmechanismen bleiben klassisch, als erklärte Ausnahme. |
| [0011](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0011-cles-par-appareil.md) | Schlüssel pro Gerät, zertifiziert durch den Mitgliedsschlüssel | im Grundsatz angenommen, Einzelheiten zu prüfen | Jedes Gerät hat seine hybriden Schlüsselpaare, zertifiziert durch den Mitgliedsschlüssel. |
| [0012](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0012-argon2id-et-partage-de-secret.md) | Bibliotheken für Argon2id und Shamirs Geheimnisteilung | angenommen | RustCrypto `argon2` und eine Shamir-Bibliothek. |
| [0013](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0013-dependances-du-coffre.md) | Abhängigkeiten von `hirzla-vault`: SQLite, CBOR, Unicode und URL | angenommen | Eingebettetes SQLite, kanonisches CBOR, Unicode-Normalisierung, URL-Analyse. |
| [0014](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0014-cle-materielle.md) | Hardwareschutz des Geräteschlüssels und monotoner Zähler | angenommen, geändert durch 0075 | Regeln für die Kombination von Hardware und Passwort. |
| [0015](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0015-canal-local-et-appels-systeme.md) | Lokaler Kanal des Kerns und Systemaufrufe zur Härtung | angenommen | Privater Unix-Socket oder eingeschränkte Named Pipe, Härtung des Prozesses. |
| [0016](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0016-presse-papiers-de-la-cli.md) | Zwischenablage und Terminaleingabe in der CLI | angenommen | Kopie aus dem Verlauf ausgeschlossen, nach einer Frist gelöscht, wenn unverändert. |
| [0017](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0017-souches-et-passe-causal.md) | Stümpfe und kausale Vergangenheit nach der Verdichtung | angenommen (der Text bezeichnet sich als nicht umgesetzt) | Was eine Verdichtung von der beschnittenen Vergangenheit behält. |
| [0018](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0018-frontiere-synchronisation-autorisation.md) | Grenze zwischen Synchronisierung und Autorisierung, Verankerung der Genesis | angenommen | Aufteilung der Prüfungen zwischen `hirzla-sync` und `hirzla-access`. |
| [0019](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0019-construction-du-registre-de-transparence.md) | Aufbau des Transparenzprotokolls | angenommen | Merkle-Baum nach RFC 9162. |
| [0020](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0020-roles-a-trois-niveaux-et-groupes.md) | Rollen auf drei Ebenen, Gruppen und sensible Aktionen | angenommen | Organisation, Schließfach, Geheimnis; Gruppen; Aktionen mit mehreren Beteiligten. |
| [0021](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0021-journal-d-audit.md) | Audit-Protokoll: Kette, Wächter, Kontrollpunkte und Nutzung der Geheimnisse | angenommen | Verkettetes und signiertes Protokoll, offline prüfbare Kontrollpunkte. |
| [0022](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0022-transport-syslog-tls.md) | syslog-Transport über TLS zum SIEM | angenommen, Transport nicht implementiert | syslog-Format geschrieben; der TLS-Versand bleibt Sache des Standorts. |
| [0023](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0023-choix-du-lot-d-integration-sync-access.md) | Wahl des Integrationspakets von `hirzla-sync` und `hirzla-access` | angenommen | Integrationsreihenfolge, monotoner Gerätewiderruf. |
| [0024](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0024-application-de-poste.md) | Arbeitsplatzanwendung: Tauri-Hülle, Oberfläche ohne Framework | angenommen, geändert durch 0071 | Rust-Prozess als Client des Kerns und isolierte Webansicht. |
| [0025](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0025-import-keepass.md) | Import von KeePass-Datenbanken (KDBX) | angenommen | CSV-Import in der Anwendung, KDBX-Datenbank vom Kern selbst gelesen. |
| [0026](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0026-extension-et-verification-de-l-origine.md) | Browsererweiterung: Geste, Hauptframe und Prüfung der Herkunft | angenommen, § 1 geändert durch 0079 | Ausfüllen nur auf eine Geste hin, Hauptframe, exakte Herkunft über https. |
| [0027](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0027-json-de-l-hote-natif.md) | Von Hand geschriebenes JSON des Native-Messaging-Hosts | angenommen | Strikte Teilmenge von JSON, ohne Abhängigkeit. |
| [0028](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) | Server `hirzlad`: TLS, Abhängigkeiten, Speicherung, Siegel, Administration | angenommen | Grundlage des Servers; hybrides TLS mit X25519MLKEM768, erklärte Abweichung. |
| [0029](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0029-replication-trois-noeuds.md) | Replikation von `hirzlad` auf drei Knoten | angenommen, nicht implementiert | Raft-Replikation der Datensätze. |
| [0030](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0030-transport-ssh-de-la-rotation.md) | SSH-Transport des Rotationsagenten | angenommen (der Text bezeichnet sich als nicht umgesetzt) | Transportschnittstelle für die Passwortrotation. |
| [0031](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0031-membre-machine-et-autorisation-hornn.md) | Maschinenmitglied und Hornn-Sitzungsfreigabe | angenommen | Ein Agent ist ein gewöhnliches Mitglied, von Hornn Sitzung für Sitzung freigegeben. |
| [0032](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0032-client-serveur-du-noyau.md) | Server-Client im Kern und lokale API v4 | angenommen | Der Kern kommuniziert selbst mit dem Server. |
| [0033](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0033-verrouillage-veille-et-session.md) | Sperren bei Ruhezustand und beim Sperren der Sitzung | angenommen | Der Tresor wird bei Ruhezustand und beim Sperren der Sitzung gesperrt. |
| [0034](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0034-kit-de-recouvrement.md) | Wiederherstellungskit mit Quorum im Self-Modus | angenommen | Signierte Shamir-Anteile; ein Schwellenwert öffnet den Tresor wieder. |
| [0040](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0040-persistance-du-mode-serveur.md) | Persistenz des Server-Modus: lokales Verzeichnis, beschnittene Vergangenheit, stabile Verdichtung | angenommen | Was der Arbeitsplatz vom Server-Modus aufbewahrt. |
| [0041](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0041-ecrans-du-mode-serveur.md) | Bildschirme des Server-Modus: Zustand des Protokolls, angezeigte Rechte, erweiterte API v4 | angenommen | Die angezeigten Rechte sind die, die der Kern berechnet. |
| [0042](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0042-signature-des-clients-du-noyau.md) | Prüfung der Signatur der Clients des Kerns | angenommen | Der Kern bedient nur die Clients aus dem vom Herausgeber signierten Manifest. |
| [0043](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0043-mises-a-jour-hors-ligne-signees.md) | Signierte Offline-Updates | angenommen | Einzelnes Paket, signiert mit dem hybriden Herausgeberschlüssel, ohne Netzwerk. |
| [0044](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0044-accords-et-quorum-du-mode-serveur.md) | Zustimmungen und Quorum des Server-Modus | angenommen | Anfragen und Zustimmungen als Text, um einen dienstälteren Eigentümer zu entfernen. |
| [0045](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0045-quarantaine-gel-et-delais.md) | Quarantäne, Einfrieren der Schreibvorgänge und einstündige Fristen im Kern | angenommen | Verdächtige Operationen werden zurückgestellt, Schreibvorgänge eingefroren, wenn ein Widerruf fehlt. |
| [0046](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0046-lien-d-invitation.md) | Einladungslink zum Server und Textumschlag | angenommen | Ein Link `hirzla-invitation:` enthält Adresse, Zertifizierungsstelle und Fingerabdruck. |
| [0047](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0047-purge-des-operations-tardives.md) | `hirzlad`: Löschen der Inhalte verspäteter Operationen nach 30 Tagen | angenommen, Dauer durch 0058 einstellbar gemacht | Bereinigung zu spät eingetroffener Operationen. |
| [0048](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0048-synchronisation-de-fond-de-l-application.md) | Hintergrundsynchronisierung in der Arbeitsplatzanwendung | angenommen | Periodische, von der Anwendung gesteuerte Synchronisierung. |
| [0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md) | Umfang und evaluierte Konfiguration der CSPN | **vorgeschlagen** | Evaluieren, was existiert und getestet ist, und das auch sagen. |
| [0051](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0051-bornes-de-connexion-de-hirzlad.md) | Verbindungsgrenzen von `hirzlad` | angenommen, zu bestätigen | Grenzen für Verbindungen pro Port und pro Quelle. |
| [0052](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0052-prototypes-materiels-hors-des-binaires-livres.md) | TPM-Prototyp außerhalb der ausgelieferten Binärdateien | angenommen, zu bestätigen | Das TPM bleibt ein deaktivierter Prototyp. |
| [0053](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0053-outil-d-administration-de-hirzlad.md) | Administrationswerkzeug von `hirzlad` für die Befehlszeile | angenommen, zu bestätigen | Unterbefehl `hirzlad admin`. |
| [0054](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0054-verrouillage-memoire-du-noyau-sous-linux.md) | Sperren des Kernspeichers unter Linux ohne Privilegien | angenommen, zu bestätigen | Gesperrter Speicher, wenn die Systemgrenze es zulässt, sonst eine Warnung. |
| [0055](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0055-verification-du-noyau-par-ses-clients.md) | Prüfung der Signatur des Kerns durch seine Clients | angenommen, zu bestätigen | Jeder Client prüft den Kern, bevor er mit ihm kommuniziert. |
| [0056](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0056-nomenclature-et-compilation-reproductible.md) | Software-Stückliste (SBOM) und reproduzierbare Kompilierung | angenommen, zu bestätigen | CycloneDX und doppelte, verglichene Kompilierung. |
| [0057](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0057-stable-pousse-aux-sessions-ouvertes.md) | `hirzlad` sendet `Stable` an bereits offene Sitzungen | angenommen | Der Server meldet den stabilen Zustand an verbundene Arbeitsplätze. |
| [0058](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0058-retention-des-operations-tardives-configurable.md) | Einstellbare Aufbewahrungsdauer verspäteter Operationen | angenommen | `--late-retention-days`, von 8 bis 365 Tagen, standardmäßig 30. |
| [0059](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0059-revocation-d-un-appareil-depuis-une-alerte.md) | Ein Gerät aus einer Sicherheitswarnung heraus widerrufen | angenommen, Teile 1 und 2; Teil 3 verschoben | Widerrufsschaltfläche in der Warnung des Protokolls. |
| [0060](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0060-allocateur-verrouille.md) | Gesperrter und überschriebener Allokator für den Kern | **vorgeschlagen** | Wahl eines Allokators, der den Speicher sperrt und überschreibt. |
| [0061](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0061-nomenclature-des-paquets-npm.md) | Stückliste der npm-Pakete der Oberfläche und der Erweiterung | angenommen, zu bestätigen | SBOM der npm-Pakete. |
| [0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md) | Produktlizenz: Apache 2.0 | ersetzt durch 0074 | Apache 2.0 vom 2026-11-15 bis 2026-11-17. |
| [0063](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0063-signature-des-livraisons-sans-certificat-payant.md) | Signatur der Auslieferungen ohne kostenpflichtiges Zertifikat | angenommen | Vertrauensanker ist der hybride Herausgeberschlüssel, kein kommerzielles Zertifikat. |
| [0064](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0064-flux-de-livraison-en-deux-temps.md) | Zweistufiger Auslieferungsablauf | angenommen, teilweise ersetzt durch 0073 | Kompilierung, dann Veröffentlichung eines Versionsentwurfs. |
| [0065](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0065-manifeste-des-clients-hors-du-paquet-macos.md) | Client-Manifest außerhalb des Anwendungspakets unter macOS | angenommen | Manifest in `/Library/Application Support/Hirzla/`, nur Paket `.pkg`. |
| [0066](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0066-revocation-d-un-appareil-sans-casier-porteur.md) | Ein Gerät widerrufen, das in keinem vom Arbeitsplatz geführten Schließfach steht | angenommen (Option B) | Arbeitsplatznachricht, die den Widerruf hinterlegt. |
| [0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md) | SSH- und RDP-Verbindungen: Tresorformat v2 und lokale API v6 | angenommen | Geheimnisse vom Typ Verbindung, mit Sprunghost und Host-Fingerabdruck. |
| [0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md) | Passwort-Generator: Modi, Regeln, Entropie, Profile | angenommen | Gleichverteilte Ziehung per Verwerfung, fünf Modi, Profile, angezeigte Entropie. |
| [0069](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0069-nom-affiche-des-membres.md) | Anzeigename eines Mitglieds | angenommen | Signiertes, im Protokoll eingetragenes Profil; beweist nichts. |
| [0070](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0070-demandes-d-accord-transportees-par-le-serveur.md) | Vom Server versiegelt transportierte Zustimmungsanfragen | angenommen | Versiegelte Zustimmungspost, mit Tarnpaketen. |
| [0071](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0071-zone-de-notification-et-fenetre-de-deverrouillage.md) | Infobereich und Entsperrfenster | angenommen | Das Schließen des Fensters sperrt nicht mehr; das verkleinerte Fenster ist nicht implementiert. |
| [0072](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0072-saisie-automatique-dans-les-applications.md) | Auto-Type in den Anwendungen des Arbeitsplatzes | angenommen | Simulierte Tastatureingabe im Vordergrundfenster (Windows, X11). |
| [0073](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0073-signature-des-manifestes-dans-la-ci.md) | Signatur der Client-Manifeste in der CI | angenommen, Risiko akzeptiert | Der Herausgeberschlüssel signiert im GitHub-Workflow, beim Versions-Tag. |
| [0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md) | Doppellizenz: AGPL 3.0 oder später und kommerzielle Lizenz | ersetzt durch 0095 | Gültig vom 2026-11-17 bis 2026-12-12. |
| [0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md) | Entsperren per Windows Hello, Touch ID und FIDO2-Schlüssel | angenommen, ändert 0014 und 0071 | Hardwaremethoden; Windows Hello und Touch ID standardmäßig deaktiviert. |
| [0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md) | Ordner in den Schließfächern: Tresorformat v3 und lokale API v11 | angenommen | Ablagestruktur ohne Schlüssel oder Rechte. |
| [0077](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0077-export-chiffre-d-un-casier.md) | Verschlüsselter Export eines Schließfachs, ohne Server-Modus | angenommen | Mit Passwort verschlüsselte Datei, als neues Schließfach importiert. |
| [0078](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0078-codes-totp.md) | TOTP-Codes: Berechnung im Kern und lokale API v13 | angenommen | Der Kern berechnet die Codes; das Seed verlässt ihn nicht. |
| [0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md) | Passkeys: Berechnung im Kern, lokale API v14 und Erweiterung | angenommen | Der Kern signiert die Challenges; Modus in der Erweiterung standardmäßig deaktiviert. |
| [0080](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0080-application-android.md) | Android-App | angenommen | Tauri 2 und separater Dienst `:core`; in Entwicklung. |
| [0081](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0081-enrolement-d-un-appareil.md) | Geräteregistrierung über den Server | angenommen | Über den Prüfcode adressiertes Treffen; jedes Gerät behält sein persönliches Schließfach. |
| [0082](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0082-modifier-les-adresses-et-les-etiquettes.md) | Adressen und Labels eines Geheimnisses bearbeiten: lokale API v15 | angenommen (Funktion in 1.2.0 ausgeliefert) | Bearbeitbare Webadressen und Labels. |
| [0083](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0083-signature-de-l-application-android.md) | Signatur und Auslieferung der Android-App | **vorgeschlagen** | Eigener Android-Signaturschlüssel. |
| [0084](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0084-accord-d-un-appareil-avant-descellement.md) | Zustimmung eines Geräts vor der Entsiegelung, Wecken durch den Server | angenommen, nichts ist implementiert | Ein zweites Gerät genehmigt jede Entsiegelung. |
| [0085](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0085-plusieurs-coffres-par-appareil.md) | Mehrere Tresore pro Gerät, ein Kern pro Tresor | angenommen | Bis zu 16 Tresore, jeder mit seinem Kern. |
| [0086](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0086-types-de-compte-et-politique-d-organisation.md) | Kontotypen, Organisationsrichtlinie, Genehmigungsgeräte | angenommen (2026-12-03) | Von den Eigentümern der Organisation signierte Kontotypen und Richtlinie; Paket A in 2.3.0 ausgeliefert. |
| [0087](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0087-coffre-lie-au-poste.md) | An den Arbeitsplatz gebundener Tresor: Passwort kombiniert mit Hardware | angenommen (Option C) | Das Passwort allein öffnet den Tresor nicht mehr; zuerst macOS und Android. |
| [0088](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0088-une-version-d-api-locale-par-livraison.md) | Nur eine Version der lokalen API pro Auslieferung | im Grundsatz angenommen, nicht angewendet | Eine einzige API-Nummer pro veröffentlichter Version. |
| [0089](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0089-effacement-d-un-appareil-revoque.md) | Löschung eines widerrufenen Geräts | angenommen | Das widerrufene Gerät löscht nach Prüfung seine geteilten Schließfächer. |
| [0090](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0090-application-ios.md) | iOS-App | angenommen | Natives SwiftUI, Kern in einem Thread, C-ABI; in Entwicklung. |
| [0091](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0091-suppression-d-un-coffre.md) | Einen Tresor vom Gerät löschen | Teil A angenommen; **Teil B vorgeschlagen** | Lokales Löschen in 2.2.0 ausgeliefert; Abmeldung vom Server nicht implementiert. |
| [0092](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0092-memoriser-la-cible-d-un-remplissage.md) | Ziel eines bestätigten Ausfüllens merken | angenommen | Geteilte Schließfächer werden zum Ausfüllen angeboten. |
| [0093](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0093-quotas-des-morceaux-trames-et-arret-de-hirzlad.md) | Kontingente für Blöcke, Frames vor der Authentifizierung, Sperre und Beenden von `hirzlad` | **vorgeschlagen** (Punkte 1 bis 3, 6 und 7 implementiert) | Ressourcengrenzen des Servers; sauberes Beenden und Bereinigung zu entscheiden. |
| [0094](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0094-mise-a-jour-depuis-une-source-configuree.md) | Aktualisierung aus einer konfigurierten Quelle | angenommen (2026-12-08) | Standardmäßig deaktiviert; mit dem Herausgeberschlüssel signierter Versionshinweis; in 2.3.0 ausgeliefert. |
| [0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md) | Lizenz: nur AGPL 3.0 oder später, Ende der kommerziellen Lizenz | angenommen (2026-12-12), ersetzt 0074 | Eine einzige Lizenz; CLA beibehalten. |
| [0096](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0096-langues-de-l-interface.md) | Sprachen der Oberfläche | angenommen (2026-12-12) | Französisch, Englisch, Spanisch, Italienisch, Deutsch; in 2.3.0 ausgeliefert, mobile Apps auf Französisch. |
| [0097](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0097-code-non-branche-et-longueur-du-mot-de-passe-maitre.md) | Spezifizierter, aber nicht angebundener Code, Konsistenzbeweis und Länge des Master-Passworts | **teilweise angenommen** | Code ohne Aufrufer aus den Builds nehmen, mindestens 12 Zeichen im Kern erzwingen. |
| [0098](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0098-ouvrir-rejoindre-par-le-lien-d-invitation.md) | Android: „Meinem Konto beitreten“ über den als QR-Code gelesenen Einladungslink öffnen | angenommen | Die Kamera liest den QR-Code des Rechners und öffnet Hirzla mit vorausgefülltem Link. |
| [0099](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0099-lecture-de-la-boite-aux-lettres-avant-auth.md) | Das Postfach vor `Auth` lesen, ohne es zu leeren | angenommen (2026-12-23) | Ein nicht authentifizierter Peer kann die Nachricht eines Geräts nicht mehr entfernen. |
| [0102](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0102-journal-d-audit-du-serveur-rotation-et-echecs-regroupes.md) | Audit-Protokoll des Servers: Rotation und gruppierte Fehlschläge | angenommen (2026-12-23) | Das Protokoll wechselt ab einer bestimmten Größe die Datei; ein Unbekannter kann es nicht mehr füllen. |

## Lücken in der Nummerierung { #trous-de-numerotation }

Die Nummern **0035 bis 0039** und **0049** wurden nie verwendet: keine Spur in der Historie oder
in den Dokumenten. Sie wurden einfach übersprungen.

## Ein ADR vorschlagen { #proposer-un-adr }

Das Vorgehen ist unter [Beitragen](index.md#quand-proposer-un-adr) beschrieben.
