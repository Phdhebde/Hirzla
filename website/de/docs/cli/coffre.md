---
title: Tresore, Entsperren und Wiederherstellung per Kommandozeile
description: "Passwort-Tresor mit hirzla anlegen, entsperren und sperren: mehrere Tresore, Windows Hello, Touch ID, FIDO2, Wiederherstellungskit."
---

# Tresore, Entsperren und Wiederherstellung

Diese Seite beschreibt die `hirzla`-Befehle, die einen Tresor anlegen, entsperren und sperren,
mehrere Tresore auf einem Arbeitsplatz verwalten, Hardware-Entsperrmethoden hinzufügen, ein
Wiederherstellungskit erstellen, das Master-Passwort ändern und einen Tresor löschen. Zum Ort der
CLI und zur Tresorauswahl (`--coffre`) siehe [Einstieg](index.md).

## Tresor anlegen und entsperren { #creer-et-ouvrir-un-coffre }

### `init` { #init }

Legt den Tresor an und entsperrt ihn. Das neue Master-Passwort wird zweimal abgefragt.

```text
hirzla init [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--kdf-memory` | KiB | vom Kern kalibriert | Speicher für Argon2id (65 536 bis 4 194 304 KiB). Gehört zu `--kdf-passes`. |
| `--kdf-passes` | Zahl | vom Kern kalibriert | Durchläufe von Argon2id (3 bis 64). Gehört zu `--kdf-memory`. |
| `--kdf-lanes` | Zahl | 1 | Parallelität von Argon2id (1 bis 16). Fehlt in der Hilfe der CLI. |

`init` legt den Tresor am Standardort an oder an dem mit `--vault` angegebenen. Ist der
Zieltresor bereits in der Tresorliste registriert, verweist `init` auf `hirzla coffres creer`.

```sh
hirzla init
```

`init` schreibt keine Mindestlänge für das Master-Passwort vor: Wählen Sie es sorgfältig
([Master-Passwort wählen](../guides/mot-de-passe-maitre.md)).

### `unlock` { #unlock }

Entsperrt den Tresor mit dem Master-Passwort. Startet den Kern bei Bedarf.

```text
hirzla unlock
hirzla unlock --materiel [RANG]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--materiel` | `RANG` optional | erste verwendbare Methode | Entsperrt mit Windows Hello, Touch ID oder einem FIDO2-Sicherheitsschlüssel statt mit dem Passwort. Seit 1.1.0. |

Mit `--materiel` wird die PIN des FIDO2-Schlüssels abgefragt, falls er eine verlangt; dann zeigt
die CLI die Anweisung für die Geste an („Touchez votre clé…“, *Berühren Sie Ihren Schlüssel…*).
Schlägt das fehl, entsperrt das Master-Passwort den Tresor weiterhin.

Antwort: „Coffre ouvert. Verrouillage automatique après N s d'inactivité.“ (*Tresor entsperrt.
Automatische Sperre nach N s Inaktivität.*)

```sh
hirzla unlock --materiel
```

