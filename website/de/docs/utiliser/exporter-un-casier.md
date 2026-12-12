---
title: Verschlüsseltes Schließfach exportieren
description: Einem Kollegen ohne Server eine verschlüsselte, passphrasegeschützte Kopie eines Hirzla-Schließfachs übergeben und einen erhaltenen Export importieren.
---

# Verschlüsseltes Schließfach exportieren

Der verschlüsselte Export erzeugt eine Kopie eines Schließfachs Ihres Tresors in einer einzigen
Datei, die der Kern unter einem Exportpasswort versiegelt. Ein Kollege importiert sie ohne Server
in seinen eigenen Tresor. Verfügbar seit Version 1.1.0 (ADR 0077), in der Anwendung und auf der
Befehlszeile. Hirzla hat keinen Klartext-Export.

## Exportieren { #exporter }

1. Öffnen Sie **Réglages › Données › Export chiffré d'un casier** (*Einstellungen › Daten ›
   Verschlüsselter Export eines Schließfachs*).
2. Wählen Sie das **Casier** (*Schließfach*).
3. Behalten Sie unter **Mot de passe de l'export** (*Exportpasswort*) die Option **Phrase de passe
   tirée par Hirzla (huit mots, recommandé)** (*Von Hirzla erzeugte Passphrase (acht Wörter,
   empfohlen)*) bei, oder wählen Sie **Mot de passe choisi** (*Selbst gewähltes Passwort*) und
   geben Sie es zweimal ein (mindestens 16 Zeichen, davon 8 verschiedene).
4. Klicken Sie auf **Exporter…** (*Exportieren …*) und wählen Sie, wo die Datei `.hirzla-export`
   gespeichert wird.
5. Das Ergebnis zeigt den Pfad der Datei, die Anzahl der Geheimnisse und Anhänge und bei einer
   erzeugten Passphrase „Phrase de passe de l'export, affichée une seule fois :“ (*Passphrase des
   Exports, wird nur einmal angezeigt:*). Notieren Sie sie oder klicken Sie auf **Copier**
   (*Kopieren*).

Die erzeugte Passphrase besteht aus acht Wörtern aus der französischen Wortliste des Generators,
getrennt durch Bindestriche. Sie wird nur einmal angezeigt: Hirzla bewahrt sie nicht auf.

!!! warning "Übermitteln Sie das Passwort über einen anderen Kanal"
    Wer die Datei und ihr Passwort besitzt, kann das ganze Schließfach lesen. Senden Sie die
    Datei auf einem Weg (USB-Stick, Nachricht) und das Passwort auf einem anderen (mündlich, per
    Telefon).

### Was der Export enthält { #ce-que-contient-lexport }

| Exportiert | Nicht exportiert |
| --- | --- |
| Der aktuelle Wert jedes aktiven Geheimnisses mit allen Feldern: Passwörter, Notizen, TOTP, SSH-Schlüssel, Passkeys, benutzerdefinierte Felder | Geheimnisse im Papierkorb |
| Die Dateianhänge | Der Versionsverlauf |
| Schlagwörter, Adressen und Ordner jedes Geheimnisses | Mitglieder, Rollen und Regeln eines Schließfachs |
| Verknüpfungen zwischen Geheimnissen desselben Schließfachs (SSH-Schlüssel einer Verbindung, Sprung-Host) | Verknüpfungen zu einem Geheimnis in einem anderen Schließfach, entfernt und gezählt |
| Name, Beschreibung, Farbe und Symbol des Schließfachs | Jegliche Schlüssel und Kennungen, das Operationsprotokoll |

## Erhaltenen Export importieren { #importer-un-export-recu }

1. Öffnen Sie **Réglages › Données › Importer** (*Einstellungen › Daten › Importieren*) und
   klicken Sie auf **Importer un export de casier…** (*Schließfach-Export importieren …*).
2. Klicken Sie auf **Choisir le fichier…** (*Datei auswählen …*).
3. Geben Sie das **Mot de passe de l'export** ein. Vergeben Sie bei Bedarf einen **Nom du nouveau
   casier (facultatif)** (*Name des neuen Schließfachs (optional)*); andernfalls wird der Name des
   Exports übernommen.
4. Klicken Sie auf **Importer** (*Importieren*). Die Anwendung meldet „Nouveau casier créé : N
   secret(s), N pièce(s) jointe(s).“ (*Neues Schließfach erstellt: N Geheimnis(se), N
   Anhang/Anhänge.*).

Der Kern prüft die gesamte Datei, bevor er irgendetwas schreibt: Eine veränderte Datei oder ein
falsches Passwort schreibt nichts. Der Import erstellt immer ein **neues Schließfach** mit neuen
Schlüsseln und legt seine Ordner neu an. Nichts wird mit Ihren vorhandenen Schließfächern
zusammengeführt: Wird dieselbe Datei zweimal importiert, entstehen zwei Schließfächer.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla casier exporter Famille famille.hirzla-export                  # erzeugte Passphrase
hirzla casier exporter Famille famille.hirzla-export --mot-de-passe   # selbst gewähltes Passwort
hirzla casier importer famille.hirzla-export --nom "Famille (copie)"
```

Bei einer erzeugten Passphrase zeigt die CLI sie nur einmal auf der Standardfehlerausgabe an.
Siehe [Geheimnisse auf der Befehlszeile](../cli/secrets.md).

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    - Eine übergebene Datei lässt sich nicht widerrufen: Entziehen Sie einem Kollegen später den
      Zugriff, behält er dennoch seine Kopie. Sie wird auch nicht synchronisiert: Spätere
      Änderungen sind darin nicht enthalten.
    - Die **geteilten Schließfächer** eines Servers lassen sich noch nicht exportieren. Die Liste
      **Casier** bietet sie an, aber der Kern lehnt den Export ab. Nur die Schließfächer des
      Tresors (persönliches Schließfach und importierte Schließfächer) lassen sich exportieren.
    - Ein importiertes Schließfach ist ein Schließfach des Tresors, nie ein geteiltes
      Schließfach des Servers.
