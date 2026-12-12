---
title: "Passwort-Empfehlungen von ANSSI und CNIL"
h1: Was empfehlen ANSSI und CNIL für Passwörter?
description: "Die französischen Passwort-Empfehlungen zusammengefasst: ANSSI (Leitfaden Authentifizierung 2021, IT-Grundhygiene) und CNIL (Beschluss 2022-100)."
answer: Die CNIL legt seit 2022 ein Mindestniveau fest, das 80 Bit Entropie für ein allein verwendetes Passwort entspricht, etwa 12 Zeichen aus vier Zeichenarten oder eine Phrase aus 7 Wörtern, und verlangt für gewöhnliche Konten keinen periodischen Wechsel mehr. Die ANSSI empfiehlt Multi-Faktor-Authentifizierung, ein anderes Passwort für jeden Dienst und die Nutzung eines Passwort-Tresors.
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 10
translationOf: recommandations-anssi-cnil
productLinks:
  - href: /de/sicherheit/
    label: Wie Hirzla Ihre Geheimnisse schützt
  - href: /de/passwort-generator/
    label: Generator für Passwörter und Passphrasen
  - href: /de/unternehmen/
    label: Hirzla in einer Organisation einführen
related:
  - de/master-passwort-erstellen
  - de/passphrase-oder-passwort
  - de/nach-einem-passwort-leak
