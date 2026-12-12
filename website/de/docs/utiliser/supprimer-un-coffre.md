---
title: Tresor löschen
description: Einen Hirzla-Passwort-Tresor in der Anwendung oder auf der Befehlszeile von einem Rechner löschen und wissen, was auf Festplatte und Server bleibt.
---

# Tresor löschen

Seit Version 2.2.0 (ADR 0091) löscht Hirzla einen Tresor selbst von Ihrem Rechner: seine Datei,
alle seine Geheimnisse und die Schlüssel seiner Entsperrmethoden. Ohne Sicherung oder anderes
Gerät lässt sich das Gelöschte nicht wiederherstellen.

!!! warning "Vor dem Löschen"
    Erstellen Sie einen [verschlüsselten Export](exporter-un-casier.md) der Schließfächer, die
    Sie behalten möchten, oder eine Kopie der Tresordatei, falls Sie sie noch brauchen könnten.
    Das Löschen ist unumkehrbar.

## In der Anwendung { #depuis-lapplication }

1. Zeigen Sie den zu löschenden Tresor an (seine Registerkarte, falls Sie mehrere haben) und
   entsperren Sie ihn.
2. Öffnen Sie **Réglages › Données › Supprimer ce coffre** (*Einstellungen › Daten › Diesen
   Tresor löschen*) und klicken Sie auf **Supprimer ce coffre…** (*Diesen Tresor löschen …*).
3. Der Dialog **Supprimer « alias »** (*„Alias“ löschen*) erinnert daran, was verloren geht. Die
   Schaltfläche zeigt **Supprimer (5)** und bleibt 5 Sekunden lang ausgegraut, dann wird sie zu
   **Supprimer** (*Löschen*). Klicken Sie darauf.
4. Zweite Bestätigung: Geben Sie das **Mot de passe maître** (*Master-Passwort*) ein und klicken
   Sie auf **Supprimer avec le mot de passe** (*Mit dem Passwort löschen*), oder verwenden Sie
   eine eingerichtete Methode (**Supprimer avec Windows Hello**, *Mit Windows Hello löschen*;
   **Supprimer avec Touch ID**, *Mit Touch ID löschen*; **Supprimer avec Clé de sécurité FIDO2**,
   *Mit FIDO2-Sicherheitsschlüssel löschen*).
5. Die Anwendung meldet „Coffre supprimé de ce poste.“ (*Tresor von diesem Rechner gelöscht.*) und
   zeigt dann den Standardtresor oder den Erstellungsbildschirm, falls keiner mehr übrig ist.

Bei einem Fehlschlag (falsches Passwort, abgebrochene Geste) endet die Meldung mit „Rien n'a été
supprimé.“ (*Es wurde nichts gelöscht.*), und Sie können es erneut versuchen.

### Der 60-Sekunden-Nachweis { #la-preuve-de-60-secondes }

Die zweite Bestätigung ist ein echtes Entsperren: Die Anwendung sperrt den Tresor und lässt ihn
dann mit Ihrem Passwort oder Ihrer Methode wieder entsperren. Der Kern löscht nur, wenn der Tresor
**weniger als 60 Sekunden** vor der Anfrage entsperrt wurde; andernfalls sperrt er ihn und lehnt
ab. Ein offen gelassener Client kann den Tresor also nicht versehentlich löschen, und die übliche
Bremse bei fehlgeschlagenem Entsperren greift.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla coffres supprimer ALIAS
```

Der Befehl zeigt die Warnung an, wartet 5 Sekunden, lässt Sie **den Alias erneut eintippen** und
fragt dann nach dem Master-Passwort. Er erfordert ein Terminal: Keine Option erlaubt es, ihn in
einem Skript auszuführen. Er antwortet „Coffre « ALIAS » supprimé de cet appareil.“ (*Tresor
„ALIAS“ von diesem Gerät gelöscht.*).

Verwechseln Sie ihn nicht mit `hirzla coffres retirer ALIAS`, das den Tresor nur aus der Liste
entfernt und seine Datei **behält**. Siehe [Mehrere Tresore](plusieurs-coffres.md).

## Was gelöscht wird und was nicht { #ce-qui-est-efface-et-ce-qui-ne-lest-pas }

| Von Hirzla gelöscht | Nicht gelöscht |
| --- | --- |
| Die Tresordatei | Anderswo angefertigte Kopien: Sicherungen, Exporte, Dateisynchronisierung (OneDrive, Dropbox, Nextcloud …) |
| Die Hardware-Schlüssel seiner Methoden (Windows Hello, Touch ID, FIDO2-Schlüssel, Bindung an den Rechner) | An Dritte übergebene Anteile des Wiederherstellungskits (ohne die Datei öffnen sie nichts mehr) |
| Der Anhang für den Server-Modus und die lokale Kopie der geteilten Schließfächer | Die Registrierung des Geräts auf dem Server (siehe unten) |
| Der Eintrag des Tresors in der Liste der Tresore | |

!!! warning "Einschränkung"
    Hirzla löscht die Datei, ohne sie zu überschreiben. Auf einer SSD oder einem
    Journaling-Dateisystem garantiert das Überschreiben mit Nullen nichts: Blöcke der alten Datei
    können auf dem Datenträger lesbar bleiben. Sie bleiben verschlüsselt und lassen sich nur mit
    dem Master-Passwort oder t Anteilen des Kits öffnen. Für einen Datenträger, der vernichtet
    werden soll, verschlüsseln Sie die gesamte Festplatte (BitLocker, FileVault, LUKS) und löschen
    Sie sie mit den Werkzeugen des Systems.

## Mit einem Server verbundener Tresor { #coffre-relie-a-un-serveur }

Im Server-Modus löscht das Entfernen auch die lokale Kopie der geteilten Schließfächer und die
Anbindung an den Server. Das Gerät **bleibt jedoch** auf dem Server und in den geteilten
Schließfächern **registriert**. Der Dialog sagt es: „Ce poste reste inscrit au serveur.
Révoquez-le depuis un autre appareil de certification (Serveur › Vos appareils) pour que les
casiers partagés changent de clé.“ (*Dieser Rechner bleibt auf dem Server registriert. Widerrufen
Sie ihn von einem anderen Zertifizierungsgerät aus (Server › Ihre Geräte), damit die geteilten
Schließfächer neue Schlüssel erhalten.*)

1. Öffnen Sie auf einem Ihrer anderen Zertifizierungsgeräte **Serveur › Vos appareils**
   (*Server › Ihre Geräte*).
2. Klicken Sie in der Zeile des gelöschten Geräts auf **Révoquer** (*Widerrufen*). Die geteilten
   Schließfächer erhalten neue Schlüssel.

Siehe [Ihre Geräte](../equipe/appareils.md). War der gelöschte Rechner Ihr einziges
Zertifizierungsgerät, können Sie nicht mehr selbst widerrufen: Bitten Sie die Eigentümer Ihrer
geteilten Schließfächer, Sie daraus zu entfernen, und informieren Sie den Administrator des
Servers.

!!! warning "Noch nicht verfügbar"
    Vorgeschlagen (ADR 0091, Teil B), aber noch nicht programmiert: das Abmelden des Geräts vom
    Server beim Löschen, ohne den Umweg über ein anderes Gerät.
