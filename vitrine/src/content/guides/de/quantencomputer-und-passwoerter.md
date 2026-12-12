---
title: Quantencomputer und Passwörter
h1: Was ändert der Quantencomputer für Ihre Passwörter?
description: "Shor, Grover, „Jetzt speichern, später entschlüsseln“, FIPS 203 und 204, Hybridisierung nach ANSSI: was sich für Passwort-Manager ändert und was nicht."
answer: Ein ausreichend leistungsfähiger Quantencomputer würde RSA und elliptische Kurven brechen, die zum Schlüsselaustausch und zum Signieren dienen, symmetrische Verschlüsselung wie AES-256 aber nur schwächen. Bei einem Passwort-Manager betrifft das Risiko vor allem das Teilen, die Synchronisierung und die Signaturen; ein schwaches Master-Passwort bleibt schwach, mit oder ohne Quantencomputer.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 7
translationOf: ordinateur-quantique-et-mots-de-passe
productLinks:
  - href: /de/post-quanten/
    label: Die hybride Post-Quanten-Verschlüsselung von Hirzla
  - href: /de/sicherheit/
    label: Architektur und Sicherheitsmodell von Hirzla
  - href: /de/server/
    label: Teilen und Synchronisieren mit dem blinden Server
related:
  - de/master-passwort-erstellen
  - de/anssi-cnil-empfehlungen
  - de/totp-und-passkeys
