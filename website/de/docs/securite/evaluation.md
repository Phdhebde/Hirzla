---
title: Tests, Prüfung und Evaluierung
description: "Sicherheit des Passwort-Managers Hirzla: NIST-Testvektoren, Kreuztests, Fuzzing, interne Prüfung und tatsächlicher Stand der CSPN-Evaluierung (verschoben)."
---

# Tests, Prüfung und Evaluierung

Diese Seite erklärt, was getan wurde, um die Sicherheit von Hirzla zu prüfen, und was nicht. Kurz
gesagt: Die Primitive werden gegen offizielle Testvektoren und gegen eine zweite Implementierung
getestet, die Decoder werden per Fuzzing geprüft, und der Code wurde einer **internen**
Sicherheitsprüfung unterzogen. Es hat kein Audit durch Dritte stattgefunden, und die
CSPN-Evaluierung ist verschoben.

Entwickelt nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde). Bis heute
weder zertifiziert noch qualifiziert.

## Offizielle Testvektoren { #vecteurs-de-test-officiels }

Der Ordner `crates/hirzla-crypto/tests/vectors/` enthält 19 Dateien mit Testvektoren:

| Primitiv | Quelle der Testvektoren |
| --- | --- |
| ML-KEM-1024: Erzeugung, Kapselung, Entkapselung, Prüfung der Schlüssel `ek` und `dk` | NIST ACVP |
| ML-DSA-87: Erzeugung, Prüfung, Signatur | NIST ACVP |
| AES-256-GCM (Verschlüsselung, Entschlüsselung) | NIST CAVP |
| AES-256-KWP (Umhüllen, Enthüllen) | NIST CAVP |
| ECDH P-384; ECDSA P-384 (Prüfung, Schlüsselpaare) | NIST CAVP |
| HKDF-SHA-512 | Wycheproof (das NIST veröffentlicht keine Testvektoren für HKDF allein) |
| Argon2id | RFC 9106 |
| Hybrider Kombinierer, Hirzla-eigene Ableitungen | Festgeschriebene Testvektoren des Projekts (`hybrid-kem-v1.txt`, `hirzla-kdf-v1.txt`, Letztere von einer unabhängigen Implementierung nachgerechnet) |

Weitere Tests verwenden die Testvektoren aus RFC 6238 und 4226 (TOTP), aus RFC 8032 (Ed25519,
Passkeys) und, für den KeePass-Import, aus RFC 8439 und 4231, SP 800-38A, FIPS 197 und eSTREAM.

!!! note "Shamir"
    Für die Shamir-Teilung gibt es keine offiziellen Testvektoren. Sie ist durch eigenschaftsbasierte
    Tests, einen statistischen χ²-Test und einen Test auf konstante Zeit nach Art von dudect
    abgedeckt.

## Kreuztests { #tests-croises }

Ausschließlich als Testabhängigkeiten werden die Ergebnisse von AWS-LC in beide Richtungen mit
denen einer zweiten Implementierung verglichen:

- RustCrypto `ml-kem`, `ml-dsa`, `p384`, `aes-gcm`, `aes-kw` und `hkdf`;
- Argon2id gegen die C-Referenzimplementierung (`argon2-kdf`), unter Linux und macOS.

## Fuzzing { #fuzzing }

17 Fuzzing-Ziele decken die Decoder ab, die externe Daten lesen:

| Bereich | Ziele |
| --- | --- |
| Tresor und Schließfächer | `decode_header`, `decode_locker_body`, `decode_secret_body`, `decode_locker_export`, `decode_recovery_share` |
| Synchronisierung und Server | `decode_operation`, `decode_sync_message`, `decode_server_annex`, `decode_keylog`, `decode_hornn_grant` |
| Lokaler Kanal | `decode_local_request`, `parse_native_json` |
| Lieferung und Audit | `decode_release`, `decode_audit_log` |
| Import | `parse_csv`, `read_kdbx`, `read_kdbx_payload` |

!!! warning "Einschränkung"
    Jedes Ziel läuft 60 Sekunden lang in einem **informativen** Integrationsjob (ein Fehlschlag
    blockiert nicht), der bei jedem Push auf `main` und einmal pro Woche gestartet wird. Es gibt
    kein Ziel für den SQLite-Container eines von Dritten gelieferten Tresors.

## Durch Tests geprüfte Richtlinien { #politiques-verifiees-par-des-tests }

- `unsafe` ist außerhalb des Moduls für den Hardwarezugriff (`hirzla-keystore`) und einiger
  aufgelisteter mobiler Einstiegspunkte verboten: Test `unsafe_policy.rs`.
- Kein Typ, der ein Geheimnis trägt, kann per `Debug` ausgegeben werden: Test `debug_policy.rs`.
- `unwrap` und `expect` sind außerhalb von Tests verboten (Regel des Analysewerkzeugs `clippy`).
- Abhängigkeiten in `Cargo.lock` festgeschrieben, Lizenzen, Quellen und Sicherheitsmeldungen mit
  `cargo deny` kontrolliert (eine ignorierte Meldung, RUSTSEC-2024-0370, die `proc-macro-error`
  betrifft, eine nicht mehr gepflegte Build-Abhängigkeit).

## Interne Sicherheitsprüfung { #revue-de-securite-interne }

Die [interne Prüfung](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md)
(auf Französisch) wird vom Projekt selbst durchgeführt. **Sie ist kein externes Audit.**

### Durchgang vom 2026-11-15 (gesamter Code) { #passe-du-2026-11-15-ensemble-du-code }

