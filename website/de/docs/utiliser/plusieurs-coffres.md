---
title: Mehrere Tresore auf einem Rechner
description: "Bis zu 16 Hirzla-Passwort-Tresore auf einem Rechner führen: eine Registerkarte pro Tresor in der Anwendung, Erstellen und Verwalten über die Befehlszeile."
---

# Mehrere Tresore auf einem Rechner

Ein Rechner kann bis zu **16 Hirzla-Tresore** führen, jeder mit eigener Datei, eigenem
Master-Passwort, eigenen Entsperrmethoden und eigenem Kern. Ein Tresor funktioniert eigenständig
(Self-Modus) oder verbunden mit **einem** Server: Mit mehreren Tresoren können Sie also einen
persönlichen Tresor von je einem Tresor pro Organisation oder pro Kunde trennen. Verfügbar seit
Version 2.1.0 (ADR 0085; angekündigt in den Versionshinweisen zu 2.0.0, die nicht veröffentlicht
wurde).

Die Anwendung zeigt die eingetragenen Tresore an und entsperrt sie. Eintragen, Umbenennen oder
Entfernen aus der Liste erfolgt über die Befehlszeile.

## Was die Anwendung kann { #ce-que-fait-lapplication }

Sobald zwei Tresore eingetragen sind, erscheint oben im Fenster eine Registerkartenleiste
**Coffres** (*Tresore*), eine Registerkarte pro Tresor, benannt nach seinem Alias. Eine Form zeigt
den Zustand jedes Tresors: entsperrt, gesperrt, zu erstellen, nicht verfügbar.

![Registerkartenleiste mit drei Tresoren über der Anwendung](/assets/captures/plusieurs-coffres-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Registerkartenleiste mit drei Tresoren über der Anwendung](/assets/captures/plusieurs-coffres-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Aktion | In der Anwendung |
| --- | --- |
| Zwischen Tresoren wechseln | Klicken Sie auf die Registerkarte. Ein Wechsel der Registerkarte entsperrt oder sperrt nichts: Die Anzeige wird geleert, dann erscheint der Zustand des gewählten Tresors. |
| Tresor entsperren oder sperren | Auf seiner Registerkarte, wie bei einem einzelnen Tresor: Jeder Tresor hat sein eigenes Passwort und seine eigene Sperrfrist. |
| Datei eines als „zu erstellen“ eingetragenen Tresors anlegen | Seine Registerkarte zeigt den Erstellungsablauf. |
| In allen entsperrten Tresoren suchen | ++ctrl+k++: Die Palette gruppiert die Ergebnisse der anderen entsperrten Tresore unter „Coffre « alias »“ (*Tresor „Alias“*). Wählen Sie ein Ergebnis, wechselt die Anwendung zur Registerkarte dieses Tresors. |
| Alle sperren | Menü des Infobereichs › **Tout verrouiller** (*Alle sperren*). Das Menü listet auch jeden Tresor mit seinem Zustand. |
| Angezeigten Tresor löschen | **Réglages › Données › Supprimer ce coffre…** (*Einstellungen › Daten › Diesen Tresor löschen …*; seit 2.2.0). Siehe [Tresor löschen](supprimer-un-coffre.md). |

![Palette Strg+K: Ergebnisse des angezeigten Tresors und eines anderen entsperrten Tresors](/assets/captures/recherche-commune-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Strg+K: Ergebnisse des angezeigten Tresors und eines anderen entsperrten Tresors](/assets/captures/recherche-commune-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Die Browsererweiterung fragt jeden entsperrten Tresor ab und kennzeichnet alle Zugangsdaten mit
„Coffre : alias“ (*Tresor: Alias*). Ein gesperrter Tresor wird nie abgefragt. Siehe
[Im Browser ausfüllen und speichern](navigateur.md).

## Was über die Befehlszeile läuft { #ce-qui-passe-par-la-ligne-de-commande }

Einen weiteren Tresor eintragen, ihn umbenennen, den Standardtresor ändern oder einen Tresor aus
der Liste entfernen ist in der Anwendung 2.2.0 nicht möglich:

| Befehl | Wirkung |
| --- | --- |
| `hirzla coffres` | Listet die eingetragenen Tresore, ihren Zustand, ihren Modus (Self oder Server) und ihren Pfad auf. |
| `hirzla coffres creer ALIAS [FICHIER]` | Erstellt einen neuen Tresor und trägt ihn ein. Ohne Datei wird er neben den Standardtresor gelegt. Er bleibt gesperrt. |
| `hirzla coffres ajouter ALIAS FICHIER` | Trägt eine vorhandene Tresordatei ein (von einem anderen Rechner kopiert, aus einer Sicherung wiederhergestellt). |
| `hirzla coffres rejoindre ALIAS LIEN` | Erstellt für ein neues Konto einen Tresor, der direkt mit dem Server des Einladungslinks verbunden ist. |
| `hirzla coffres enroler ALIAS LIEN` | Erstellt einen Tresor als neues Gerät Ihres Kontos auf einem Server. Siehe [Ihre Geräte](../equipe/appareils.md). |
| `hirzla coffres renommer ALIAS NOUVEL_ALIAS` | Ändert den Alias. |
| `hirzla coffres defaut ALIAS` | Legt den Tresor für Befehle fest, die ohne `--coffre` aufgerufen werden. |
| `hirzla coffres retirer ALIAS` | Beendet seinen Kern und entfernt ihn aus der Liste. Die Datei bleibt erhalten. |
| `hirzla coffres supprimer ALIAS` | Löscht den Tresor von diesem Rechner (seit 2.2.0). |

Die Optionen `--defaut` von `creer`, `ajouter`, `rejoindre` und `enroler` machen ihn zum
Standardtresor. Jeder andere Befehl wählt einen Tresor mit `--coffre ALIAS` oder der Variablen
`HIRZLA_COFFRE`:

```sh
hirzla coffres creer client-mairie
hirzla --coffre client-mairie unlock
hirzla --coffre client-mairie ls
```

Die Anwendung sieht den neuen Tresor, sobald er eingetragen ist. Einzelheiten zu den Befehlen
finden Sie unter [Tresore, Entsperren, Wiederherstellung](../cli/coffre.md).

## Wo die Tresore liegen { #ou-sont-les-coffres }

Der Alias jedes Tresors ist lesbar, ohne ihn zu entsperren: Wählen Sie einen Namen, der nichts
Sensibles verrät.

| System | Liste der Tresore | Standardtresor |
| --- | --- | --- |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.config/hirzla/coffres` | `~/.local/share/hirzla/coffre.hirzla` |

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    - Geheimnisse lassen sich weder kopieren noch von einem Tresor in einen anderen verschieben.
      Verwenden Sie einen [Schließfach-Export](exporter-un-casier.md), der im Zieltresor ein
      neues Schließfach erstellt.
    - Ein Tresor ist mit nur einem Server verbunden. Für zwei Organisationen führen Sie zwei
      Tresore.
    - Eintragen, Umbenennen, Wahl des Standardtresors und Entfernen aus der Liste: nur über die
      Befehlszeile.
