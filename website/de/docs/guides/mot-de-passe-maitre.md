---
title: Ein Master-Passwort wählen
description: "Ein starkes Master-Passwort für Ihren Passwort-Manager wählen: zufällige Passphrase, Generator, Argon2id, Wiederherstellungskit."
---

# Ein Master-Passwort wählen

Das Master-Passwort ist der Schlüssel zu Ihrem Hirzla-Tresor. Die beste Wahl ist eine
**Passphrase aus mindestens sechs zufällig** von einem Generator **gezogenen Wörtern**, die Sie
auswendig lernen, nirgendwo sonst verwenden und durch ein **Wiederherstellungskit** absichern,
falls Sie sie vergessen. Diese Seite erklärt, warum, und wie Sie das mit Hirzla umsetzen.

## Warum es so wichtig ist { #pourquoi-il-compte-autant }

Ihr Tresor ist eine verschlüsselte Datei auf Ihrem Rechner. Wer eine Kopie davon erlangt
(Diebstahl des Computers, schlecht verwahrte Sicherung, Schadsoftware), kann an dieser Kopie so
viele Passwörter ausprobieren, wie er will, ohne über Hirzla zu gehen.

Hirzla verlangsamt jeden Versuch, kann aber ein leicht zu erratendes Passwort nicht ausgleichen:

- **Argon2id.** Das Master-Passwort durchläuft Argon2id, eine absichtlich langsame und
  speicherhungrige Funktion. Beim Anlegen des Tresors kalibriert Hirzla sie auf Ihren Rechner,
  sodass eine Ableitung etwa eine Sekunde dauert, mit bis zu 1 GiB Speicher (mindestens 64 MiB).
  Ein Angreifer zahlt diesen Preis bei jedem Versuch.
- **Wartezeit nach Fehlversuchen.** Nach drei Fehlversuchen erzwingt der Kern eine wachsende
  Wartezeit, bis zu 300 Sekunden. Dieser Schutz gilt nur für Versuche über Hirzla, nicht für eine
  gestohlene Kopie der Datei.

!!! warning "Einschränkung"
    Ohne [an den Rechner gebundenen Tresor](../utiliser/deverrouillage.md) ist eine Kopie der
    Tresordatei nur durch Argon2id und die Stärke Ihres Master-Passworts geschützt. Der an den
    Rechner gebundene Tresor, der das Passwort mit dem Chip des Computers kombiniert, existiert
    heute nur unter macOS und über die Kommandozeile (`hirzla methods bind`).

## Die richtigen Gewohnheiten { #les-bons-reflexes }

1. **Lassen Sie es zufällig erzeugen.** Ein selbst ausgedachtes Passwort folgt Gewohnheiten
   (Vorname, Datum, Zitat, Ersetzen von Buchstaben durch Ziffern), die Angriffswerkzeuge kennen.
   Der Zufall eines Generators hat keine.
2. **Bevorzugen Sie eine Passphrase.** Mehrere gebräuchliche, getrennte Wörter lassen sich
   besser merken und tippen als eine gleich starke Folge von Sonderzeichen.
3. **Setzen Sie auf Länge.** Jedes zusätzliche Wort vervielfacht den Aufwand des Angreifers.
   Hirzla verlangt mindestens 12 Zeichen; eine Passphrase aus sechs Wörtern liegt weit darüber.
4. **Verwenden Sie es niemals wieder.** Das Master-Passwort dient nur Hirzla: weder Ihrer
   Sitzung noch Ihrem E-Mail-Konto noch einem früheren Passwort-Manager.
5. **Speichern Sie es nicht auf einem Computer.** Nicht in einer Datei, nicht in einem anderen
   Passwort-Manager, nicht in einer Notiz auf dem Smartphone.
6. **Sorgen Sie für den Fall des Vergessens vor** – mit einem Wiederherstellungskit (siehe
   unten), nicht mit einem Zettel unter der Tastatur.

## Eine Passphrase mit Hirzla generieren { #generer-une-phrase-de-passe-avec-hirzla }

Der Generator von Hirzla hat einen Modus **Phrase de passe** (*Passphrase*), der Wörter aus einer
in die Software eingebetteten französischen Liste mit 2 048 Wörtern zieht. Jedes gleichverteilt
aus 2 048 gezogene Wort bringt 11 Bit Entropie; die Anzeige des Generators gibt die Summe an,
gemessen an einer klassischen und an einer Quantensuche.

### Vor dem Anlegen des Tresors: die Kommandozeile { #avant-de-creer-le-coffre-la-ligne-de-commande }

Der Generator funktioniert ohne Tresor. In einem Terminal:

```sh
hirzla gen --mode phrase 7 --stdout
```

