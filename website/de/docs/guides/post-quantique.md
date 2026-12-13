---
title: Warum Post-Quanten-Kryptografie jetzt
description: "Warum ein postquantensicherer Passwort-Manager schon heute: „Jetzt speichern, später entschlüsseln“, ML-KEM-1024, hybride Verschlüsselung."
---

# Warum Post-Quanten-Kryptografie jetzt

Ein ausreichend leistungsfähiger Quantencomputer würde die heute überall verwendeten
Public-Key-Algorithmen (RSA, elliptische Kurven) brechen. Ein Angreifer kann verschlüsselte
Daten **jetzt speichern**, um sie **später zu entschlüsseln**, sobald er die Mittel dazu hat.
Hirzla kombiniert deshalb für jede Public-Key-Operation, die Ihre Geheimnisse schützt, einen
klassischen Algorithmus mit einem vom NIST standardisierten Post-Quanten-Algorithmus:
ML-KEM-1024 für die Schlüsselvereinbarung, ML-DSA-87 für die Signatur. Beide müssen gebrochen
werden.

## „Jetzt speichern, später entschlüsseln“ { #enregistrer-aujourdhui-dechiffrer-demain }

Niemand kann sagen, wann ein Quantencomputer existieren wird, der RSA oder elliptische Kurven
brechen kann, oder ob es ihn je geben wird. Aber die Frage ist nicht nur das „Wann“:

- heute abgefangene oder gestohlene verschlüsselte Daten können jahrelang **aufbewahrt** werden;
- ein Administrationspasswort, ein Infrastrukturschlüssel oder ein Unternehmensgeheimnis bleibt
  oft lange nützlich;
- der Wechsel des Algorithmus in einem eingesetzten Produkt braucht Zeit: Dateiformat, Protokoll,
  zu aktualisierende Gerätebestände.

Ein Passwort-Manager, der Geheimnisse im Team teilt, lässt per Public-Key-Verfahren
verschlüsselte Schlüssel zirkulieren. Genau das lohnt sich für einen geduldigen Angreifer
aufzuheben.

## Was Hirzla tut { #ce-que-fait-hirzla }

### Hybride Verschlüsselung { #chiffrement-hybride }

| Funktion | Klassisch | Post-Quanten | Kombination |
| --- | --- | --- | --- |
| Schlüsselvereinbarung (Teilen eines Schließfachs, Export, Zustimmungen) | ECDH P-384 | **ML-KEM-1024** (FIPS 203) | Beide Geheimnisse, beide Chiffrate und der Schlüssel des Empfängers fließen in eine HKDF-SHA-512-Ableitung ein: Um den Schlüssel zu ermitteln, muss man beide brechen. |
| Signatur (Operationen, Rollen, Geräte, Transparenzprotokoll, Updates) | ECDSA P-384 | **ML-DSA-87** (FIPS 204) | Beide Signaturen werden immer geprüft und müssen beide gültig sein. |

ML-KEM-1024 und ML-DSA-87 sind die Varianten mit dem höchsten Sicherheitsniveau der
NIST-Standards FIPS 203 und FIPS 204. Die Primitive stammen aus der Bibliothek AWS-LC, über
`aws-lc-rs`, und werden gegen die offiziellen Testvektoren des NIST getestet.

### Warum hybrid und nicht nur Post-Quanten { #pourquoi-hybride-et-pas-seulement-post-quantique }

Die Post-Quanten-Algorithmen sind jung. Eine Schwäche kann darin noch entdeckt werden, im
Algorithmus oder in einer Implementierung. Indem Hirzla daneben einen bewährten klassischen
Algorithmus beibehält, bleibt es mindestens so stark wie ein klassisches Produkt, falls der
Post-Quanten-Algorithmus fällt, und ist gegen den Quantencomputer geschützt, falls der klassische
fällt. Diesen Ansatz empfiehlt die ANSSI (die französische Cybersicherheitsbehörde) für die
Übergangszeit.

### Die symmetrische Verschlüsselung { #le-chiffrement-symetrique }

