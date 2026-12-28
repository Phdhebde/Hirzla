---
title: Kommandozeile, Einstieg
description: "Einstieg in hirzla, die Kommandozeile des postquantensicheren Passwort-Managers: Installation, Tresorauswahl, Skripte, Exit-Codes."
---

# Kommandozeile: Einstieg

`hirzla` ist die Kommandozeile des Passwort-Tresors Hirzla. Sie spricht mit demselben Kern wie
die Anwendung und öffnet denselben Tresor: Sie können Geheimnisse aus einem Terminal oder einem
Skript heraus lesen, schreiben und erzeugen, ohne Netzwerk. Diese Seite erklärt, wo sie liegt,
wie sie den Tresor auswählt und wie Sie sie in einem Skript verwenden.

Die CLI kann nicht alles, was die Anwendung kann: kein CSV-Import, keine Passkeys, und sie
startet keine SSH- oder RDP-Verbindungen (sie zeigt den `ssh`-Befehl an). Angehängte Dateien
zeigt sie ebenfalls nicht an. Siehe [Geheimnisse, TOTP, Verbindungen](secrets.md#ce-que-la-cli-ne-fait-pas).

## Wo `hirzla` liegt { #ou-se-trouve-hirzla }

`hirzla` wird mit der Anwendung installiert. Es benötigt seinen Kern, `hirzla-core`, im selben
Ordner.

=== "Windows"

    Das `.msi`-Installationsprogramm legt `hirzla.exe` in `C:\Program Files\Hirzla\` ab. Es
    fügt diesen Ordner nicht zum `PATH` hinzu: Rufen Sie die CLI mit ihrem vollständigen Pfad
    auf, oder fügen Sie den Ordner Ihrem Benutzer-`PATH` hinzu.

    ```powershell
    & "C:\Program Files\Hirzla\hirzla.exe" status
    ```

=== "macOS"

    Die CLI liegt in der Anwendung: `/Applications/Hirzla.app/Contents/MacOS/hirzla`. Dieser
    Ordner ist nicht im `PATH`. Ein symbolischer Link funktioniert, denn `hirzla` sucht seinen
    Kern neben der eigentlichen ausführbaren Datei, nach Auflösung der Links:

    ```sh
    sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
    ```

    Wenn Sie Hirzla mit Homebrew installiert haben, prüfen Sie mit `which hirzla`, ob bereits
    ein Link existiert.

=== "Linux"

    Die Pakete `.deb` und `.rpm` legen `/usr/bin/hirzla` ab, das bereits im `PATH` liegt.

    Für andere Distributionen enthält das Release ein Archiv
    `hirzla-cli-<version>-linux-x86_64.tar.gz` (nur x86_64): `hirzla`, `hirzla-core`,
    `hirzla-native-host`, `hirzla-clients.manifest`, die Lizenzen und die Manifestvorlagen
    des nativen Hosts. Bewahren Sie `hirzla`, `hirzla-core`, `hirzla-native-host` und
    `hirzla-clients.manifest` zusammen in einem Ordner auf.

    ```sh
    tar -xzf hirzla-cli-2.4.0-linux-x86_64.tar.gz
    ```

Ein eigenständiges CLI-Archiv für Windows oder macOS gibt es nicht. Prüfen Sie die
heruntergeladene Datei vor der Installation: [Download prüfen](../securite/verifier.md).

So ermitteln Sie die Version:

```sh
hirzla --version
```

`hirzla` ohne Argument, `hirzla -h`, `hirzla --help` oder `hirzla help` zeigen die
vollständige Befehlsliste an (auf der Fehlerausgabe). Eine Hilfe pro Unterbefehl gibt es nicht.

## Wie die CLI den Kern findet { #comment-la-cli-trouve-le-noyau }

Die Schlüssel des Tresors leben ausschließlich im Kern, `hirzla-core`. Die CLI sendet ihm
Anfragen über einen lokalen Kanal und erhält nur das angeforderte Geheimnis.

- Standardmäßig startet `hirzla` das `hirzla-core`, das neben seiner eigenen ausführbaren Datei
  liegt (symbolische Links aufgelöst). Die globale Option `--core EXÉCUTABLE` bezeichnet eine
  andere ausführbare Datei.
- Bevor sie irgendetwas sendet, prüft die CLI, dass der Kern unter Ihrem Konto läuft und, in
  einer veröffentlichten Version, dass er korrekt signiert ist (vom Herausgeber signiertes
  Client-Manifest oder Signatur des Systems). Der Kern prüft die CLI auf dieselbe Weise.
- Ein Kern bedient genau einen Tresor. Die CLI prüft, dass der lauschende Kern den angeforderten
  Tresor bedient, andernfalls verweigert sie die Verbindung.

Nur diese Befehle starten den Kern, wenn er nicht läuft: `init`, `unlock`,
`unlock --materiel`, `gen`, `recovery unlock`, `coffres creer`, `coffres rejoindre`,
`coffres enroler` und `coffres supprimer`. Die anderen antworten „Der Hirzla-Kern läuft nicht oder antwortet nicht. Starten Sie Hirzla neu und versuchen Sie es dann erneut. Befehl: ‚hirzla unlock‘.“ `lock`, `status` und `stop` antworten ohne Fehler, wenn der Kern
angehalten ist.

CLI, Anwendung, nativer Host und Kern eines Arbeitsplatzes müssen dieselbe Version haben. Nach
einem Update verweigert ein noch laufender alter Kern die neuen Clients („accès refusé“,
*Zugriff verweigert*): Halten Sie ihn mit `hirzla stop` an, oder melden Sie sich ab.

## Globale Optionen { #options-globales }

Globale Optionen stehen **vor** dem Befehl; die Optionen eines Befehls stehen danach.

```sh
hirzla --coffre travail ls
```

| Option | Umgebungsvariable | Wirkung |
| --- | --- | --- |
| `--coffre ALIAS` | `HIRZLA_COFFRE` | Registrierter Tresor, an den sich der Befehl richtet. Die Option hat Vorrang vor der Variablen; eine leere Variable wählt nichts aus. Seit 2.1.0. |
| `--socket POINT` | `HIRZLA_SOCKET` | Verbindungspunkt eines Kerns außerhalb der Tresorliste. |
| `--vault FICHIER` | `HIRZLA_VAULT` | Tresordatei, die dem Kern übergeben wird, wenn `hirzla` ihn startet, außerhalb der Tresorliste. |
| `--core EXÉCUTABLE` | keine | Erwartete ausführbare Datei des Kerns. Standard: `hirzla-core` neben `hirzla`. |
| `-V`, `--version` | keine | Zeigt `hirzla X.Y.Z` an, ohne den Kern zu starten. |
| `-h`, `--help` | keine | Zeigt die Hilfe an und endet mit Code 2. |

## Tresor auswählen { #choisir-le-coffre }

Seit Version 2.1.0 kann ein Arbeitsplatz mehrere Tresore tragen, jeden mit eigenem Kern (siehe
[Tresore, Entsperren, Wiederherstellung](coffre.md#plusieurs-coffres)). Der Befehl richtet sich an:

1. den mit `--coffre ALIAS` benannten Tresor;
2. andernfalls den aus `HIRZLA_COFFRE`;
3. andernfalls den Standardtresor, in `hirzla coffres` mit `*` markiert.

Gibt es mehrere registrierte Tresore, keinen Standardtresor und keine Auswahl, wird der Befehl
verweigert und die Liste der Aliasse angezeigt. Gibt es keine Tresorliste, verwendet die CLI den
einzigen Tresor an seinem Standardort.

`--socket` und `--vault` (Option oder Variable) umgehen die Tresorliste. Sie schließen
`--coffre` aus: Die Kombination wird verweigert (Code 2). `HIRZLA_COFFRE` tritt dagegen einfach
hinter sie zurück.

| System | Tresorliste | Standardtresor |
| --- | --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres` (oder `~/.config/hirzla/coffres`) | `$XDG_DATA_HOME/hirzla/coffre.hirzla` (oder `~/.local/share/hirzla/coffre.hirzla`) |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |

Der Verbindungspunkt des Kerns ist unter Linux `$XDG_RUNTIME_DIR/hirzla/core.sock` (ein
`core-<id>.sock` pro registriertem Tresor); unter macOS liegt er unter `$TMPDIR/hirzla/`; unter
Windows ist es die benannte Pipe `\\.\pipe\hirzla-core-<SID>`, gefolgt von der Kennung des
Tresors. `--socket` brauchen Sie nur für einen von Hand gestarteten Kern außerhalb dieser Liste.

## Eingabe von Passwörtern und Geheimnissen { #mots-de-passe-et-secrets-saisis }

Kein Geheimnis wird als Argument akzeptiert: Es wäre in der Prozessliste sichtbar.

- Ist die Standardeingabe ein Terminal, wird das Passwort oder der Wert ohne Echo eingegeben. Ein
  neues Master-Passwort und ein neuer `set`-Wert werden zweimal abgefragt.
- Andernfalls liest `hirzla` die **erste Zeile** der Standardeingabe. Ausnahme: `set --note`
  liest die gesamte Standardeingabe (höchstens 1 MiB).
- `coffres supprimer`, `coffres enroler` und `appareil ajouter` verlangen ein Terminal.
  `dossier supprimer` und `appareil revoquer` verlangen ohne Terminal `--oui`.

`passwd` und `recovery unlock` verlangen ein neues Master-Passwort von mindestens 12 Zeichen,
ebenso `init` und `coffres creer`: Der Kern lehnt ein kürzeres Passwort ab, auch wenn es von der
Standardeingabe gelesen wird. Das Entsperren eines bestehenden Tresors ist nicht betroffen. Siehe [Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

## Zwischenablage { #presse-papiers }

`get`, `totp`, `gen` und `history --version N --champ C` liefern einen Wert:

- Ist die Standardausgabe kein Terminal (Umleitung, `$(…)`, Pipe), oder mit `--stdout`, wird
  der Wert auf die Standardausgabe geschrieben, gefolgt von einem Zeilenumbruch;
- andernfalls wird er in die Zwischenablage kopiert und die Meldung „In die Zwischenablage kopiert. Wird in N s gelöscht.“
  erscheint.

Das Kopieren übernimmt ein kleiner abgelöster Prozess, der den Wert vom Verlauf der
Zwischenablage ausschließt (und unter Windows von der Cloud-Synchronisierung), die Frist abwartet
und die Zwischenablage dann **nur leert, wenn sie noch dieses Geheimnis enthält**. Das Schließen
des Terminals oder ++ctrl+c++ lässt das Geheimnis nicht zurück.

Die Frist ist die Tresoreinstellung `settings --presse-papiers` (5 bis 600 Sekunden, Standard
30). Siehe [`settings`](coffre.md#settings).

!!! warning "Einschränkung"
    Unter Linux läuft die Zwischenablage über X11 oder XWayland. Eine Wayland-Sitzung ohne
    XWayland wird nicht unterstützt: Die CLI antwortet „presse-papiers indisponible. Utilisez
    --stdout…“ (*Zwischenablage nicht verfügbar. Verwenden Sie --stdout…*).

## Exit-Codes { #codes-de-sortie }

| Code | Bedeutung |
| --- | --- |
| `0` | Erfolg. |
| `1` | Fehlschlag. Die Meldung beginnt mit `hirzla : ` auf der Fehlerausgabe. |
| `2` | Argumentfehler, Hilfe angezeigt oder kein Befehl. |

Andere Codes gibt es nicht. Informationsmeldungen („Copié…“, Entropie, Anweisungen) gehen auf
die Fehlerausgabe; nur die angeforderten Werte gehen auf die Standardausgabe.

## Skriptbeispiele { #exemples-de-script }

Ein Passwort in eine Variable lesen (der Tresor muss entsperrt sein):

```sh
motdepasse=$(hirzla get "Sauvegarde nocturne")
```

Ein anderes Feld lesen oder einen bestimmten Tresor ansprechen:

```sh
utilisateur=$(hirzla --coffre travail get "Base clients" --champ identifiant)
```

Ein Passwort erzeugen und direkt in einem neuen Geheimnis ablegen:

```sh
hirzla gen --profil compte-de-service | hirzla set "Compte de service CI" --identifiant ci-runner
```

Den Tresor ohne Terminal entsperren, aus einer nur für Sie lesbaren Datei:

```sh
hirzla unlock < "$HOME/.config/hirzla-unlock"   # erste Zeile: das Master-Passwort
```

!!! warning "Einschränkung"
    Ein Master-Passwort, das in einer Datei oder einer Umgebungsvariablen steht, ist für jeden
    offen, der diese Datei oder diesen Prozess lesen kann. Beschränken Sie diese Nutzung auf
    Dienstkonten, deren Arbeitsplatz Sie kontrollieren, und bevorzugen Sie einen eigenen Tresor,
    der nur die nötigen Geheimnisse enthält.

Das Ergebnis eines Befehls prüfen:

```sh
if ! hirzla get "Jeton API" > /dev/null; then
  echo "Tresor gesperrt oder Geheimnis fehlt" >&2
fi
```