- `7` ist die Anzahl der Wörter (standardmäßig 6, von 3 bis 32);
- `--separateur C` ändert das Trennzeichen (standardmäßig Bindestrich);
- `--chiffres N` fügt eine Zahl mit N Ziffern hinzu (0 bis 4);
- `--majuscule` schreibt jedes Wort mit großem Anfangsbuchstaben.

Die Entropie wird auf die Standardfehlerausgabe geschrieben. Ohne `--stdout` landet die
Passphrase in der Zwischenablage, die nach der eingestellten Frist geleert wird.

### Um das Master-Passwort zu ändern: die Anwendung { #pour-changer-de-mot-de-passe-maitre-lapplication }

1. Entsperren Sie Ihren Tresor und öffnen Sie dann **Générateur** (*Generator*) in der linken
   Leiste (++ctrl+g++).
2. Wählen Sie den Modus **Phrase de passe**.
3. Stellen Sie **Nombre de mots (3 à 32)** (*Anzahl der Wörter (3 bis 32)*), **Séparateur**
   (*Trennzeichen*), **Chiffres ajoutés (0 à 4)** (*Hinzugefügte Ziffern (0 bis 4)*) und bei
   Bedarf **Majuscule au début de chaque mot** (*Großbuchstabe am Anfang jedes Worts*) ein.
4. Klicken Sie so lange auf **Générer** (*Generieren*), bis Sie eine Passphrase erhalten, die Sie
   sich zu merken zutrauen. Ändern Sie sie nicht von Hand: Sie würden ihr Zufall nehmen.
5. Gehen Sie zu Réglages › Sécurité › Mot de passe maître (*Einstellungen › Sicherheit ›
   Master-Passwort*), geben Sie das **Mot de passe actuel** (*Aktuelles Passwort*), die neue
   Passphrase und ihre **Confirmation** (*Bestätigung*) ein und klicken Sie dann auf
   **Changer le mot de passe** (*Passwort ändern*).

![Generator von Hirzla im Passphrase-Modus, mit der Entropieanzeige](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generator von Hirzla im Passphrase-Modus, mit der Entropieanzeige](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Das Ändern des Master-Passworts verschlüsselt Ihre Geheimnisse nicht neu: Der Kern versiegelt den
Schlüssel des Tresors unter dem neuen Passwort erneut, und das alte entsperrt den Tresor nicht
mehr.

## Es sich merken { #le-retenir }

- Tippen Sie es in der ersten Woche mehrmals täglich ein: Sperren Sie den Tresor (++ctrl+l++) und
  entsperren Sie ihn wieder.
- Stellen Sie sich eine Szene vor, die die Wörter in ihrer Reihenfolge verbindet.
- Bewahren Sie vorübergehend eine Papierkopie an einem sicheren Ort auf und vernichten Sie sie,
  sobald Sie es können und das Wiederherstellungskit erstellt ist.

## Für das Vergessen vorsorgen: das Wiederherstellungskit { #prevoir-loubli-le-kit-de-recouvrement }

Niemand kann Ihr Master-Passwort zurücksetzen: Es ist nirgends gespeichert, und der Self-Modus hat
keinen Server. Das **Wiederherstellungskit** ist der einzige Ausweg.

Das Kit teilt einen Notfallschlüssel in mehrere Anteile auf (Dateien `.hirzla-part`); eine
Mindestanzahl davon entsperrt den Tresor und erzwingt ein neues Master-Passwort. Beim Anlegen des
Tresors schlägt Hirzla 3 Anteile vor, von denen 2 genügen; unter Réglages › Sécurité › Kit de
recouvrement (*Einstellungen › Sicherheit › Wiederherstellungskit*) wählen Sie 2 bis 16 Anteile.

Übergeben Sie jeden Anteil einer anderen Person oder bewahren Sie ihn an einem anderen Ort auf
(USB-Stick, Papiertresor), und löschen Sie dann die Dateien aus dem Ordner, in den Hirzla sie
geschrieben hat. Einzelheiten:
[Wiederherstellungskit und Master-Passwort](../utiliser/recouvrement.md).

## Und Windows Hello, Touch ID, ein FIDO2-Schlüssel? { #et-windows-hello-touch-id-une-cle-fido2 }

Diese Methoden entsperren den Tresor im Alltag schneller, **ersetzen** das Master-Passwort aber
**nicht**: Es bleibt immer gültig und ist der Schutz einer Kopie der Datei. Windows Hello und
Touch ID beruhen auf klassischen Algorithmen und sind standardmäßig deaktiviert. Siehe
[Sperren und entsperren](../utiliser/deverrouillage.md).

## Siehe auch { #voir-aussi }

- [Post-Quanten-Kryptografie](../securite/cryptographie.md), für die Einzelheiten zu Argon2id
- [Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md)