sources:
  - label: CNIL, Beschluss Nr. 2022-100 vom 21. Juli 2022 über die Annahme einer Empfehlung zu Passwörtern und anderen geteilten Geheimnissen (PDF, auf Französisch)
    href: https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf
  - label: CNIL, Passwörter, Empfehlungen, um die eigene Sicherheit im Griff zu behalten (auf Französisch)
    href: https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite
  - label: ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (ANSSI-PG-078, Version 2.0 vom 8. Oktober 2021, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf
  - label: ANSSI, Leitfaden zur IT-Grundhygiene, die Sicherheit des Informationssystems mit 42 Maßnahmen stärken (Version 2.0, September 2017, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf
  - label: ANSSI, Stellungnahme zur Migration auf Post-Quanten-Kryptografie (Folgestellungnahme 2023, auf Französisch)
    href: https://messervices.cyber.gouv.fr/documents-guides/Avis%20de%20l%27ANSSI%20sur%20la%20migration%20vers%20la%20cryptographie.pdf
---

In Frankreich veröffentlichen zwei Institutionen maßgebliche Empfehlungen zu Passwörtern: die **ANSSI** (die französische Cybersicherheitsbehörde, Agence nationale de la sécurité des systèmes d’information) und die **CNIL**, die französische Datenschutzbehörde. Ihre Texte sind umfangreich und richten sich in erster Linie an Organisationen. Dieser Ratgeber fasst das Wesentliche zusammen, mit genauen Verweisen auf die offiziellen Texte (alle auf Französisch). Die Angaben und Links wurden am 12. Dezember 2026 geprüft.

Diese Zusammenfassung ersetzt die Texte nicht: Im Zweifel ist die offizielle Fassung maßgeblich.

## Welches sind die maßgeblichen Texte?

Drei Dokumente decken das Thema im Wesentlichen ab. Sie sind für sich genommen nicht verbindlich, beschreiben aber den Stand der Technik, auf den sich die Behörden stützen.

| Text | Urheber | Fassung | Zielgruppe |
| --- | --- | --- | --- |
| [Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern](https://messervices.cyber.gouv.fr/documents-guides/anssi-guide-authentification_multifacteur_et_mots_de_passe.pdf) (ANSSI-PG-078) | ANSSI, unter Mitwirkung der CNIL | 2.0, 8. Oktober 2021 | Entwickler, Administratoren, Informationssicherheitsbeauftragte, IT-Leitung, Benutzer |
| [Beschluss Nr. 2022-100 vom 21. Juli 2022](https://www.cnil.fr/sites/default/files/atoms/files/deliberation-2022-100-du-21-juillet-2022_recommandation-aux-mots-de-passe.pdf), Empfehlung zu Passwörtern und anderen geteilten Geheimnissen | CNIL | Hebt den Beschluss 2017-012 auf | Stellen, die personenbezogene Daten verarbeiten |
| [Leitfaden zur IT-Grundhygiene](https://messervices.cyber.gouv.fr/documents-guides/guide_hygiene_informatique_anssi.pdf), 42 Maßnahmen | ANSSI | 2.0, September 2017 | Einrichtungen mit IT-Abteilung oder Sicherheitsverantwortlichem |

Die CNIL stellt ihre Empfehlung außerdem in leichter zugänglicher Form in ihrem Artikel [Passwörter, Empfehlungen, um die eigene Sicherheit im Griff zu behalten](https://www.cnil.fr/fr/mots-de-passe-recommandations-pour-maitriser-sa-securite) (auf Französisch) vor.

## Was sagt die Empfehlung der CNIL?

Die CNIL argumentiert mit **Entropie**, also der Menge an Zufall, statt mit einer festen Länge. Sie unterscheidet drei Fälle, je nach den Schutzmaßnahmen, die das Passwort umgeben. Die angegebenen Niveaus sind Mindestwerte: Je nach Risiko kann ein höheres Niveau nötig sein.

| Fall | Mindestentropie | Beispiele der CNIL |
| --- | --- | --- |
| 1. Passwort allein | 80 Bit | 12 Zeichen mit Großbuchstaben, Kleinbuchstaben, Ziffern und Sonderzeichen (aus mindestens 37); oder 14 Zeichen mit Großbuchstaben, Kleinbuchstaben und Ziffern; oder eine Passphrase aus mindestens 7 französischen Wörtern |
| 2. Passwort und Einschränkung des Kontozugriffs | 50 Bit | 8 Zeichen aus 3 von 4 Kategorien; oder 5 französische Wörter; oder 16 Ziffern, mit Verzögerung, Begrenzung der Versuche, Captcha oder Sperre nach höchstens 10 Fehlversuchen |
| 3. Entsperrcode eines Geräts im Besitz der Person | 13 Bit | Mindestens 4 Ziffern, Sperre nach höchstens 3 Fehlversuchen |

Die weiteren wichtigen Punkte des Beschlusses:

- **Kein vorgeschriebener periodischer Wechsel** für alle Benutzer; für privilegierte Konten (Administratorkonten) bleibt er nötig, mit einem risikoabhängig festgelegten Rhythmus.
- **Kopieren und Einfügen nicht verbieten** in Passwortfeldern, „um die Nutzung von Passwort-Managern zu fördern und die digitale Barrierefreiheit zu verbessern“.
- **Niemals Speicherung im Klartext**: Ein zur Prüfung aufbewahrtes Passwort muss mit einer spezialisierten, nicht umkehrbaren und sicheren kryptografischen Funktion umgewandelt werden.
- **Kein Versand im Klartext** per E-Mail; nur temporäre oder einmal verwendbare Passwörter sollten übermittelt werden.
- **Angemessene Höchstlänge**: mindestens 50 Zeichen für die Fälle 1 und 2, zum Beispiel einige Hundert.
- **Bei Kompromittierung** die Betroffenen unverzüglich informieren und ihnen ermöglichen, ihr Passwort sofort zu ändern, mit der Empfehlung, auch das Passwort anderer Dienste zu ändern, bei denen sie es wiederverwendet haben.
- **Sensibilisierung**: Schulungen können sinnvollerweise die Nutzung von Passwort-Managern fördern, mit einem starken Master-Passwort, dessen Komplexität über die Mindestwerte der Empfehlung hinausgeht, und einer regelmäßigen Sicherung der Datenbank.

Der Beschluss stellt außerdem klar, dass bestimmte Verarbeitungen, darunter die Bereitstellung eines Passwort-Managers oder eines E-Mail-Dienstes, strengere Maßnahmen als diese Mindestwerte erfordern, zum Beispiel Multi-Faktor-Authentifizierung.

## Was sagt der Leitfaden der ANSSI zur Authentifizierung?

Der Leitfaden ANSSI-PG-078 behandelt die gesamte Authentifizierung, nicht nur Passwörter. Seine erste Empfehlung (R1) lautet, **Multi-Faktor-Authentifizierung zu bevorzugen**. Für die Passwörter selbst schlägt er Mindestlängen je nach Schutzbedarf vor, für einen Zeichenvorrat von etwa 90 Zeichen:

| Schutzbedarf | Mindestlänge | Entspricht in Bit |
| --- | --- | --- |
| Niedrig bis mittel | 9 bis 11 Zeichen | 65 |
| Mittel bis hoch | 12 bis 14 Zeichen | 85 |
| Hoch bis sehr hoch | 15 Zeichen oder mehr | 100 |

Für Passwörter, die man sich nicht merken muss, empfiehlt der Leitfaden eine „sehr große Länge (zum Beispiel mehr als 20 Zeichen)“. Bei hohem bis sehr hohem Schutzbedarf empfiehlt er Multi-Faktor-Authentifizierung.

Die im Alltag nützlichsten Empfehlungen:

- **R8**: SMS nicht als Weg zum Empfang eines Authentifizierungsfaktors verwenden.
- **R22**: keine Höchstlänge vorschreiben, um Passphrasen zu ermöglichen.
- **R24 und R25**: standardmäßig kein Ablaufdatum für nicht sensible Konten, wenn die Passwörter stark sind; ein Ablaufdatum für privilegierte Konten, zum Beispiel zwischen 1 und 3 Jahren.
- **R26**: bei vermuteter oder nachgewiesener Kompromittierung alle betroffenen Passwörter sofort erneuern, „in der Größenordnung eines Tages“.
- **R29**: Passwörter mit einer speicherintensiven („memory-hard“) Ableitungsfunktion wie scrypt oder Argon2 speichern (andernfalls PBKDF2).
- **R31**: Die Verantwortlichen des Informationssystems sollen den Benutzern einen Passwort-Tresor bereitstellen und sie darin schulen.
- **R32 bis R37**, für Benutzer: starke Passwörter, ein anderes Passwort für jeden Dienst, Nutzung eines Passwort-Tresors, kein Passwort unter der Tastatur notiert oder per E-Mail verschickt, verstärkter Schutz des E-Mail-Kontos, keine persönlichen Informationen im Passwort.

Der Leitfaden erinnert auch an die Grenzen eines Passwort-Tresors: Er verhindert kein Phishing und bleibt anfällig für Schadsoftware auf dem Rechner. Außerdem warnt er vor passwortgeschützten Office-Dateien, die als Ersatz „zu unterlassen“ sind.

## Was sagt der Leitfaden zur IT-Grundhygiene?

Der Leitfaden zur IT-Grundhygiene der ANSSI widmet vier seiner 42 Maßnahmen der Authentifizierung:

- **Maßnahme 10**: Regeln für die Wahl und Dimensionierung von Passwörtern festlegen und überprüfen, insbesondere mit Sensibilisierung für die Wiederverwendung zwischen privaten und beruflichen E-Mail-Konten.
- **Maßnahme 11**: gespeicherte Passwörter schützen, „an erster Stelle“ durch die Nutzung eines digitalen Tresors und durch Verschlüsselung; das Passwort des Tresors muss stark sein und im Gedächtnis behalten werden.
- **Maßnahme 12**: die Standard-Zugangsdaten von Geräten und Diensten ändern.
- **Maßnahme 13**: wo möglich eine starke Zwei-Faktor-Authentifizierung bevorzugen.

Dieser Leitfaden stammt aus dem Jahr 2017. Zu Längen und Ablauf sind der Leitfaden zur Authentifizierung von 2021 und die Empfehlung der CNIL von 2022 neuer und ausführlicher.

## Was bedeutet das für Sie?

Beide Institutionen stimmen in fünf Punkten überein, die jede und jeder anwenden kann:

1. **Ein anderes Passwort für jeden Dienst.**
2. **Lange und zufällige Passwörter** oder Passphrasen aus mehreren zufällig gezogenen Wörtern (siehe [Passphrase oder Passwort](/de/ratgeber/passphrase-oder-passwort/)).
3. **Ein Passwort-Manager**, der sie sich merkt, geschützt durch ein starkes Master-Passwort (siehe [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/)).
4. **Zwei-Faktor-Authentifizierung** für wichtige Konten, beginnend mit dem E-Mail-Konto, und möglichst ohne SMS.
5. **Ein sofortiger Wechsel bei Kompromittierung** statt eines systematischen periodischen Wechsels.

## Wie steht Hirzla zu diesen Empfehlungen?

Hirzla wurde nach den Empfehlungen der ANSSI entwickelt. Es ist bisher weder zertifiziert noch qualifiziert. Ein Dossier für eine CSPN-Evaluierung (die französische Sicherheitsbewertung der ANSSI) ist in Vorbereitung; eine Evaluierung liegt nicht vor.

Die Empfehlung der CNIL richtet sich an Stellen, die Passwörter **prüfen**, um ihre Benutzer zu authentifizieren. Ein Passwort-Manager „erfüllt“ sie nicht als solcher: Er hilft seinen Benutzern und den Organisationen, die ihn einsetzen, die darin beschriebenen bewährten Verfahren zu befolgen. So sieht das konkret aus:

| Empfehlung | Was Hirzla tut |
| --- | --- |
| Ein anderes Passwort pro Dienst (ANSSI R33, R34) | Integrierter Generator: Zeichen, Passphrasen aus französischen Wörtern, PIN, Vorlagen; Entropieanzeige gegenüber klassischer und gegenüber Quantensuche |
| Passwort-Tresor (ANSSI R31, R34; Grundhygiene, Maßnahme 11) | Verschlüsselter Tresor, Geheimnisse versiegelt, bis sie angefordert werden, Zwischenablage nach dem Kopieren geleert, automatische Sperre |
| Speicherintensive Funktion zur Ableitung des Passworts (ANSSI R29) | Argon2id, mindestens 64 MiB, pro Rechner kalibriert, für das Master-Passwort |
| Starkes Master-Passwort (CNIL, Sensibilisierung) | Mindestens 12 Zeichen beim Anlegen verlangt; das ist eine Untergrenze, keine Garantie für 80 Bit: Eine zufällige Passphrase ist besser |
| Sicherung der Datenbank (CNIL) | Wiederherstellungskit mit Anteilen und verschlüsselter Export eines Schließfachs; die Sicherung der Tresordatei bleibt im Self-Modus Ihre Sache |
| Passwörter nicht notieren oder verschicken (ANSSI R35) | Ende-zu-Ende-verschlüsseltes Teilen pro Schließfach, mit einem selbst gehosteten Server; kein Versand im Klartext |
| Erneuerung bei Kompromittierung (ANSSI R26, CNIL) | Versionsverlauf; im Team Schlüsselrotation beim Entfernen eines Mitglieds oder Geräts und Audit-Protokoll ohne Geheimniswerte |
| Multi-Faktor-Authentifizierung für Konten (ANSSI R1) | TOTP-Codes der Websites im Kern berechnet; Passkeys im Browser, Einstellung standardmäßig deaktiviert |

Der Vollständigkeit halber die Grenzen:

- Hirzla kann weder telefonisches Phishing noch auf dem Rechner installierte Schadsoftware verhindern, wie die ANSSI für jeden Passwort-Tresor betont. Die Erweiterung begrenzt das Risiko, indem sie nur auf der exakt gespeicherten Adresse ausfüllt.
- Das Öffnen des Tresors in der Anwendung ist nicht mehrfaktorig: Ein FIDO2-Sicherheitsschlüssel, Windows Hello oder Touch ID sind alternative Öffnungsmethoden, und das Master-Passwort bleibt allein immer gültig. Seine Stärke ist daher entscheidend.
- TOTP-Codes im selben Tresor wie die Passwörter aufzubewahren, ist ein umstrittener Kompromiss (siehe [TOTP-Codes und Passkeys](/de/ratgeber/totp-und-passkeys/)).

Die technischen Einzelheiten sind im [Kryptografie-Dossier von Hirzla](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) (auf Französisch) veröffentlicht, und die Seite [Sicherheit](/de/sicherheit/) stellt die Architektur vor. Zum Übergang auf Post-Quanten-Kryptografie hat die ANSSI eine eigene Stellungnahme veröffentlicht, die unser Ratgeber [Quantencomputer und Passwörter](/de/ratgeber/quantencomputer-und-passwoerter/) zusammenfasst.
