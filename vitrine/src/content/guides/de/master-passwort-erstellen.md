---
title: "Ein sicheres Master-Passwort erstellen"
h1: "Wie erstellt man ein sicheres Master-Passwort?"
description: "Länge, zufällige Passphrase, Entropie, Argon2id, Wiederherstellungskit: So wählen Sie das Master-Passwort Ihres Passwort-Managers."
answer: "Ein gutes Master-Passwort ist lang, zufällig gewählt, nirgendwo sonst verwendet und merkbar: Eine Passphrase aus 6 bis 7 Wörtern, gezogen aus einer Liste mit 2.048 Wörtern, ergibt 66 bis 77 Bit Entropie. Ergänzen Sie es durch ein Wiederherstellungskit, denn niemand kann es zurücksetzen."
datePublished: 2026-12-12
dateModified: 2026-12-12
order: 3
translationOf: creer-un-mot-de-passe-maitre
productLinks:
  - href: "/de/passwort-generator/"
    label: "Generator für Passwörter und Passphrasen"
  - href: "/de/sicherheit/"
    label: "Argon2id und die Verschlüsselung des Hirzla-Tresors"
  - href: "/de/open-source-passwort-manager/"
    label: "Hirzla, Open-Source-Passwort-Manager"
related:
  - de/passphrase-oder-passwort
  - de/wo-passwoerter-speichern
  - de/passwort-manager-auswaehlen
sources:
  - label: "CNIL, Passwörter: Empfehlungen, um die eigene Sicherheit im Griff zu behalten (2022, auf Französisch)"
    href: "https://www.cnil.fr/fr/mots-de-passe-une-nouvelle-recommandation-pour-maitriser-sa-securite"
  - label: "ANSSI, Empfehlungen zur Multi-Faktor-Authentifizierung und zu Passwörtern (2021, auf Französisch)"
    href: "https://messervices.cyber.gouv.fr/guides/recommandations-relatives-lauthentification-multifacteur-et-aux-mots-de-passe"
  - label: "NIST SP 800-63B, Digital Identity Guidelines: Authentication"
    href: "https://pages.nist.gov/800-63-4/sp800-63b.html"
  - label: "RFC 9106, Argon2 Memory-Hard Function for Password Hashing"
    href: "https://www.rfc-editor.org/rfc/rfc9106"
  - label: "EFF, Dice-Generated Passphrases (Liste mit 7.776 Wörtern)"
    href: "https://www.eff.org/dice"
---

## Warum das Master-Passwort eine Sonderrolle hat

Das Master-Passwort ist das einzige Geheimnis, das Ihr Passwort-Manager nicht für Sie aufbewahren kann: Es schützt alle anderen. Es hat drei Besonderheiten, die die Art verändern, wie man es wählt.

- **Es schützt eine Kopie, die gestohlen werden kann.** Kopiert jemand die Datei Ihres Tresors, kann er auf seinem eigenen Rechner Passwörter ausprobieren, ohne Begrenzung der Versuche und ohne Kontosperre. Das Master-Passwort muss daher einem Offline-Angriff standhalten, nicht nur ein paar Versuchen auf einer Anmeldeseite.
- **Sie müssen es sich merken.** Es kann nicht in dem Passwort-Manager gespeichert werden, den es öffnet.
- **Es kann nicht zurückgesetzt werden.** Bei einem Ende-zu-Ende-verschlüsselten Passwort-Manager besitzt niemand etwas, womit es sich wiederherstellen ließe. Vergessen ohne Wiederherstellungsmöglichkeit bedeutet den Verlust aller Geheimnisse.

Die CNIL, die französische Datenschutzbehörde, setzt das Mindestniveau für ein allein verwendetes Passwort ohne Begrenzung der Versuche bei etwa 80 Bit Entropie an. Das ist ein guter Richtwert für ein Master-Passwort.

## Länge und Zufall zählen, nicht die scheinbare Komplexität

Was ein Passwort schwer zu erraten macht, ist die Zahl der Möglichkeiten, aus denen es gezogen wurde, nicht sein Aussehen. `P@ssw0rd!` wirkt kompliziert, doch solche Ersetzungen probieren Angriffswerkzeuge als Erstes aus.