Ihre Geheimnisse selbst werden mit **AES-256-GCM** verschlüsselt, und der lokale Tresor ist durch
Ihr Master-Passwort geschützt, das **Argon2id** durchläuft. Diese symmetrischen Verfahren sind
nicht auf dieselbe Weise bedroht: Der Grover-Algorithmus halbiert, in Bit gemessen, die
Sicherheitsmarge eines symmetrischen Schlüssels, und ein 256-Bit-Schlüssel behält eine komfortable
Marge. Der Tresor und der Export eines Schließfachs widerstehen einem Quantengegner daher, weil
sie symmetrisch mit 256 Bit arbeiten, nicht dank der hybriden Verschlüsselung.

## Was nicht postquantensicher ist { #ce-qui-nest-pas-post-quantique }

Hirzla sagt das, statt es zu verschweigen:

| Element | Algorithmus | Warum |
| --- | --- | --- |
| Windows Hello | RSA | Vom System vorgegeben. Standardmäßig deaktiviert; nach einer Warnung ausdrücklich zu erlauben. |
| Touch ID | ECDH P-256 mit der Secure Enclave | Von der Apple-Hardware vorgegeben. Standardmäßig deaktiviert, dieselbe Warnung. |
| Passkeys | ES256 oder Ed25519 | Von den Websites und der Norm WebAuthn vorgegeben. In der Erweiterung standardmäßig deaktiviert. |
| TOTP-Codes | HMAC-SHA-1, SHA-256 oder SHA-512 | Von den Websites vorgegeben (erklärte Ausnahme, ADR 0010). |
| TLS-Kanal zu `hirzlad` | X25519 + ML-KEM-768 | Hybrid, aber auf dem Niveau von ML-KEM-768: Die Gruppe P-384 + ML-KEM-1024 ist in der TLS-Bibliothek nicht verfügbar. Der Inhalt ist ohnehin bereits Ende-zu-Ende-verschlüsselt mit hybridem ML-KEM-1024. |
| TLS-Zertifikat des Servers | klassische Signatur | Ausgeglichen: Die Identität des Servers beruht auf seinem hybriden Schlüssel, der gepinnt und an die Sitzung gebunden ist. |

!!! warning "Einschränkung"
    Wenn Sie Windows Hello oder Touch ID erlauben, könnte ein Quantengegner, der den
    zugehörigen öffentlichen Schlüssel und eine Kopie der Tresordatei erlangt hat, den Tresor
    öffnen. Ein FIDO2-Schlüssel (`hmac-secret`, symmetrisch) hat dieses Risiko nicht. Das
    Master-Passwort bleibt immer gültig.

Der Algorithmus SLH-DSA, als Ergänzung für bestimmte Wurzelsignaturen vorgesehen, wird nicht
verwendet: Er ist in der gewählten Bibliothek nicht verfügbar.

## Und im Self-Modus, ohne Server? { #et-en-mode-self-sans-serveur }

Im Self-Modus läuft nichts über das Netzwerk: Das Risiko „jetzt speichern“ betrifft vor allem eine
Kopie der Tresordatei oder eines Schließfach-Exports, die durch symmetrische Verschlüsselung mit
256 Bit und durch Ihr Passwort geschützt sind. Die Qualität des
[Master-Passworts](mot-de-passe-maitre.md) zählt dann mehr als die hybride Verschlüsselung.

## Was das nicht bedeutet { #ce-que-cela-ne-veut-pas-dire }

- Hirzla ist weder zertifiziert noch qualifiziert, und es hat kein Audit durch Dritte
  stattgefunden. Es ist nach den Empfehlungen der ANSSI entwickelt.
- Post-Quanten-Kryptografie schützt die Verschlüsselung, nicht einen kompromittierten Rechner:
  Schadsoftware, die aktiv ist, während der Tresor entsperrt ist, liest, was Sie lesen.

Die Einzelheiten zu den Algorithmen, zur Schlüsselhierarchie und zu den Tests stehen unter
[Post-Quanten-Kryptografie](../securite/cryptographie.md).
