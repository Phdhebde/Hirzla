---
title: Passwort-Generator
description: Mit Hirzla ein starkes Passwort, eine Passphrase aus französischen Wörtern oder eine PIN erzeugen und die Entropie gegen Quantensuche ablesen.
---

# Passwort-Generator

Der Generator von Hirzla erzeugt Passwörter, Passphrasen, aussprechbare Werte, PINs oder Werte
nach einem Muster. Jeder Wert wird vom Kern gleichverteilt aus dem Zufall des Systems gezogen, und
die Anzeige gibt seine Entropie an, auch gegenüber einem Quantencomputer. Standardmäßig erzeugt
er 24 Zeichen, also mehr als 128 Bit Entropie.

Öffnen Sie ihn über **Generator** in der linken Leiste oder mit ++ctrl+g++
(++cmd+g++ unter macOS).

![Generator im Modus Caractères, Profil Par défaut: Wert, Stärke von 147 Bit und Einstellungen](/assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generator im Modus Caractères, Profil Par défaut: Wert, Stärke von 147 Bit und Einstellungen](/assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Wert erzeugen und verwenden { #generer-et-utiliser-une-valeur }

1. Wählen Sie oben einen Modus: **Zeichen**, **Passphrase**,
   **Aussprechbar**, **PIN** oder **Muster**.
2. Wählen Sie ein Profil oder passen Sie die Einstellungen an: Bei jeder Änderung wird ein neuer
   Wert erzeugt.
3. Verwenden Sie den Wert:
    - **Generieren** erzeugt einen anderen;
    - **Kopieren** kopiert ihn; die Zwischenablage wird nach der eingestellten Frist
      geleert (standardmäßig 30 Sekunden);
    - **Geheimnis damit erstellen** öffnet „Neues Geheimnis“ mit bereits ausgefülltem Passwort;
    - **10 auf einmal generieren** zeigt zehn Werte, jeden mit eigener
      Kopierschaltfläche.

Im angezeigten Wert heben sich Ziffern und Symbole farblich von den Buchstaben ab. Erzeugte Werte
werden verworfen, wenn Sie die Ansicht verlassen oder der Tresor sich sperrt.

### Aus dem Formular eines Geheimnisses { #depuis-le-formulaire-dun-secret }

In „Neues Geheimnis“ oder „Geheimnis bearbeiten“ öffnet die Schaltfläche
**Generieren** des Passwortfelds einen Schnellgenerator (seit Version 2.1.0): Wählen Sie ein Profil,
dann **Anderer Wert** oder **Verwenden**. Die Entropie des Werts
wird darunter angezeigt.

## Die fünf Modi { #les-cinq-modes }

| Modus | Einstellungen | Standard |
| --- | --- | --- |
| Zeichen | „Länge“ von 8 bis 256; Zeichenklassen **Kleinbuchstaben**, **Großbuchstaben**, **Ziffern**, **Sonderzeichen**, jede mit einer Mindestanzahl („Mindestens“); „Erlaubte Sonderzeichen“; „Ausgeschlossene Zeichen“; Regeln | 24 Zeichen, vier Zeichenklassen |
| Passphrase | „Anzahl der Wörter (3 bis 32)“; „Trennzeichen“: Bindestrich, Punkt, Unterstrich, Komma, Leerzeichen; „Hinzugefügte Ziffern (0 bis 4)“; „Jedes Wort großschreiben“ | 6 Wörter, Bindestrich, 1 Ziffer |
| Aussprechbar | „Anzahl der Silben (4 bis 128)“; „Hinzugefügte Ziffern (0 bis 4)“; „Am Anfang großschreiben“; „Verwechselbare Zeichen vermeiden“ | 12 Silben, 2 Ziffern |
| PIN | „Anzahl der Ziffern (4 bis 12)“; „Keine Ziffer direkt wiederholt“; „Aucune suite montante ou descendante“ (*Keine auf- oder absteigende Folge*; 123, 987) | 6 Ziffern |
| Muster | Eine Platzhalterfolge; „Erlaubte Sonderzeichen“; „Ausgeschlossene Zeichen“; Regeln | `Aa-9999-aaa-AA` |

Die Regeln des Modus Caractères:

- „Verwechselbare Zeichen vermeiden“ (`0 O o`, `1 l I`);
- „Mêmes touches en AZERTY et en QWERTY“ (*Gleiche Tasten auf AZERTY und QWERTY*; nur Buchstaben),
  nützlich für die Eingabe über die Tastatur an einem unbekannten Rechner;
- „Mit einem Buchstaben beginnen“;
- „Kein Zeichen direkt wiederholt“.

### Passphrase { #phrase-de-passe }

Die Wörter stammen aus einer im Kern eingebetteten französischen Liste mit 2 048 Wörtern (der
französischen BIP-39-Liste): Jedes Wort trägt 11 Bit Entropie bei. Die sechs Wörter der
Standardeinstellung ergeben 66 Bit; für mehr als 128 Bit sind 12 Wörter nötig. Die Anzeige
berücksichtigt angehängte Ziffern und Optionen.

![Generator im Modus Phrase de passe mit zehn Passphrasen auf einmal](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generator im Modus Phrase de passe mit zehn Passphrasen auf einmal](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Muster { #modele }

Jedes Zeichen des Musters legt die Art einer Position fest:

| Zeichen | Gezogen aus |
| --- | --- |
| `a` | einem Kleinbuchstaben |
| `A` | einem Großbuchstaben |
| `9` | einer Ziffer |
| `#` | einem Symbol |
| `*` | einer der vier Zeichenklassen |
| `\x` | dem Zeichen `x` selbst |

Satzzeichen und Leerzeichen bleiben unverändert. Das Muster `Aa-9999-aaa-AA` ergibt zum Beispiel
`Kp-4071-mzr-QD`.

## Die Profile { #les-profils }

Ein Profil füllt die Einstellungen des Modus Caractères aus; Sie können sie danach anpassen (das
Profil wird dann abgewählt). Der Generator öffnet sich mit „Standard“.

| Profil | Einstellungen | Ziel |
| --- | --- | --- |
| Standard | 24 Zeichen, mindestens 2 aus jeder Zeichenklasse, Symbole `!#$%&*+-=?@^_`, ohne verwechselbare Zeichen, ohne Wiederholung, beginnt mit einem Buchstaben | 128 Bit |
| Langfristig, 256 Bit | 40 Zeichen, mindestens 1 aus jeder Zeichenklasse | 256 Bit |
| Wählerische Website | 16 Zeichen, Symbole `-_!`, ohne Wiederholung, beginnt mit einem Buchstaben | 80 Bit |
| WLAN, eindeutig | 20 Zeichen, ohne Symbole, ohne verwechselbare Zeichen | 80 Bit |
| Dienstkonto | 32 Zeichen, Symbole `-_.+=^~`, ohne Wiederholung | 128 Bit |

## Entropie ablesen { #lire-lentropie }

Die Karte **Stärke** gibt die Entropie des erzeugten Werts in Bit an, nachdem die
Regeln angewendet wurden:

| Zeile | Bedeutung |
| --- | --- |
| Mögliche Ziehungen | Die Größe des Ausgangsvorrats: zum Beispiel „70 Zeichen, 24 Stellen“ |
| Gegen eine klassische Suche | Die volle Entropie |
| Face à une recherche quantique (Grover) (*Gegenüber einer Quantensuche (Grover)*) | Etwa die Hälfte |

Die Anzeige reicht von 0 bis 256 Bit. Ihre Markierung kennzeichnet das Ziel des Profils
(„Profilziel: 128 Bit“) oder, ohne Profil, „Richtwert: 128 Bit“; unterhalb dieser Markierung wechselt die Anzeige die Farbe.

Ein Quantencomputer halbiert die nutzbare Entropie eines zufällig gezogenen Geheimnisses
(Grover-Algorithmus). Deshalb zielt das Profil „Longue durée“ auf 256 Bit: In diesem Fall bleiben
128 übrig. Zur Wahl eines Master-Passworts, das Sie sich merken müssen, siehe
[Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

## In der Browsererweiterung { #dans-lextension-de-navigateur }

Das Fenster der Erweiterung hat einen eigenen, einfacheren Generator: „Länge“ von 8 bis 128
(standardmäßig 20), Kästchen „Sonderzeichen“, Schaltfläche **Generieren** sowie **Auf dieser Seite verwenden**, um das Feld für das neue Passwort auszufüllen. Er hat weder
Modi noch Profile. Siehe [Im Browser ausfüllen und speichern](navigateur.md).

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla gen                                   # 24 Zeichen, kopiert
hirzla gen 32 --sans-symboles
hirzla gen 8 --mode phrase --separateur . --majuscule
hirzla gen 8 --mode pin --sans-suite
hirzla gen --modele "Aa-9999-aaa-AA"
hirzla gen --profil longue-duree
```

Die Entropie wird auf der Standardfehlerausgabe angezeigt. Siehe
[Geheimnisse, TOTP, Verbindungen, Generator](../cli/secrets.md) und
[ADR 0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md)
(auf Französisch).
