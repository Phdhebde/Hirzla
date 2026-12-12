---
title: "Passphrase oder Passwort: Was ist sicherer?"
h1: "Passphrase oder Passwort: Was sollten Sie wählen?"
description: "Passphrase oder zufälliges Passwort: Entropie einfach erklärt, Eingabe auf einer fremden Tastatur und welches Format für welchen Zweck."
answer: "Bei gleicher Entropie sind eine Passphrase und ein zufälliges Passwort gleich widerstandsfähig; der Unterschied liegt in der Nutzung. Wählen Sie eine Passphrase für das, was Sie sich merken oder selbst eintippen müssen, und ein zufälliges Passwort aus Zeichen für das, was Ihr Passwort-Manager sich merkt und für Sie ausfüllt."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 4
translationOf: phrase-de-passe-ou-mot-de-passe
productLinks:
  - href: "/de/passwort-generator/"
    label: "Generator für Passwörter und Passphrasen"
  - href: "/de/open-source-passwort-manager/"
    label: "Hirzla, Open-Source-Passwort-Manager"
  - href: "/de/post-quanten/"
    label: "Hirzla und die Bedrohung durch Quantencomputer"
related:
  - de/master-passwort-erstellen
  - de/passwort-manager-auswaehlen
  - de/quantencomputer-und-passwoerter
sources:
  - label: "CNIL, Passwörter: Empfehlungen, um die eigene Sicherheit im Griff zu behalten (2022, auf Französisch)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "Französische BIP-39-Liste (2.048 Wörter)"
    href: "https://github.com/bitcoin/bips/blob/master/bip-0039/french.txt"
  - label: "EFF, Dice-Generated Passphrases (Liste mit 7.776 Wörtern)"
    href: "https://www.eff.org/dice"
  - label: "Hirzla, ADR 0068: Passwort-Generator, Modi, Regeln, Entropie, Profile (auf Französisch)"
    href: "https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md"
---

## Der Unterschied in einem Satz

Ein Passwort ist eine Folge von Zeichen, eine Passphrase eine Folge von Wörtern. Beide können zufällig gezogen werden, und es ist der Zufall der Ziehung, gemessen in Bit Entropie, der ihre Stärke ausmacht, nicht ihre Form.

| | Zufälliges Passwort | Zufällige Passphrase |
| --- | --- | --- |
| Beispiel | `q7#Vt2!mRz9kLp4w` | `marbre ruche tunnel girafe ozone cumuler` |
| Gezogene Einheit | Ein Zeichen | Ein Wort |
| Bit pro Einheit | 6,55 (94 druckbare ASCII-Zeichen) | 11 (Liste mit 2.048 Wörtern) |
| Länge für etwa 80 Bit | 13 Zeichen | 8 Wörter (88 Bit); 7 Wörter ergeben 77 Bit |
| Merkbar | Schwer | Leicht |
| Eintippen, diktieren | Langsam, mit Fehlern | Schnell, eindeutig |
| Von allen Websites akzeptiert | Meistens | Nicht immer (Höchstlänge, Leerzeichen) |

Die obigen Beispiele wurden veröffentlicht: Verwenden Sie sie nicht. Die Beispiel-Passphrase stammt aus der französischen Wortliste, die Hirzla verwendet.

## Entropie, einfach erklärt

Die Entropie misst die Zahl der Möglichkeiten, aus denen ein Geheimnis gezogen wurde. Ein Geheimnis mit *n* Bit ist eine Ziehung aus 2*ⁿ* Möglichkeiten; jedes zusätzliche Bit verdoppelt die Zahl der Versuche, die nötig sind, um es zu finden.

Die Rechnung ist eine Multiplikation: Bei einer gleichverteilten Ziehung ist die Entropie die Länge multipliziert mit dem Logarithmus zur Basis 2 der Größe der Menge, aus der jede Einheit gezogen wird.

- Ein Zeichen aus 94: log₂(94) ≈ 6,55 Bit. 16 Zeichen: 104,9 Bit.
- Ein Zeichen aus 62 (Buchstaben und Ziffern): 5,95 Bit. 14 Zeichen: 83,4 Bit.
- Ein Wort aus 2.048: log₂(2.048) = genau 11 Bit. 6 Wörter: 66 Bit.
- Ein Wort aus 7.776: log₂(7.776) ≈ 12,9 Bit. 6 Wörter: 77,5 Bit.
- Eine Ziffer: log₂(10) ≈ 3,32 Bit. Eine 6-stellige PIN: 19,9 Bit.

Diese Rechnung setzt voraus, dass **jede Einheit zufällig gezogen wird**. Sie gilt nicht für ein Passwort oder einen Satz, den Sie sich selbst ausdenken: Ein Angreifer probiert nicht alle Kombinationen aus, sondern zuerst Wörterbuchwörter, Daten, klassische Ersetzungen und bereits geleakte Passwörter. Die CNIL, die französische Datenschutzbehörde, die ebenfalls in Entropie rechnet, setzt etwa 80 Bit als Mindestniveau für ein allein verwendetes Passwort an.