Ein an einen anderen Arbeitsplatz gebundener Tresor (siehe
[`methods bind`](#methods-bind-et-methods-unbind)) lässt sich hier nicht allein mit dem Passwort
entsperren: Die CLI verweist auf `hirzla recovery unlock`.

### `lock`, `stop`, `status` { #lock-stop-status }

```text
hirzla lock
hirzla stop
hirzla status
```

| Befehl | Wirkung |
| --- | --- |
| `lock` | Sperrt den Tresor. Antwort: „Coffre verrouillé.“ (*Tresor gesperrt.*) |
| `stop` | Sperrt den Tresor und hält den Kern an. |
| `status` | Zeigt den Zieltresor (Alias und Pfad, falls registriert), die Version des Kerns, den Zustand, die automatische Sperre, das Leeren der Zwischenablage und die Speicherschutzmaßnahmen an (Speicher gesperrt, Speicherabbilder untersagt, Tracing untersagt). |

Diese drei Befehle nehmen keine Option und antworten ohne Fehler, wenn der Kern angehalten ist.

Unter Linux warnt `status`, wenn der Speicher des Kerns nicht gesperrt werden konnte
(Systemgrenze `LimitMEMLOCK`).

### `settings` { #settings }

Zeigt die Einstellungen des Tresors an; mit einer Option ändert es sie und zeigt sie dann an.

```text
hirzla settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--verrouillage` | Sekunden, 30 bis 86 400 | 300 | Frist der automatischen Sperre nach Inaktivität. `0` stellt die Standardfrist wieder her. |
| `--presse-papiers` | Sekunden, 5 bis 600 | 30 | Frist bis zum Leeren der Zwischenablage. |
| `--veille` | `oui` oder `non` | `oui` | Sperrt, wenn das System in den Ruhezustand wechselt. |
| `--session` | `oui` oder `non` | `oui` | Sperrt, wenn die Sitzung gesperrt wird. |

`yes`, `no`, `1` und `0` werden ebenfalls akzeptiert.

```sh
hirzla settings --verrouillage 600 --presse-papiers 15
```

## Master-Passwort { #mot-de-passe-maitre }

### `passwd` { #passwd }

Ändert das Master-Passwort. Das aktuelle Passwort wird abgefragt, dann zweimal das neue
(mindestens 12 Zeichen, wenn es am Terminal eingegeben wird).

```text
hirzla passwd
```

Keine Option. Antwort: „Mot de passe maître changé.“ (*Master-Passwort geändert.*)

```sh
hirzla passwd
```

Siehe auch [Wiederherstellungskit und Master-Passwort](../utiliser/recouvrement.md).

## Entsperrmethoden { #methodes-de-deverrouillage }

Seit Version 1.1.0 lässt sich ein Tresor auch mit Windows Hello, Touch ID oder einem
FIDO2-Sicherheitsschlüssel entsperren (der die Erweiterung `hmac-secret` unterstützen muss). Das
Master-Passwort bleibt immer gültig. Ein Tresor akzeptiert höchstens 8 Methoden. Siehe
[Sperren und entsperren](../utiliser/deverrouillage.md).

### `methods` { #methods }

Listet die Methoden des Tresors mit ihrem Rang auf, dazu die Methoden, die sich auf diesem
Arbeitsplatz hinzufügen lassen.

```text
hirzla methods
```

```sh
hirzla methods
```

### `methods add` { #methods-add }

Fügt eine Hardware-Methode hinzu. Der Tresor muss entsperrt sein; das Master-Passwort wird erneut
abgefragt, dann die Geste (und die PIN eines FIDO2-Schlüssels, falls er eine verlangt).

```text
hirzla methods add hello|touchid|fido2 [--accepter-risque-classique]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--accepter-risque-classique` | keiner | nicht gesetzt | Pflicht für `hello` und `touchid`. Ohne sie zeigt die CLI die Warnung an und verweigert. |

Windows Hello und Touch ID beruhen auf klassischer Kryptografie: Wer den öffentlichen Schlüssel
der Methode in Ihrer Sitzung gelesen hat und später über einen Quantencomputer verfügt, könnte
das Geheimnis dieser Methode wiederherstellen und eine an jenem Tag angefertigte Kopie des
Tresors ohne das Master-Passwort öffnen. FIDO2-Schlüssel haben dieses Risiko nicht.

Antwort: „X ajouté au rang N. Le mot de passe maître reste valable.“ (*X auf Rang N
hinzugefügt. Das Master-Passwort bleibt gültig.*)

```sh
hirzla methods add fido2
```

Die CLI fügt keine TPM-Methode hinzu: Sie wird nicht ausgeliefert.

### `methods remove` { #methods-remove }

Entfernt eine Hardware-Methode. Nur die zuletzt hinzugefügte Methode kann entfernt werden.

```text
hirzla methods remove RANG
```

```sh
hirzla methods remove 2
```

### `methods bind` und `methods unbind` { #methods-bind-et-methods-unbind }

Seit 2.1.0. Bindet den Tresor an diesen Arbeitsplatz: Das Master-Passwort allein entsperrt ihn
auf einem anderen Gerät nicht mehr. Auf diesem Arbeitsplatz ändert sich beim Entsperren nichts.
Unter den Computern ermöglicht das nur der Mac (Secure Enclave). Diese Befehle gibt es nur auf
der Kommandozeile.

```text
hirzla methods bind [--sans-kit]
hirzla methods unbind
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--sans-kit` | keiner | nicht gesetzt | Erlaubt, einen Tresor ohne Wiederherstellungskit zu binden. Ohne Kit geht der Tresor mit dem Arbeitsplatz verloren (Mac gelöscht, Hauptplatine getauscht). |

Das Master-Passwort wird in beiden Fällen abgefragt. `unbind` gibt dem Master-Passwort die
Fähigkeit zurück, den Tresor auf jedem Arbeitsplatz zu entsperren.

```sh
hirzla recovery create 2 3 /Volumes/USB
hirzla methods bind
```

## Wiederherstellungskit { #kit-de-recouvrement }

Ein Kit teilt die Möglichkeit, den Tresor zu öffnen, in N Anteile auf, von denen T genügen
(Schwellenwert-Geheimnisteilung). Es dient, wenn Sie das Master-Passwort vergessen oder den
Arbeitsplatz eines gebundenen Tresors verlieren. Siehe
[Wiederherstellungskit und Master-Passwort](../utiliser/recouvrement.md).

```text
hirzla recovery status
hirzla recovery create T N DOSSIER
hirzla recovery unlock PART…
hirzla recovery remove
```

| Befehl | Wirkung |
| --- | --- |
| `recovery status` | „Kit id : T parts sur N rouvrent le coffre.“ (*Kit id: T von N Anteilen öffnen den Tresor wieder.*) oder die Meldung, dass kein Kit existiert. |
| `recovery create T N DOSSIER` | Erstellt ein Kit aus N Anteilen (höchstens 16), von denen T genügen (mindestens 2). Schreibt die Dateien `hirzla-part-<kit>-<i>.hirzla-part` in DOSSIER, nur für Sie lesbar, ohne je eine Datei zu überschreiben. Ein altes Kit funktioniert nicht mehr. |
| `recovery unlock PART…` | Entsperrt den Tresor mit T Anteilen und fragt dann zweimal ein neues Master-Passwort ab (mindestens 12 Zeichen am Terminal). Startet den Kern bei Bedarf. |
| `recovery remove` | Entfernt das Kit: Seine Anteile öffnen den Tresor nicht mehr. |

```sh
hirzla recovery create 2 3 ./kit
hirzla recovery unlock /media/cle1/hirzla-part-1a2b-1.hirzla-part /media/cle2/hirzla-part-1a2b-2.hirzla-part
```

Geben Sie jeden Anteil an eine andere Person oder einen anderen Ort, nie alle an dieselbe Stelle.

## Mehrere Tresore { #plusieurs-coffres }

Seit Version 2.1.0 kann ein Arbeitsplatz bis zu 16 Tresore tragen. Jeder hat seinen eigenen
Kern, sein Master-Passwort und seine Methoden und wird einzeln entsperrt. Die `coffres`-Befehle
ignorieren `--coffre` und entsperren keinen Tresor (außer `coffres supprimer`). Siehe
[Mehrere Tresore](../utiliser/plusieurs-coffres.md).

Der Alias eines Tresors (1 bis 64 Byte) ist lesbar, ohne den Tresor zu entsperren: Schreiben Sie
nichts Vertrauliches hinein.

### `coffres` { #coffres }

Listet die registrierten Tresore und ihren Zustand auf. Fragt jeden laufenden Kern ab, startet
aber keinen.

```text
hirzla coffres
```

Jede Zeile zeigt `*` für den Standardtresor, den Alias, die Kennung, den Zustand (entsperrt,
gesperrt, Kern angehalten, Datei fehlt, anderer Tresor lauscht, Kern nicht erreichbar), den
Modus (Self oder Server mit seiner Adresse) und den Pfad der Datei.

```sh
hirzla coffres
```

### `coffres ajouter` { #coffres-ajouter }

Registriert einen vorhandenen Tresor unter einem Alias.

```text
hirzla coffres ajouter ALIAS FICHIER [--defaut]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--defaut` | keiner | nicht gesetzt | Macht ihn zum Standardtresor. |

```sh
hirzla coffres ajouter perso ~/coffres/perso.hirzla --defaut
```

### `coffres creer` { #coffres-creer }

Legt einen weiteren Tresor an und registriert ihn. Das neue Master-Passwort wird zweimal
abgefragt. Der Tresor bleibt gesperrt: Entsperren Sie ihn mit `hirzla --coffre ALIAS unlock`.

```text
hirzla coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `FICHIER` | Pfad | neben dem Standardtresor | Ort des neuen Tresors. |
| `--defaut` | keiner | nicht gesetzt | Macht ihn zum Standardtresor. |
| `--kdf-memory`, `--kdf-passes`, `--kdf-lanes` | siehe [`init`](#init) | vom Kern kalibriert | Kosten von Argon2id. |

```sh
hirzla coffres creer travail
hirzla --coffre travail unlock
```

### `coffres rejoindre` { #coffres-rejoindre }

Legt einen Tresor an und verbindet ihn mit dem `hirzlad`-Server eines Einladungslinks, mit einem
neuen Konto. Schlägt die Verbindung fehl, wird der Tresor behalten und registriert.

```text
hirzla coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `LIEN` | Text `hirzla-invitation:…` oder `@FICHIER` | keiner | Link, den der Serveradministrator übergeben hat. |
| `FICHIER` | Pfad | neben dem Standardtresor | Ort des neuen Tresors. |
| `--defaut` | keiner | nicht gesetzt | Macht ihn zum Standardtresor. |

```sh
hirzla coffres rejoindre equipe @invitation.txt
```

Siehe [Einem Server beitreten](../equipe/index.md).

### `coffres enroler` { #coffres-enroler }

Fügt dieses Gerät **Ihrem bestehenden Konto** auf dem Server des Links hinzu. Verlangt ein
Terminal.

```text
hirzla coffres enroler ALIAS LIEN [FICHIER] [--defaut]
```

Optionen: wie bei `coffres rejoindre`.

Ablauf:

1. Die CLI zeigt einen Kontrollcode an.
2. Bestätigen Sie dieses Gerät von einem bereits registrierten Gerät aus mit
   `hirzla appareil ajouter CODE` (siehe [Server und Geräte](serveur.md#appareil-ajouter)).
   Die CLI wartet höchstens 10 Minuten.
3. Vergleichen Sie den angezeigten Fingerabdruck, tippen Sie `oui` und wählen Sie dann zweimal
   das Master-Passwort dieses Tresors.

```sh
hirzla coffres enroler portable "hirzla-invitation:…"
```

### `coffres renommer`, `coffres defaut`, `coffres retirer` { #coffres-renommer-coffres-defaut-coffres-retirer }

```text
hirzla coffres renommer ALIAS NOUVEL_ALIAS
hirzla coffres defaut ALIAS
hirzla coffres retirer ALIAS
```

| Befehl | Wirkung |
| --- | --- |
| `coffres renommer` | Ändert den Alias eines registrierten Tresors. |
| `coffres defaut` | Wählt den Tresor für Befehle, die ohne `--coffre` aufgerufen werden. |
| `coffres retirer` | Hält den Kern des Tresors an und entfernt ihn aus der Liste. Die Datei wird nicht gelöscht; ihr Pfad wird angezeigt. |

```sh
hirzla coffres defaut travail
```

## Tresor löschen { #supprimer-un-coffre }

### `coffres supprimer` { #coffres-supprimer }

Seit 2.2.0. Löscht den Tresor von diesem Gerät: seine Datei, seinen Anhang für den Server-Modus
und die Schlüssel seiner Hardware-Methoden. Verlangt ein Terminal (Eingabe und Fehlerausgabe).

```text
hirzla coffres supprimer ALIAS
```

Keine Option. Ablauf:

1. Die CLI zeigt eine Warnung an und erzwingt eine Wartezeit von 5 Sekunden.
2. Geben Sie den Alias des Tresors erneut ein.
3. Der Tresor wird gesperrt, dann wird das Master-Passwort abgefragt.

Antwort: „Coffre « ALIAS » supprimé de cet appareil.“ (*Tresor „ALIAS“ von diesem Gerät
gelöscht.*)

```sh
hirzla coffres supprimer ancien
```

!!! warning "Einschränkung"
    Das Löschen garantiert keine physische Löschung der Daten (SSDs, Journaling-Dateisysteme,
    Sicherungen). Im Server-Modus bleibt das Gerät beim Server registriert: Widerrufen Sie es
    von einem anderen Gerät aus (`hirzla appareil revoquer`). Siehe
    [Tresor löschen](../utiliser/supprimer-un-coffre.md).