Diese Zahl der Möglichkeiten misst man in Bit [Entropie](/de/glossar/#entropie): Ein Passwort mit *n* Bit wurde aus 2*ⁿ* Möglichkeiten gezogen, und jedes zusätzliche Bit verdoppelt die Arbeit des Angreifers. Diese Rechnung gilt nur für eine **zufällige** Auswahl (Würfel, Generator). Ein selbst ausgedachtes Passwort folgt vorhersehbaren menschlichen Gewohnheiten und ist viel weniger wert, als seine Länge vermuten lässt.

Das NIST ist in SP 800-63B für Websites zum selben Schluss gekommen: Es verlangt, lange Passwörter (mindestens 64 Zeichen) zu akzeptieren und keine Zusammensetzungsregeln mehr vorzuschreiben („mindestens ein Großbuchstabe, eine Ziffer …“).

## Die Passphrase: der beste Kompromiss

Für ein Geheimnis, das man sich merken muss, ist eine [Passphrase](/de/glossar/#phrase-de-passe) aus zufällig gezogenen Wörtern die praktischste Lösung. Jedes Wort bringt eine feste Zahl von Bits, die von der Größe der Liste abhängt:

| Liste | Bit pro Wort | 5 Wörter | 6 Wörter | 7 Wörter | 8 Wörter |
| --- | --- | --- | --- | --- | --- |
| 2.048 Wörter (französische BIP-39-Liste) | 11 | 55 Bit | 66 Bit | 77 Bit | 88 Bit |
| 7.776 Wörter (EFF-Liste, auf Englisch) | 12,9 | 64,6 Bit | 77,5 Bit | 90,5 Bit | 103,4 Bit |

Eine Phrase wie `marbre ruche tunnel girafe ozone cumuler` (Beispiel aus der französischen Liste, nicht wiederverwenden) prägt sich in wenigen Tagen ein und lässt sich ohne Zögern tippen. Mit einer Liste von 2.048 Wörtern ergeben 7 Wörter 77 Bit, nahe am Richtwert der CNIL von 80 Bit, die übrigens die Passphrase aus mindestens 7 Wörtern als Option nennt. 8 Wörter liegen darüber.

Zwei Bedingungen sind unverzichtbar:

1. **Die Wörter müssen zufällig gezogen werden**, mit einem Generator oder mit Würfeln. Ein Satz, den Sie selbst bilden („die Katze meiner Großmutter schläft“), ist ein Zitat, keine Ziehung, und seine Entropie ist sehr viel geringer.
2. **Bessern Sie das Ergebnis nicht nach**, um es schöner zu machen. Wörter auszusortieren, die Ihnen nicht gefallen, verkleinert die Liste und damit die Entropie.

Der [Passwort-Generator](/de/passwort-generator/) zieht Passphrasen aus der französischen Liste mit 2.048 Wörtern, ohne Akzente. Einen ausführlichen Vergleich von Passphrasen und zufälligen Passwörtern finden Sie unter [Passphrase oder Passwort: Was wählen?](/de/ratgeber/passphrase-oder-passwort/).

## Und ein zufälliges Passwort aus Zeichen?

Ein Passwort aus zufällig gezogenen Zeichen ist ebenso stark, aber schwerer zu merken. Mit den 94 druckbaren ASCII-Zeichen bringt jedes Zeichen 6,55 Bit: 12 Zeichen ergeben 78,7 Bit, 16 Zeichen 104,9 Bit. Das ist eine gute Wahl für die Passwörter, die sich der Passwort-Manager für Sie merkt, weniger für das eine, das Sie jeden Tag aus dem Gedächtnis tippen müssen, manchmal auf einer anderen Tastatur.

## Was Argon2id bringt

Argon2id macht ein schwaches Passwort nicht stark; es macht jeden Versuch teurer. Es ist eine in RFC 9106 beschriebene Funktion zur Schlüsselableitung, die das Master-Passwort in einen Verschlüsselungsschlüssel umwandelt und dabei absichtlich viel Speicher und Zeit verbraucht. Ein Angreifer, der gegen einen einfachen Hash Milliarden Passwörter pro Sekunde testet, schafft gegen ein gut eingestelltes Argon2id nur noch einen kleinen Bruchteil davon, und der Speicherbedarf schmälert den Nutzen von Grafikkarten und Spezialchips.

Die Größenordnung bestimmt weiterhin die Entropie. Die folgende Tabelle zeigt die durchschnittliche Zeit, um eine Passphrase zu finden (die Hälfte der Möglichkeiten), unter zwei Annahmen zur Angriffsgeschwindigkeit, die zur Veranschaulichung gewählt und nicht gemessen wurden:

| Phrase (Liste mit 2.048 Wörtern) | Entropie | Bei 10.000 Versuchen pro Sekunde | Bei 1 Million Versuchen pro Sekunde |
| --- | --- | --- | --- |
| 4 Wörter | 44 Bit | etwa 28 Jahre | etwa 3 Monate |
| 5 Wörter | 55 Bit | etwa 57.000 Jahre | etwa 570 Jahre |
| 6 Wörter | 66 Bit | etwa 117 Millionen Jahre | etwa 1,2 Millionen Jahre |
| 7 Wörter | 77 Bit | etwa 240 Milliarden Jahre | etwa 2,4 Milliarden Jahre |

Jedes zusätzliche Wort multipliziert die Zeit mit 2.048. Argon2id wirkt auf die Geschwindigkeit der Versuche, die Länge auf deren Anzahl. Beides wirkt zusammen, doch nur die Länge liegt in Ihrer Hand.

## Niemals wiederverwenden

Ihr Master-Passwort darf nirgendwo sonst verwendet werden, auch nicht in abgewandelter Form. Wurde es schon einmal auf einer Website benutzt, steht es vielleicht in einem Leak, und Listen geleakter Passwörter probiert ein Angreifer als Erstes aus. Schicken Sie es niemandem, tippen Sie es nicht auf einem Rechner ein, der Ihnen nicht gehört, und notieren Sie es nicht in einer Datei.

Es muss nicht regelmäßig geändert werden: Die CNIL und das NIST haben den periodischen Wechsel für gewöhnliche Konten aufgegeben. Ändern Sie es, wenn Sie glauben, dass es gesehen oder auf einem zweifelhaften Rechner eingegeben wurde.

## Für das Vergessen vorsorgen: das Wiederherstellungskit

Ein starkes, nicht zurücksetzbares Master-Passwort erfordert einen Notausgang, der vorbereitet ist, bevor man ihn braucht. Zwei Lösungen:

- **Ein [Wiederherstellungskit](/de/glossar/#kit-de-recouvrement) mit Anteilen**, falls Ihr Passwort-Manager es anbietet: ein Notfallschlüssel, aufgeteilt in Anteile, die Vertrauenspersonen erhalten und von denen eine festgelegte Anzahl genügt, um den Tresor wieder zu öffnen.
- **Eine Papierkopie** des Master-Passworts, an einem sicheren Ort aufbewahrt, fern von Ihren Geräten.

Tippen Sie Ihre neue Passphrase in den ersten Wochen jeden Tag ein, statt eine Abkürzung zu nutzen: So prägt sie sich ein.

## Windows Hello, Touch ID, FIDO2-Schlüssel: Komfort, kein Ersatz

Das Entsperren per Fingerabdruck, Gesicht oder Sicherheitsschlüssel erspart das erneute Eintippen des Master-Passworts, ersetzt es aber nicht. In den meisten Passwort-Managern bleibt das Master-Passwort gültig, und es ist dieses Passwort, das eine gestohlene Kopie der Datei schützt. Es muss daher genauso stark bleiben, auch wenn Sie es seltener eintippen. Das Risiko häufigen Entsperrens per Fingerabdruck besteht gerade darin, das Master-Passwort zu vergessen: Dann zeigt sich der Wert des Wiederherstellungskits.

## Was Hirzla tut

Hirzla wendet diese Grundsätze an, mit einigen Entscheidungen, die Sie kennen sollten.

- **Mindestlänge.** Die Anwendung verlangt ein Master-Passwort von mindestens 12 Zeichen. Das ist eine Untergrenze, kein Ziel: Streben Sie eine Passphrase aus 7 oder mehr Wörtern an.
- **Argon2id.** Das Master-Passwort wird mit Argon2id abgeleitet, mit mindestens 64 MiB Speicher und 3 Durchläufen; die Parameter werden beim Anlegen des Tresors auf Ihren Rechner kalibriert, was einige Sekunden dauert.
- **Generator.** Der integrierte Generator, dessen Zufallswerte aus dem Kern stammen, bietet einen Passphrase-Modus mit der französischen Liste von 2.048 Wörtern (11 Bit pro Wort) und zeigt die erreichte Entropie an.
- **Wiederherstellung.** Das Wiederherstellungskit teilt einen Notfallschlüssel in 2 bis 16 Anteile auf, mit einer Schwelle Ihrer Wahl. Ohne Master-Passwort und ohne Kit ist der Tresor endgültig unlesbar.
- **Entsperren per Hardware.** Ein FIDO2-Schlüssel mit der Erweiterung `hmac-secret`, Windows Hello oder Touch ID können den Tresor öffnen; das Master-Passwort bleibt immer gültig. Windows Hello und Touch ID sind standardmäßig deaktiviert, weil sie auf klassischer Kryptografie beruhen, die ein künftiger Quantencomputer angreifen könnte; vor dem Aktivieren erscheint eine Warnung.

Die Dokumentation beschreibt [das Erstellen des Wiederherstellungskits](https://docs.hirzla.fr/de/utiliser/recouvrement/) und [das Entsperren mit Windows Hello, Touch ID oder einem FIDO2-Schlüssel](https://docs.hirzla.fr/de/utiliser/deverrouillage/). Die Seite [Sicherheit von Hirzla](/de/sicherheit/) erläutert Ableitung und Verschlüsselung des Tresors.

## Zusammengefasst

- Ziehen Sie eine Passphrase per Zufall: 7 oder mehr Wörter aus einer Liste mit 2.048 Wörtern, 6 oder mehr aus einer Liste mit 7.776 Wörtern.
- Bilden Sie sie nicht selbst, bessern Sie das Ergebnis nicht nach, verwenden Sie sie nirgendwo sonst.
- Argon2id bremst die Versuche; die Länge bleibt Ihr eigentlicher Schutz.
- Bereiten Sie ein Wiederherstellungskit oder eine separat aufbewahrte Papierkopie vor.
- Entsperren per Fingerabdruck oder Schlüssel ist Komfort; behalten Sie das Master-Passwort im Gedächtnis.