## Wann eine Passphrase vorzuziehen ist

Die Passphrase ist die richtige Wahl für jedes Geheimnis, das ein Mensch sich merken, eintippen oder diktieren muss.

- **Das Master-Passwort** Ihres Passwort-Managers, das Sie jeden Tag aus dem Gedächtnis eintippen. Siehe [Ein sicheres Master-Passwort erstellen](/de/ratgeber/master-passwort-erstellen/).
- **Die Anmeldung an Ihrem Rechner**, die der Passwort-Manager nicht ausfüllen kann.
- **Ein Geheimnis, das mündlich weitergegeben wird**, etwa das Passwort einer verschlüsselten Datei, die Sie einem Kollegen übergeben: Wörter lassen sich diktieren, ohne „Ist das eine Null oder ein O?“.
- **Eine Konsole ohne Kopieren und Einfügen**: BIOS, Konsole einer virtuellen Maschine, Notfall-Fernzugang.

## Wann ein Passwort aus Zeichen vorzuziehen ist

Das zufällige Passwort aus Zeichen ist die richtige Wahl für alles, was Ihr Passwort-Manager sich merkt und für Sie ausfüllt. Sie lesen es nie; dass es schwer zu merken ist, spielt keine Rolle, und es passt in die Längengrenzen der meisten Websites. Für ein gewöhnliches Onlinekonto reichen 20 bis 24 zufällige Zeichen völlig aus.

Manche Dienste schreiben noch Regeln vor (Höchstlänge, verbotene oder vorgeschriebene Sonderzeichen). Das NIST verlangt von Websites, keine Zusammensetzungsregeln mehr vorzuschreiben und mindestens 64 Zeichen zu akzeptieren, aber nicht alle halten sich daran: Ein guter Generator muss sich anpassen können, ohne das Ergebnis stillschweigend zu schwächen.

## Ein Geheimnis auf einer anderen Tastatur eintippen

Die Tastaturbelegung ist eine echte Falle: Ein Geheimnis, das sich auf AZERTY gut tippen lässt, kann auf QWERTY unmöglich einzugeben sein, oder umgekehrt. Das Problem tritt auf, wenn die aktive Belegung nicht zu den aufgedruckten Tasten passt: Boot- oder BIOS-Konsole, virtuelle Maschine, Fernsteuerung, Rechner im Ausland.

- **Akzente** (é, è, ç) gibt es nicht auf allen Tastaturen, und manche Websites lehnen sie ab. Eine Passphrase ohne Akzente vermeidet das Problem, ohne Verlust an Entropie, wenn die Liste entsprechend aufgebaut ist.
- **Die Buchstaben a, q, z, w und m** liegen bei AZERTY und QWERTY an unterschiedlichen Stellen. Die 21 anderen Buchstaben jeder Schreibweise (groß und klein) liegen an derselben Stelle.
- **Ziffern** erfordern bei AZERTY die Umschalttaste, bei QWERTY nicht.
- **Sonderzeichen** liegen von System zu System an unterschiedlichen Stellen.

Eine Passphrase ohne Akzente löst den ersten Punkt, nicht die folgenden: Sie enthält fast immer ein *a* oder ein *m*. Für ein Geheimnis, das sich unabhängig von der Belegung korrekt tippen lassen muss, braucht man ein Passwort, das auf die Buchstaben beschränkt ist, die ihren Platz nicht wechseln, und das zum Ausgleich länger ist.

## Der Generator von Hirzla: fünf Modi

Der Generator von Hirzla bietet fünf Modi, damit Sie für jeden Zweck die passende Form wählen können. Die Werte werden vom Kern aus dem Zufall des Systems gleichverteilt gezogen: Ein Kandidat, der gegen eine Regel verstößt, wird verworfen und vollständig neu gezogen, niemals „korrigiert“.

| Modus | Gezogene Einheiten | Grenzen | Bit pro Einheit |
| --- | --- | --- | --- |
| Zeichen | Zeichen der gewählten Familien (Kleinbuchstaben, Großbuchstaben, Ziffern, Sonderzeichen) | 8 bis 256 Zeichen | Je nach Familien |
| Passphrase | Wörter der französischen BIP-39-Liste, ohne Akzente | 3 bis 32 Wörter | 11 |
| Aussprechbar | Silben aus Konsonant und Vokal, in Dreiergruppen, getrennt durch `-` | 4 bis 128 Silben | 6,4 (85 Silben) |
| PIN | Ziffern | 4 bis 12 Ziffern | 3,32 |
| Vorlage | Eine Position pro Zeichen der Vorlage (`a`, `A`, `9`, `#`, `*`) | höchstens 256 Byte | Je nach Position |

Einige nützliche Details:

- **Passphrase.** Die Liste umfasst 2.048 Wörter mit 5 bis 8 Buchstaben, die sich nach dem Entfernen der Akzente bereits in ihren ersten vier Buchstaben unterscheiden. Trennzeichen, großer Anfangsbuchstabe und eine zufällig platzierte Zahl mit 1 bis 4 Ziffern sind einstellbar.
- **Regeln.** Die Anwendung ist auf Französisch; die Regeln heißen dort wie folgt. **Sans ambigus** (*ohne mehrdeutige Zeichen*) entfernt `0 O o 1 l I`. **Mêmes touches en AZERTY et en QWERTY** (*gleiche Tasten auf AZERTY und QWERTY*) behält nur die 21 Buchstaben jeder Schreibweise, die ihren Platz nicht wechseln, und schließt alle Ziffern und Sonderzeichen aus. **Sans répétition** (*ohne Wiederholung*), **commence par une lettre** (*beginnt mit einem Buchstaben*) und, für die PIN, **sans suite** (*ohne Zahlenfolge*) vervollständigen die Liste.
- **Exakte Entropie.** Die angezeigte Entropie wird anhand dessen berechnet, was die Regeln tatsächlich zulassen, nicht geschätzt. Sie wird gegenüber einer klassischen Suche angegeben und gegenüber einer Quantensuche (Grover-Algorithmus) halbiert.
- **Keine stillschweigende Anpassung.** Eine widersprüchliche Einstellung wird abgelehnt statt korrigiert, damit das Ergebnis nie schwächer ist als das, was der Bildschirm anzeigt.

## Die integrierten Profile

Fünf Profile füllen die Einstellungen mit einem Klick aus. Ihre Entropie ist die der tatsächlichen Ziehung, einschließlich der Regeln:

| Profil | Einstellungen | Entropie | Ziel |
| --- | --- | --- | --- |
| **Par défaut** (*Standard*) | 24 Zeichen, vier Familien (mindestens 2 aus jeder), Sonderzeichen `!#$%&*+-=?@^_`, ohne mehrdeutige Zeichen, ohne Wiederholung, Buchstabe am Anfang | 145,1 Bit | 128 Bit |
| **Longue durée** (*Langfristig*) | 40 Zeichen, vier Familien, Standard-Sonderzeichen, keine Regel | 259,6 Bit | 256 Bit |
| **Site capricieux** (*Wählerische Website*) | 16 Zeichen, vier Familien, Sonderzeichen `-_!`, ohne Wiederholung, Buchstabe am Anfang | 94,6 Bit | 80 Bit |
| **Wi-Fi** (*WLAN*) | 20 Buchstaben und Ziffern, ohne mehrdeutige Zeichen | 116,0 Bit | 80 Bit |
| **Compte de service** (*Dienstkonto*) | 32 Zeichen, vier Familien, Sonderzeichen `-_.+=^~`, ohne Wiederholung | 194,7 Bit | 128 Bit |

Das Profil „Langfristig“ zielt auf 256 Bit, damit gegenüber einer Quantensuche 128 übrig bleiben. Als Passphrase erfordert dasselbe Ziel 24 Wörter (264 Bit): Hier behält das Passwort aus Zeichen den Vorteil der Kompaktheit. Zur Quantenfrage im Allgemeinen siehe [Quantencomputer und Passwörter](/de/ratgeber/quantencomputer-und-passwoerter/).

Mit dem [Passwort-Generator der Website](/de/passwort-generator/) können Sie diese Formate ausprobieren. Für die Anwendung ist der Generator in [der Dokumentation zu den Geheimnissen](https://docs.hirzla.fr/de/utiliser/secrets/) beschrieben, die Einzelheiten der Regeln und der Entropieberechnung in ADR 0068, das unter den Quellen genannt ist.

## Warum keine längere Wortliste?

Eine längere Liste bringt mehr Bit pro Wort: 12,9 Bit für die EFF-Liste mit 7.776 Wörtern gegenüber 11 für die Liste mit 2.048 Wörtern. Für dieselbe Entropie braucht man dann ein Wort weniger. Hirzla verwendet die französische BIP-39-Liste, weil bis heute keine französische Liste mit 7.776 Wörtern eine ebenso klare Lizenz und ebenso klare Aufbauregeln hat. Mit 2.048 Wörtern fügen Sie einfach ein Wort hinzu: 7 Wörter ergeben 77 Bit, 8 Wörter 88 Bit.

## Zusammengefasst

- Die Form zählt nicht; es zählt die Entropie einer zufälligen Ziehung.
- Passphrase für das, was Sie sich merken, eintippen oder diktieren; zufällige Zeichen für das, was der Passwort-Manager ausfüllt.
- Streben Sie etwa 80 Bit für ein Geheimnis an, das allein standhalten muss: 7 bis 8 Wörter aus einer Liste mit 2.048 Wörtern, 13 oder mehr ASCII-Zeichen.
- Vermeiden Sie bei einer unbekannten Tastatur Akzente, und beschränken Sie sich für vollständige Sicherheit auf die Buchstaben, die bei AZERTY und QWERTY ihren Platz nicht wechseln.