| Befund | Schweregrad | Stand |
| --- | --- | --- |
| C1 bis C4 (Metadaten in einem `Debug`, verwaiste Datei und Abhängigkeit) | Niedrig, Information | Behoben |
| R1: keine Obergrenze für Verbindungen vor der Authentifizierung bei `hirzlad` | Mittel | Ausgeräumt |
| R2: Annahmeschleife ohne Pause bei einem Fehler | Niedrig | Ausgeräumt |
| R3: Speicher des Kerns auf einem gewöhnlichen Linux-Arbeitsplatz nicht gesperrt | Mittel | Ausgeräumt, **mit Restrisiko** (Warnung, Einstellung durch die Administration vorzunehmen) |
| R4: TPM-Prototyp an den Kern gebunden, ohne verwendet zu werden | Niedrig | Ausgeräumt |
| R5: andere Bibliothek für konstante Zeit als die in den Vorgaben genannte | Information | Unverändert (gleiche Garantie) |
| R6: Risiko eines Lecks geheimer Felder über `Debug` | Niedrig | Ausgeräumt |
| R7: öffentliche Fingerabdrücke ohne konstante Zeit verglichen | Information | Unverändert (kein Geheimnis) |
| R8: DNS-Auflösung des Servernamens im Netzwerk sichtbar | Information | Unverändert (verwenden Sie in einem sensiblen Netzwerk eine IP-Adresse) |
| R9: Clients, die die Signatur des Kerns nicht prüften | Information | Ausgeräumt (veröffentlichte Versionen) |
| R10: ungenaues Abhängigkeitsschema in den Vorgaben | Information | Unverändert |
| R11: kein Fuzzing-Ziel für SQLite | Niedrig | Unverändert |

### Durchgang vom 2026-12-02 (Server `hirzlad`) { #passe-du-2026-12-02-serveur-hirzlad }

| Befund | Schweregrad | Stand |
| --- | --- | --- |
| R12: Teilstücke angehängter Dateien ohne Kontingent | Hoch | Ausgeräumt in 2.2.0 (4 GiB je Schließfach) |
| R13: Teilstücke werden nie vom Server entfernt | Mittel | **Offen** (Wachstum durch das Kontingent aus R12 begrenzt) |
| R14: Frames von 16 MiB werden vor der Authentifizierung gelesen | Mittel | Ausgeräumt in 2.2.0 |
| R15: zwei Server auf demselben Datenverzeichnis möglich | Mittel | Ausgeräumt in 2.2.0 |
| R16: sofortiger Stopp bei `SIGTERM`, ohne Audit-Ereignis | Niedrig | **Offen** (kein bestätigter Schreibvorgang geht verloren) |
| R17: CBOR-Dekodierung ohne Elementbudget | Hoch | Ausgeräumt in 2.2.0 |
| R18: unbegrenzte Ereigniswarteschlange während der Versiegelung | Mittel | Ausgeräumt in 2.2.0 |
| R19: Operation vor der Zugriffskontrolle ohne Budget dekodiert | Mittel | Ausgeräumt in 2.2.0 |
| R20: entsiegelter Inhalt von den Geräten ohne Budget dekodiert | Niedrig bis mittel | **Offen**: Ein Mitglied, das in ein Schließfach schreiben darf, kann die Geräte dieses Schließfachs Speicher verbrauchen lassen |

## CSPN-Evaluierung { #evaluation-cspn }

!!! warning "Einschränkung"
    Hirzla ist **weder zertifiziert noch qualifiziert**. Die angestrebte CSPN-Evaluierung ist
    **verschoben** (Entscheidung vom 2026-11-15). Kategorie, Referenzplattform und zu evaluierende
    Version sind nicht festgelegt.

- Der empfohlene Geltungsbereich ist in
  [ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md)
  (auf Französisch) beschrieben, im Status **vorgeschlagen** (noch nicht entschieden):
  Arbeitsplatz und Server unter Linux x86-64 (Debian 12 oder Ubuntu 24.04), Entsperren nur per
  Passwort und Wiederherstellungskit (ohne Windows Hello, Touch ID oder FIDO2), ohne Passkeys,
  TLS `X25519MLKEM768` als Abweichung erklärt, Server mit einem einzigen Knoten und Quorum-Siegel,
  ohne HSM oder syslog über TLS; Anwendung und Erweiterung außerhalb des Geltungsbereichs, mit
  Ausnahme des lokalen Kanals, des Browserprofils und der Prüfung des Ursprungs.
- Ein [Sicherheitsziel](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md)
  (auf Französisch) und eine Evaluierungsakte (`docs/evaluation/`: Administrationsleitfaden,
  Schnittstellen, Abhängigkeiten, Prüfung) sind vorbereitet. Das Sicherheitsziel stammt vom
  2026-11-15 und hinkt dem Code hinterher.
- Der [manuelle Testplan v1](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md)
  (auf Französisch) umfasst 93 Fälle. **Keiner wurde formell durchgeführt** (kein Kästchen
  abgehakt), obwohl seit 1.0.0 Versionen veröffentlicht werden.

## Audits durch Dritte { #audits-tiers }

**Es hat kein Audit von Hirzla durch Dritte stattgefunden.** Einige Abhängigkeiten haben ihre
eigene Vorgeschichte: AWS-LC verfügt über ein nach FIPS 140-3 validiertes Modul, das Hirzla nicht
verwendet (Kompilierung ohne den FIPS-Modus); `chacha20`, das nur für den KeePass-Import verwendet
wird, ist durch ein Audit von NCC Group (2020) abgedeckt. `argon2` und `vsss-rs` haben kein
veröffentlichtes Audit.

Sie möchten zur Evaluierung beitragen oder ein Problem melden:
[Eine Sicherheitslücke melden](signaler.md).
