---
title: Post-Quanten-Kryptografie
description: "Kryptografie von Hirzla 2.4.0: ML-KEM-1024 und ML-DSA-87 hybrid mit P-384, AES-256-GCM, Argon2id, TLS SecP384r1MLKEM1024, und was klassisch bleibt."
---

# Post-Quanten-Kryptografie

Diese Seite beschreibt die tatsächlich von Hirzla 2.4.0 verwendete Kryptografie: jedes Primitiv,
seinen Einsatz, seine Bibliothek und seine Grenzen. Zusammengefasst: Jede Schlüsselvereinbarung
und jede Signatur, die Daten von Hirzla schützt, ist **hybrid**, ein klassisches Primitiv (P-384)
und ein standardisiertes Post-Quanten-Primitiv (ML-KEM-1024, FIPS 203; ML-DSA-87, FIPS 204), und
für einen Angriff müssen beide gebrochen werden. Einige von Dritten vorgegebene Mechanismen
bleiben klassisch; sie sind weiter unten aufgeführt.

Das Team schreibt keinen eigenen Algorithmus: Hirzla setzt Primitive aus bestehenden Bibliotheken
zusammen. Die vollständige Spezifikation steht in
[`docs/crypto.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (auf Französisch).

## Suite V1 { #suite-v1 }

Alle verschlüsselten oder signierten Objekte tragen die Suite-Kennung `0x0001` (Suite V1). Sofern
nicht anders angegeben, stammen die Primitive aus **AWS-LC**, über die Rust-Bibliothek
`aws-lc-rs` 1.19.

| Funktion | Primitiv | Einsatz in Hirzla | Bibliothek | Referenz |
| --- | --- | --- | --- | --- |
| Schlüsselvereinbarung | ECDH P-384 + ML-KEM-1024, kombiniert durch HKDF-SHA-512 | Hülle der Schließfachschlüssel für jedes Gerät, Export eines Schließfachs, Post für Zustimmungen | `aws-lc-rs` | FIPS 203, SP 800-56A |
| Signatur | ECDSA P-384 (SHA-384) + ML-DSA-87 (reine Variante, leerer Kontext, randomisierte Signatur) | Operationen, Gerätezertifikate, Rollenzuweisungen, Köpfe des Protokolls, Manifest der Clients, Aktualisierungspakete, Wiederherstellungsanteile | `aws-lc-rs` | FIPS 204, FIPS 186-5 |
| Authentifizierte Verschlüsselung | AES-256-GCM, 96-Bit-Nonce von der Bibliothek erzeugt, assoziierte Daten verpflichtend | Jede Version eines Geheimnisses, Versiegelung des lokalen Tresors | `aws-lc-rs` | SP 800-38D |
| Schlüsselumhüllung | AES-256-KW mit Auffüllung | Datenschlüssel unter dem Schließfachschlüssel, Geräteschlüssel unter jeder Entsperrmethode | `aws-lc-rs` | RFC 5649 |
| Ableitung | HKDF-SHA-512, Salt verpflichtend, typisierter Kontext (`hirzla/v1/…`) | Alle abgeleiteten Schlüssel | `aws-lc-rs` | RFC 5869 |
| Hashing | SHA-384, SHA-512; SHA3-256 | Transparenzprotokoll und Fingerabdrücke; Kette des Audit-Protokolls | `aws-lc-rs` | FIPS 180-4, FIPS 202 |
| Passwort | Argon2id v1.3 | Master-Passwort, Passwort für den Export eines Schließfachs | RustCrypto `argon2` 0.6 | RFC 9106 |
| Geheimnisteilung | Shamir über GF(2^8), hybrid signierte Anteile | Wiederherstellungskit, Siegel von `hirzlad` | `vsss-rs` 6.0.1 | (keine Norm) |
| Vergleich in konstanter Zeit | `verify_slices_are_equal` | Tags, Fingerabdrücke, geheime Werte | `aws-lc-rs` | |

Jeder Signatur wird ein Domänen-Tag vorangestellt (eines je Schlüsselrolle): Eine für einen Zweck
erzeugte Signatur kann nicht für einen anderen wiederverwendet werden. Der Aufrufer liefert nie
eine Nonce. Ein Entschlüsselungsfehler verrät nicht, warum er aufgetreten ist.

!!! note "SLH-DSA"
    Die Spezifikation sieht SLH-DSA-SHA2-256s (FIPS 205) **zusätzlich** zur hybriden Signatur für
    die Wurzeln und die Versionen vor. `aws-lc-rs` 1.19 stellt es nicht bereit: Es wird derzeit
    nicht verwendet.

## Der hybride Kombinierer { #le-combinateur-hybride }

Die beiden gemeinsamen Geheimnisse werden so kombiniert:

```text
ss = HKDF-SHA-512(
  ikm  = ss_ecdh || ss_mlkem,
  salt = "hirzla/kem/v1",
  info = suite_id || ct_ecdh || ct_mlkem || pk_destinataire || contexte )
```

Die Ausgabe ist 32 Byte lang. Beide Geheimnisse, beide Chiffrate und der öffentliche Schlüssel des
Empfängers gehen in die Ableitung ein: Um den Schlüssel zu ermitteln, müssen sowohl ECDH P-384 als
auch ML-KEM-1024 gebrochen werden.

Bei der Signatur werden **immer** beide Komponenten geprüft, und die Signatur wird nur akzeptiert,
wenn beide gültig sind. Eine gültige ML-DSA-87-Signatur zusammen mit einer falschen
ECDSA-Signatur wird abgelehnt, und umgekehrt.

## Master-Passwort: Argon2id { #mot-de-passe-maitre-argon2id }

| Parameter | Wert |
| --- | --- |
| Akzeptierte Grenzen | Speicher von 64 MiB bis 4 GiB, 3 bis 64 Durchläufe, Parallelität von 1 bis 16, Salt von 32 Byte; jeder Wert außerhalb der Grenzen wird vor der Berechnung abgelehnt |
| Kalibrierung beim Anlegen des Tresors | Angestrebte Dauer von etwa 1 Sekunde auf dem Arbeitsplatz; Speicher auf 1 GiB begrenzt; Parallelität gleich der Zahl der Kerne, begrenzt zwischen 1 und 4. Die Kalibrierung beginnt beim Minimum, verdoppelt den Speicher und fügt dann Durchläufe hinzu |
| Vorbereitung des Passworts | Unicode-Normalisierung NFC, Löschen nach Gebrauch |
| Bremse gegen Versuche | 3 freie Fehlversuche, danach eine Wartezeit, die sich mit jedem Fehlversuch verdoppelt, bis 300 s |
| Export eines Schließfachs | Feste Kosten: 256 MiB, 3 Durchläufe, Parallelität 4 |

Die gewählten Parameter werden in den Kopf des Tresors geschrieben und bei jedem Öffnen
wiederverwendet. Sie ersetzen kein starkes Passwort (siehe
[Ein Master-Passwort wählen](../guides/mot-de-passe-maitre.md)).

## Schlüsselhierarchie { #hierarchie-des-cles }

1. **Geräteschlüssel** (`DeviceKey`): 32 zufällige Bytes, eigen für eine Tresordatei. Er wird von
   jeder Entsperrmethode getrennt umhüllt (Passwort, Wiederherstellungskit, FIDO2-Schlüssel,
   Windows Hello, Touch ID). Ein von ihm abgeleiteter Schlüssel versiegelt den gesamten lokalen
   Inhalt des Tresors.
2. **Mitgliedsschlüssel**: hybrides Signaturschlüsselpaar. Er signiert nur Gerätezertifikate und
   -widerrufe sowie das Profil des Mitglieds.
3. **Schlüsselpaare des Geräts**: ein Austauschschlüsselpaar (ML-KEM-1024 + P-384) und ein
   Signaturschlüsselpaar (ML-DSA-87 + P-384), vom Mitgliedsschlüssel zertifiziert und im Tresor
   versiegelt.
4. **Schließfachschlüssel**: einer je Schließfach und Epoche. Er wird hybrid für jedes nicht
   widerrufene Gerät jedes Lesers umhüllt. Er wechselt, wenn ein Mitglied oder ein Gerät entfernt
   wird.
5. **Datenschlüssel**: einer je Version eines Geheimnisses, mit AES-KW unter dem
   Schließfachschlüssel umhüllt.
6. **Auf Seiten des Servers**: ein AES-256-Wurzelschlüssel, nach Shamir auf `t` von `n`
   Treuhändern aufgeteilt, schützt einen Speicherschlüssel (zweite Versiegelung jedes Datensatzes)
   und den Signaturschlüssel des Servers.

Die assoziierten Daten jeder Verschlüsselung binden das Schließfach, die Kennung des Blocks, den
Autor, seinen Rang und die Epoche: Ein verschobener oder wiedereingespielter Block lässt sich
nicht entschlüsseln.

!!! warning "Einschränkung"
    Ohne [an den Arbeitsplatz gebundenen Tresor](#coffre-lie-au-poste) wird der Geräteschlüssel
    **nicht** von einem Chip verwahrt: Das Master-Passwort allein öffnet eine Kopie der Datei, auf
    jedem beliebigen Rechner. Der Schutz eines kopierten Tresors beruht dann auf Argon2id und auf
    der Stärke des Passworts. Ein registrierter FIDO2-Schlüssel öffnet eine Kopie ebenfalls
    anderswo (das ist beabsichtigt), mit dem physischen Schlüssel und seiner PIN.

### An den Arbeitsplatz gebundener Tresor { #coffre-lie-au-poste }

Seit 2.1.0 kann ein Tresor an den Arbeitsplatz gebunden werden (Methode vom Typ 8): Der
Entsperrschlüssel hängt dann sowohl von Argon2id als auch von einem Material ab, das die Secure
Enclave verwahrt. Das Passwort allein öffnet eine Kopie der Datei anderswo nicht mehr, und das
Wiederherstellungskit wird zur einzigen Rettung, wenn der Arbeitsplatz verloren geht. Der Tresor
wechselt dann zu Format 4.

!!! warning "Einschränkung"
    Der an den Arbeitsplatz gebundene Tresor ist nur unter macOS verfügbar (Mac mit Apple-Chip,
    einzige veröffentlichte Mac-Architektur), und nur über die Befehlszeile
    (`hirzla methods bind`). Weder Windows noch Linux.

## Der TLS-Kanal zwischen Arbeitsplatz und Server { #le-canal-tls-entre-le-poste-et-le-serveur }

| Parameter | Wert |
| --- | --- |
| Bibliothek | `rustls` 0.23 mit dem Anbieter AWS-LC |
| Version | Nur TLS 1.3 (kein TLS 1.2) |
| Schlüsselaustausch | `SecP384r1MLKEM1024` (P-384 + ML-KEM-1024) zuerst; `X25519MLKEM768` (X25519 + ML-KEM-768) weiterhin akzeptiert; keine rein klassische Gruppe |
| Zertifikat des Servers | **Klassische** Signatur, ausgestellt von der Zertifizierungsstelle des Standorts |
| Tatsächliche Authentifizierung | Hybrider Schlüssel des Servers, beim Verbinden gepinnt; hybride Signaturen von Server und Gerät, an die TLS-Sitzung gebunden über den Exporter `EXPORTER-hirzla-v1-auth` |

**Seit Version 2.4.0** handeln ein aktueller Arbeitsplatz und ein aktueller Server P-384 +
ML-KEM-1024 (`SecP384r1MLKEM1024`) aus, das Profil der Hirzla-Suite. Die Gruppe `X25519MLKEM768`,
bis Version 2.3.0 die einzige verfügbare, wird für noch nicht aktualisierte Arbeitsplätze und
Server weiterhin akzeptiert: Eine Verbindung mit einem von ihnen verwendet ML-KEM-768
(NIST-Kategorie 3). In beiden Fällen ist der Inhalt, der diesen Kanal durchläuft, bereits
Ende-zu-Ende mit hybridem ML-KEM-1024 verschlüsselt. Der Kanal schützt nur die Metadaten.

## Was nicht postquantensicher ist { #ce-qui-nest-pas-post-quantique }

| Mechanismus | Algorithmus | Warum | Folge |
| --- | --- | --- | --- |
| Entsperren mit Windows Hello | RSA-2048-Signatur | Einziger vom System angebotener Mechanismus | Ein Angreifer, der den öffentlichen Schlüssel während einer offenen Sitzung gelesen hat und künftig über einen Quantencomputer verfügt, kann eine an diesem Tag gezogene Kopie des Tresors öffnen. **Standardmäßig deaktiviert**, Hinzufügen ohne ausdrückliche Annahme des Risikos abgelehnt |
| Entsperren mit Touch ID | ECDH P-256 mit der Secure Enclave | Einziger vom System angebotener Mechanismus | Dasselbe Risiko, dieselbe Standardeinstellung |
| Passkeys | ES256 (ECDSA P-256) oder Ed25519 | Von WebAuthn und der Website vorgegeben | Ein Quantenangreifer erhielte Zugang zur Website, nicht zum Tresor. Funktion in der Erweiterung standardmäßig deaktiviert |
| TOTP-Codes | HMAC-SHA-1, SHA-256 oder SHA-512 | Von der Website vorgegeben (RFC 6238) | Symmetrisch: kein nennenswertes Quantenrisiko für den Tresor |
| TLS-Zertifikat des Servers | Signatur der Zertifizierungsstelle des Standorts | TLS-Ökosystem | Ausgeglichen durch die an die Sitzung gebundenen hybriden Signaturen |
| KeePass-Import | AES, ChaCha20, Salsa20, HMAC-SHA-256 | Format von KeePass | Dient nur zum Lesen einer KeePass-Datenbank, nie zum Versiegeln eines Hirzla-Tresors |

Das Entsperren mit einem FIDO2-Schlüssel (`hmac-secret`) ist symmetrisch und hat nicht das Risiko
von Windows Hello und Touch ID. Siehe [Sperren und entsperren](../utiliser/deverrouillage.md).

!!! note "Tresor, Export und Sicherungen: symmetrisch"
    Die Tresordatei, ein Export eines Schließfachs und eine Sicherungskopie enthalten keinen
    öffentlichen Schlüssel: Sie sind durch AES-256 und Argon2id geschützt. Ein symmetrischer
    Algorithmus mit 256-Bit-Schlüssel gilt gegenüber einem Quantencomputer als robust. Ihre
    Widerstandsfähigkeit beruht also nicht auf dem hybriden Verfahren, sondern auf der
    Schlüssellänge und der Stärke des Passworts.

## Bibliotheken und Stand ihrer Evaluierung { #bibliotheques-et-etat-de-leur-evaluation }

| Bibliothek | Aufgabe | Stand |
| --- | --- | --- |
| AWS-LC (`aws-lc-rs` 1.19) | Alle Primitive außer Argon2id und Shamir | **Ohne** ihren FIPS-Modus kompiliert. AWS-LC verfügt über ein nach FIPS 140-3 validiertes Modul, aber Hirzla verwendet diese Variante nicht: Auf diese Validierung kann man sich nicht berufen |
| RustCrypto `argon2` 0.6 | Argon2id | **Kein veröffentlichtes Audit**. Abgedeckt durch den Testvektor aus RFC 9106 und einen Kreuztest mit der C-Referenzimplementierung |
| `vsss-rs` 6.0.1 | Shamir-Teilung | **Kein veröffentlichtes Audit** (es ist keine RustCrypto-Bibliothek). Abgedeckt durch eigenschaftsbasierte Tests, einen χ²-Test und einen Test auf konstante Zeit nach Art von dudect; Anteile durch hybride Signatur authentifiziert |
| `rustls` 0.23 | TLS 1.3 | Anbieter AWS-LC |

Alle Versionen sind in `Cargo.lock` festgeschrieben und werden mit `cargo deny` kontrolliert.

## Agilität { #agilite }

Jedes verschlüsselte oder signierte Objekt trägt seine Suite-Kennung auf zwei Bytes. Eine Suite
kann für das Schreiben gesperrt werden und dennoch lesbar bleiben, solange die Daten im
Hintergrund neu verschlüsselt werden. Würde eines der Primitive der Suite V1 gebrochen, schützt
die andere Hälfte des hybriden Verfahrens die Daten weiter, während auf eine neue Suite
umgestellt wird.

Warum diese Wahl heute: [Warum postquantensicher, und warum jetzt](../guides/post-quantique.md).