sources:
  - label: NIST FIPS 203, Module-Lattice-Based Key-Encapsulation Mechanism Standard (ML-KEM, August 2024)
    href: https://csrc.nist.gov/pubs/fips/203/final
  - label: NIST FIPS 204, Module-Lattice-Based Digital Signature Standard (ML-DSA, August 2024)
    href: https://csrc.nist.gov/pubs/fips/204/final
  - label: NIST FIPS 205, Stateless Hash-Based Digital Signature Standard (SLH-DSA, August 2024)
    href: https://csrc.nist.gov/pubs/fips/205/final
  - label: ANSSI, Stellungnahme zur Migration auf Post-Quanten-Kryptografie (Folgestellungnahme 2023, 21. Dezember 2023, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
  - label: NIST, Projekt Post-Quantum Cryptography
    href: https://csrc.nist.gov/projects/post-quantum-cryptography
  - label: RFC 9106, Argon2 Memory-Hard Function for Password Hashing
    href: https://www.rfc-editor.org/rfc/rfc9106
  - label: Hirzla, Kryptografie-Dossier (docs/crypto.md, auf Französisch)
    href: https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md
---

Der Quantencomputer taucht in Diskussionen über Sicherheit häufig auf, zwischen spektakulären Ankündigungen und vagen Befürchtungen. Für Ihre Passwörter ist die Wirklichkeit differenzierter: Manche Schutzmechanismen würden fallen, andere hielten sehr gut stand. Dieser Ratgeber erklärt, welche, was die 2024 veröffentlichten Standards ändern und was das konkret für einen Passwort-Manager bedeutet.

## Was würde ein Quantencomputer brechen?

Ein großer Quantencomputer würde die heute verwendete **Public-Key**-Kryptografie brechen, nicht aber die **symmetrische** Kryptografie. Diese Unterscheidung ist entscheidend.

- **Der Shor-Algorithmus** löst die Faktorisierung und den diskreten Logarithmus effizient. Auf diesen Problemen beruhen RSA, Diffie-Hellman und elliptische Kurven (ECDH, ECDSA, Ed25519). Mit einer ausreichend leistungsfähigen Maschine könnte ein Angreifer den privaten Schlüssel aus dem öffentlichen Schlüssel berechnen. Betroffen sind der **Schlüsselaustausch** (wie sich zwei Geräte auf ein gemeinsames Geheimnis einigen) und die **Signaturen** (wie man beweist, wer was geschrieben hat).
- **Der Grover-Algorithmus** beschleunigt die erschöpfende Suche, aber nur quadratisch. Theoretisch halbiert er die Zahl der Sicherheitsbits eines symmetrischen Schlüssels oder einer Hashfunktion: Ein AES-256-Schlüssel behielte eine Reserve in der Größenordnung von 128 Bit, was außer Reichweite bleibt. Deshalb empfiehlt die ANSSI (die französische Cybersicherheitsbehörde) vorsorglich ein Niveau, das mindestens AES-256 für die Blockverschlüsselung und SHA2-384 für das Hashing entspricht, in ihrer [Folgestellungnahme von 2023](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (auf Französisch).

Öffentlich bekannt ist heute keine Maschine, die RSA oder elliptische Kurven brechen kann. Niemand kann mit Sicherheit sagen, wann es sie geben wird. Die Frage lautet also nicht „Sollte man in Panik geraten?“, sondern „Welche Daten müssen lange genug geheim bleiben, damit es darauf ankommt?“.

## Warum sollte man sich schon jetzt darum kümmern?

Weil ein Angreifer heute verschlüsselte Daten aufzeichnen und abwarten kann, bis er sie entschlüsseln kann. Diese Bedrohung hat einen Namen: [„Jetzt speichern, später entschlüsseln“](/de/glossar/#enregistrer-maintenant-dechiffrer-plus-tard) (englisch „harvest now, decrypt later“).

Für das Sammeln braucht sie keinen Quantencomputer. Es genügt, Netzwerkverkehr, eine Sicherung oder die verschlüsselten Blöcke zu kopieren, die über einen Synchronisierungsserver laufen. Beruht der Schutz dieser Daten auf einem klassischen Schlüsselaustausch, werden sie an dem Tag lesbar, an dem eine ausreichende Maschine existiert.

Viele Passwörter leben aber lange: der Zugang zu einem E-Mail-Konto, zu einer Bank, zu einem Infrastrukturserver, ein WLAN-Schlüssel eines Unternehmens. Ein Geheimnis, das in zehn Jahren noch Wert hat, muss gegen das geschützt sein, was es in zehn Jahren geben wird. Die ANSSI empfiehlt insbesondere einen hybriden Schutz für Produkte, die Informationen über das Jahr 2030 hinaus schützen sollen oder nach 2030 noch verwendet werden.

## Welche Post-Quanten-Standards gibt es?

Das NIST hat im August 2024 drei Standards für Post-Quanten-Kryptografie veröffentlicht, die den Algorithmen von Shor und Grover standhalten sollen.

| Standard | Algorithmus | Funktion | Grundlage |
| --- | --- | --- | --- |
| [FIPS 203](https://csrc.nist.gov/pubs/fips/203/final) | ML-KEM (früher Kyber) | Schlüsselvereinbarung | Gitter |
| [FIPS 204](https://csrc.nist.gov/pubs/fips/204/final) | ML-DSA (früher Dilithium) | Signatur | Gitter |
| [FIPS 205](https://csrc.nist.gov/pubs/fips/205/final) | SLH-DSA (früher SPHINCS+) | Signatur | Hashfunktionen |

Gemessen an der Geschichte der Kryptografie sind diese Algorithmen jung. Die ANSSI erinnert daran, dass mehrere Post-Quanten-Kandidaten in den letzten Jahren klassischen Angriffen zum Opfer gefallen sind, und zieht daraus einen klaren Schluss: Man muss sie mit bewährten klassischen Algorithmen **kombinieren**.

## Was empfiehlt die ANSSI?

Die ANSSI empfiehlt die **Hybridisierung**: einen Post-Quanten-Algorithmus mit einem gut untersuchten klassischen Algorithmus zu kombinieren, sodass beide gebrochen werden müssten. In ihrer Folgestellungnahme vom 21. Dezember 2023 „betont sie weiterhin nachdrücklich die Notwendigkeit der Hybridisierung überall dort, wo ein Post-Quanten-Schutz nötig ist, sowohl kurz- als auch mittelfristig“.

Die Kernpunkte dieser Stellungnahme:

- **Hybridisierung** jedes asymmetrischen Post-Quanten-Algorithmus, außer bei hashbasierten Signaturen (SLH-DSA, XMSS, LMS), bei denen sie optional sein kann.
- **Hohe Sicherheitsniveaus**: vorzugsweise NIST-Stufe 5 (entspricht AES-256), andernfalls Stufe 3, für ML-KEM wie für ML-DSA.
- **Großzügig dimensionierte symmetrische Verfahren**: mindestens AES-256 und SHA2-384.
- **Schrittweiser Übergang**, vorrangig für Produkte, die Informationen langfristig schützen.

Die vollständige Stellungnahme wird von der ANSSI veröffentlicht: [Stellungnahme der ANSSI zur Migration auf Post-Quanten-Kryptografie (Folgestellungnahme 2023)](https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf) (auf Französisch).

## Was ändert das für einen Passwort-Manager?

Bei einem Passwort-Manager betrifft das Quantenrisiko alles, was einen öffentlichen Schlüssel verwendet, also alles, was Ihren Rechner verlässt. Der lokale Tresor beruht dagegen vor allem auf symmetrischen Verfahren.

| Funktion des Passwort-Managers | Beteiligter Mechanismus | Quantenrisiko |
| --- | --- | --- |
| Verschlüsselung des Tresors auf der Festplatte | Symmetrisch (AES) und Ableitung des Master-Passworts | Gering bei AES-256 und starkem Master-Passwort |
| Ein Passwort mit einem Kollegen teilen | Schlüsselaustausch (für jemanden verschlüsseln) | Hoch bei rein klassischem Austausch |
| Synchronisierung zwischen Geräten | Schlüsselaustausch, dann Transportkanal | Hoch, wenn der Inhalt nur durch klassisches TLS geschützt ist |
| Nachweis des Urhebers einer Änderung, Zugriffsrechte | Signatur | Hoch bei rein klassischer Signatur |
| Software-Updates | Signatur des Herausgebers | Hoch bei rein klassischer Signatur |

Konkret sollten Sie einem Passwort-Manager folgende Fragen stellen: Beruhen Teilen und Synchronisierung auf einem Post-Quanten- oder zumindest hybriden Schlüsselaustausch? Sind die Signaturen, die Rechte und Updates schützen, hybrid? Arbeitet die symmetrische Verschlüsselung mit 256 Bit?

## Was ändert der Quantencomputer nicht?

Der Quantencomputer macht ein schwaches Passwort nicht stark und ein starkes nicht schwach. Die meisten alltäglichen Risiken haben mit Quanten nichts zu tun.

- **Ein schwaches Master-Passwort bleibt schwach.** Gelangt jemand an eine Kopie Ihres Tresors, wird er versuchen, das Master-Passwort zu erraten. Grover bringt theoretisch nur eine quadratische Beschleunigung, die sich gegen eine Funktion wie Argon2id ([RFC 9106](https://www.rfc-editor.org/rfc/rfc9106)), die bei jedem Versuch viel Speicher verlangt, schwer ausnutzen lässt. Ein Passwort aus einem Wörterbuch fällt aber schon mit einem gewöhnlichen Computer. Unser Ratgeber [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/) erklärt, wie Sie eines wählen, das standhält.
- **Phishing, Spyware und Wiederverwendung** bleiben die häufigsten Ursachen gestohlener Konten.
- **Die Sicherheit der Websites selbst** hängt nicht von Ihrem Passwort-Manager ab. Speichert eine Website ihre Passwörter schlecht und erleidet ein Leak, besteht die einzige Abwehr darin, für diese Website ein einzigartiges Passwort zu haben (siehe [Was tun nach einem Passwort-Leak?](/de/ratgeber/nach-einem-passwort-leak/)).
- **TOTP-Codes und Passkeys** verwenden klassische Algorithmen, die die Website wählt, nicht Ihr Passwort-Manager. Ihre Weiterentwicklung hängt von den Websites und den WebAuthn-Standards ab.

## Wie setzt Hirzla diese Grundsätze um?

Hirzla kombiniert für jede Public-Key-Operation einen klassischen und einen standardisierten Post-Quanten-Algorithmus: Beide müssen gebrochen werden. Die symmetrische Verschlüsselung arbeitet überall mit 256 Bit. Die Parameter sind im [Kryptografie-Dossier](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (auf Französisch) veröffentlicht.

| Funktion | Mechanismus | Referenz |
| --- | --- | --- |
| Schlüsselvereinbarung | ECDH P-384 + ML-KEM-1024, kombiniert mit HKDF-SHA-512 | FIPS 203 |
| Signatur | ECDSA P-384 + ML-DSA-87, beide müssen gültig sein | FIPS 204 |
| Authentifizierte Verschlüsselung | AES-256-GCM, ein Schlüssel pro Version eines Geheimnisses | SP 800-38D |
| Schlüsselumhüllung | AES-256-KW mit Padding | RFC 5649 |
| Hashing | SHA-384, SHA-512; SHA3-256 für das Audit-Protokoll | FIPS 180-4, FIPS 202 |
| Ableitung | HKDF-SHA-512 | RFC 5869 |
| Master-Passwort | Argon2id, mindestens 64 MiB, pro Rechner kalibriert | RFC 9106 |

ML-KEM-1024 und ML-DSA-87 entsprechen NIST-Stufe 5, die die ANSSI vorzugsweise empfiehlt. Post-Quanten-Verfahren schützen das Teilen der Schließfächer, die Signatur jeder Änderung, die Zuweisung der Rollen, das Manifest der ausführbaren Dateien und die Aktualisierungspakete. Der Transport zum Server nutzt TLS 1.3 mit einer hybriden Gruppe, doch der Inhalt ist ohnehin Ende-zu-Ende-verschlüsselt, bevor er übertragen wird.

Was Hirzla nicht oder noch nicht tut:

- **SLH-DSA (FIPS 205) wird derzeit nicht verwendet**: Die gewählte Kryptografiebibliothek stellt es nicht bereit.
- **TOTP-Codes, Passkeys und der SSH-Agent bleiben klassisch**: Diese Mechanismen werden von der Website oder dem Server vorgegeben und liegen außerhalb des Post-Quanten-Bereichs von Hirzla. Sie schützen keine Daten von Hirzla (siehe den Ratgeber [TOTP-Codes und Passkeys](/de/ratgeber/totp-und-passkeys/)).
- **Windows Hello und Touch ID beruhen auf klassischer Kryptografie.** Deshalb sind diese Entsperrmethoden standardmäßig deaktiviert und lassen sich erst nach einer Warnung aktivieren. Ein FIDO2-Sicherheitsschlüssel hat dieses Risiko nicht, und das Master-Passwort bleibt immer gültig.
- **Keine Zertifizierung.** Hirzla wurde nach den Empfehlungen der ANSSI entwickelt. Es ist bisher weder zertifiziert noch qualifiziert.

Der Passwort-Generator der Anwendung zeigt die Entropie gegenüber einer klassischen und gegenüber einer Quantensuche an, sodass die Reserve eines Passworts konkret sichtbar wird. Weiterführend erläutern die Seite [Hirzla und Post-Quanten-Kryptografie](/de/post-quanten/) und die [Dokumentation zur Post-Quanten-Verschlüsselung](https://docs.hirzla.fr/de/decouvrir/post-quantique/) diese Entscheidungen.
