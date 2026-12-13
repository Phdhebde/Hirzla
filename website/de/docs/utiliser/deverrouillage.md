---
title: Tresor sperren und entsperren
description: Den Hirzla-Tresor mit Master-Passwort, Windows Hello, Touch ID oder FIDO2-Schlüssel entsperren und automatisches Sperren und Ruhezustand einstellen.
---

# Sperren und entsperren

Der Hirzla-Tresor ist entweder **gesperrt** oder **entsperrt**. Er lässt sich immer mit dem
Master-Passwort entsperren; zusätzlich können Sie Windows Hello, Touch ID oder einen
FIDO2-Sicherheitsschlüssel einrichten. Sofern nicht anders eingestellt, sperrt er sich von selbst
nach 5 Minuten Inaktivität, beim Ruhezustand und wenn Ihre Sitzung gesperrt wird.

## Mit dem Master-Passwort entsperren { #ouvrir-avec-le-mot-de-passe-maitre }

Der Bildschirm „Ouvrir le coffre“ (*Tresor öffnen*) zeigt „Le coffre est verrouillé.“ (*Der
Tresor ist gesperrt.*).

1. Geben Sie Ihr Passwort in „Mot de passe maître“ (*Master-Passwort*) ein. Die Schaltfläche mit
   dem Auge blendet die Eingabe ein oder aus; „Verrouillage des majuscules activé.“
   (*Feststelltaste aktiviert.*) warnt Sie, wenn die Feststelltaste eingerastet ist.
2. Klicken Sie auf **Ouvrir** (*Öffnen*).

Nach mehreren Fehlversuchen erzwingt der Kern eine Wartezeit: Die Schaltfläche zeigt dann
„Ouvrir (N s)“. Nach einem automatischen Sperren weist der Bildschirm darauf hin: „Le coffre a été
verrouillé : inactivité, mise en veille ou verrouillage de la session.“ (*Der Tresor wurde
gesperrt: Inaktivität, Ruhezustand oder Sperren der Sitzung.*).

![Bildschirm Ouvrir le coffre mit der Ablehnungsmeldung nach einem falschen Passwort](/assets/captures/deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Bildschirm Ouvrir le coffre mit der Ablehnungsmeldung nach einem falschen Passwort](/assets/captures/deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Passwort vergessen { #mot-de-passe-oublie }

Gibt es ein Wiederherstellungskit, erscheint unter der Schaltfläche der Link **Mot de passe
perdu ? Ouvrir avec le kit de recouvrement** (*Passwort verloren? Mit dem Wiederherstellungskit
öffnen*). Bringen Sie die erforderliche Anzahl Teile zusammen, wählen Sie ein neues
Master-Passwort und klicken Sie auf **Ouvrir le coffre** (*Tresor öffnen*). Siehe
[Wiederherstellungskit und Master-Passwort](recouvrement.md).

### Master-Passwort ändern { #changer-le-mot-de-passe-maitre }

Geben Sie unter **Réglages › Sécurité › Mot de passe maître** (*Einstellungen › Sicherheit ›
Master-Passwort*) das aktuelle Passwort ein, dann das neue (mindestens 12 Zeichen) und seine
Bestätigung, und klicken Sie auf **Changer le mot de passe** (*Passwort ändern*). Der Kern
versiegelt den Tresorschlüssel neu unter dem neuen Passwort; Ihre Geheimnisse werden nicht neu
verschlüsselt. Das alte Passwort öffnet den Tresor nicht mehr.

## Mit einer Geste entsperren: Windows Hello, Touch ID, FIDO2-Schlüssel { #ouvrir-dun-geste-windows-hello-touch-id-cle-fido2 }

Verfügbar seit Version 1.1.0.

| Methode | System | Was verlangt wird | Standard |
| --- | --- | --- | --- |
| FIDO2-Sicherheitsschlüssel | Windows, macOS, Linux | Der eingesteckte Schlüssel, seine PIN (falls vorhanden), eine Berührung | Angeboten |
| Windows Hello | Windows 10 und 11 | Gesicht, Fingerabdruck oder Windows-Hello-PIN | Deaktiviert |
| Touch ID | Mac mit Touch ID | Fingerabdruck | Deaktiviert |

**Das Master-Passwort bleibt immer gültig.** Es wird beim Hinzufügen einer Methode erneut
abgefragt, und es entsperrt den Tresor, wenn die Methode versagt (Gerät nicht vorhanden,
Fingerabdrücke geändert, Schlüssel zurückgesetzt). Ein Tresor hat höchstens acht Methoden,
das Passwort eingeschlossen.

### Warum Windows Hello und Touch ID standardmäßig deaktiviert sind { #pourquoi-windows-hello-et-touch-id-sont-desactives-par-defaut }

Die Tresordatei bleibt so stark wie Ihr Master-Passwort, unabhängig von der hinzugefügten Methode.
Windows Hello und Touch ID beruhen jedoch auf klassischer Kryptografie (RSA und Kurve P-256): Wer
den öffentlichen Schlüssel der Methode in Ihrer entsperrten Sitzung ausgelesen hätte und später
über einen Quantencomputer verfügte, könnte das Geheimnis dieser Methode rekonstruieren und eine
an jenem Tag angefertigte Kopie des Tresors ohne das Master-Passwort öffnen. FIDO2-Schlüssel, die
ein symmetrisches Geheimnis verwenden (`hmac-secret`), haben dieses Risiko nicht.

So erlauben Sie die Methoden auf diesem Rechner:

1. Öffnen Sie **Réglages › Sécurité** (*Einstellungen › Sicherheit*), Karte **Déverrouillage**
   (*Entsperren*).
2. Aktivieren Sie **Autoriser Windows Hello / Touch ID** (*Windows Hello / Touch ID erlauben*).
3. Lesen Sie die Warnung „Autoriser Windows Hello et Touch ID ?“ (*Windows Hello und Touch ID
   erlauben?*), aktivieren Sie „J'ai compris ce risque et j'autorise ces méthodes sur ce poste.“
   (*Ich habe dieses Risiko verstanden und erlaube diese Methoden auf diesem Rechner.*) und
   klicken Sie auf **Autoriser** (*Erlauben*).

Diese Wahl bleibt auf diesem Rechner gespeichert. Das Deaktivieren des Kästchens entfernt keine
bereits hinzugefügte Methode: Sie entsperrt den Tresor weiterhin, bis Sie sie entfernen.

![Dialog „Autoriser Windows Hello et Touch ID ?“ mit seinem Bestätigungskästchen](/assets/captures/autoriser-windows-hello-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog „Autoriser Windows Hello et Touch ID ?“ mit seinem Bestätigungskästchen](/assets/captures/autoriser-windows-hello-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Methode hinzufügen { #ajouter-une-methode }

1. Gehen Sie bei entsperrtem Tresor zu **Réglages › Sécurité › Déverrouillage**.
2. Klicken Sie auf **Ajouter Clé de sécurité FIDO2…** (*FIDO2-Sicherheitsschlüssel hinzufügen …*),
   **Ajouter Windows Hello…** (*Windows Hello hinzufügen …*) oder **Ajouter Touch ID…** (*Touch
   ID hinzufügen …*). Angeboten werden nur die auf diesem Rechner möglichen Methoden, Windows
   Hello oder Touch ID erst, nachdem sie erlaubt wurden.
3. Geben Sie Ihr „Mot de passe maître“ ein (und den „Code PIN de la clé de sécurité“, *PIN des
   Sicherheitsschlüssels*, falls er eine verlangt), klicken Sie auf **Ajouter** (*Hinzufügen*)
   und folgen Sie der Aufforderung des Systems. Bei einem FIDO2-Schlüssel: Stecken Sie ihn ein
   und berühren Sie ihn, sobald er blinkt.

Der Sicherheitsschlüssel muss die Erweiterung `hmac-secret` unterstützen; ein Schlüssel ohne
diese Unterstützung wird abgelehnt. Derselbe Schlüssel entsperrt den Tresor auf allen Systemen
und öffnet auch eine Kopie der Datei auf einem anderen Rechner: Das ist so gewollt. Registrieren
Sie bei Bedarf einen zweiten als Ersatzschlüssel.

Die Liste zeigt den Zustand jeder Methode: „Toujours valable“ (*Immer gültig*; Master-Passwort),
„Active“ (*Aktiv*), „Prête sur ce poste“ (*Auf diesem Rechner bereit*), „Prête sur ce poste, avec
son code PIN“ (*Auf diesem Rechner bereit, mit PIN*) oder „Indisponible sur ce poste“ (*Auf diesem
Rechner nicht verfügbar*). Ohne Hardware-Methode fasst sie zusammen: „Seul le mot de passe maître
ouvre ce coffre sur ce poste.“ (*Nur das Master-Passwort öffnet diesen Tresor auf diesem
Rechner.*).

![Einstellungen, Karte Déverrouillage: Master-Passwort, Kästchen Autoriser Windows Hello / Touch ID, Hinzufügen eines FIDO2-Schlüssels](/assets/captures/reglages-deverrouillage-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Einstellungen, Karte Déverrouillage: Master-Passwort, Kästchen Autoriser Windows Hello / Touch ID, Hinzufügen eines FIDO2-Schlüssels](/assets/captures/reglages-deverrouillage-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Mit der Methode entsperren { #ouvrir-avec-la-methode }

Der Entsperrbildschirm bietet die Methode oberhalb des Passworts an: **Ouvrir avec Windows Hello**
(*Mit Windows Hello öffnen*), **Ouvrir avec Touch ID** (*Mit Touch ID öffnen*) oder **Ouvrir avec
la clé de sécurité** (*Mit dem Sicherheitsschlüssel öffnen*), darunter „ou avec le mot de passe
maître“ (*oder mit dem Master-Passwort*). Angeboten wird nur die erste auf diesem Rechner nutzbare
Methode.

Hirzla startet die Abfrage nie von selbst: Es erscheint nichts, solange Sie nicht geklickt haben.
Während der Geste zeigt die Schaltfläche „Suivez la demande du système…“ (*Folgen Sie der
Aufforderung des Systems …*). Schlägt sie fehl, erinnert die Meldung daran, dass das
Master-Passwort den Tresor immer entsperrt.

### Methode entfernen { #retirer-une-methode }

Klicken Sie unter **Réglages › Sécurité › Déverrouillage** neben der letzten Methode der Liste auf
**Retirer** (*Entfernen*). Nur die letzte lässt sich entfernen: Um eine andere zu entfernen,
entfernen Sie zuerst die nachfolgenden. Ein entfernter Windows-Hello-Schlüssel wird auch aus
Windows gelöscht.

### Wenn die Methode den Tresor nicht mehr entsperrt { #quand-la-methode-nouvre-plus-le-coffre }

Die Meldung „La clé matérielle n'existe plus ou ne correspond plus“ (*Der Hardware-Schlüssel
existiert nicht mehr oder passt nicht mehr*) erscheint nach einem Zurücksetzen von Windows Hello,
nach dem Hinzufügen oder Entfernen eines Touch-ID-Fingerabdrucks oder nach dem Zurücksetzen des
Sicherheitsschlüssels. Entsperren Sie den Tresor mit dem Master-Passwort, entfernen Sie die
Methode und fügen Sie sie erneut hinzu. Nach zu vielen falschen PIN-Eingaben sperrt sich der
Sicherheitsschlüssel: Entsperren Sie den Tresor dann mit dem Master-Passwort.

!!! warning "Einschränkung"
    Das Entsperren per Hardware wurde noch nicht auf allen realen Geräten erprobt und liegt
    außerhalb der für die CSPN-Evaluierung vorgesehenen Konfiguration. Das TPM wird nicht
    angeboten: Es existiert als Prototyp, außerhalb der veröffentlichten Dateien.

## An den Rechner gebundener Tresor (macOS, Befehlszeile) { #coffre-lie-au-poste-macos-ligne-de-commande }

Ein **an den Rechner gebundener** Tresor öffnet sich nur mit Ihrem Master-Passwort **und** einem
Schlüssel, den die Secure Enclave dieses Mac verwahrt: Eine anderswohin mitgenommene Kopie der
Datei lässt sich mit dem Passwort allein nicht mehr öffnen. Diesen Modus gibt es seit Version
2.1.0, nur unter macOS und **nur über die Befehlszeile**:

```sh
hirzla methods bind            # bindet den Tresor an diesen Mac (Master-Passwort wird abgefragt)
hirzla methods bind --sans-kit # nimmt in Kauf, den Tresor mit dem Mac zu verlieren, wenn es kein Kit gibt
hirzla methods unbind          # löst die Bindung des Tresors
```

Ist der Tresor gebunden, entsperren Sie ihn in der Anwendung wie bisher mit dem Master-Passwort;
eine Geste wird nicht verlangt. Geht der Mac verloren oder wird er ersetzt, öffnet nur das
Wiederherstellungskit den Tresor wieder. Siehe
[Tresore, Entsperren, Wiederherstellung](../cli/coffre.md).

!!! warning "Einschränkung"
    Die Anwendung hat keinen Bildschirm, um einen Tresor zu binden oder die Bindung zu lösen.
    Unter **Réglages › Sécurité › Déverrouillage** erscheint ein gebundener Tresor in 2.2.0 unter
    dem Namen „Méthode inconnue“ (*Unbekannte Methode*; „Coffre lié au poste“, *An den Rechner
    gebundener Tresor*, in der nächsten Version). Weder Windows noch Linux bieten diesen Modus an.

## Automatisches Sperren { #verrouillage-automatique }

Die Regeln finden Sie unter **Réglages › Sécurité**, Karte **Coffre** (*Tresor*):

| Einstellung | Auswahl | Standard |
| --- | --- | --- |
| Automatisches Sperren nach Inaktivität | 1, 2, 5, 10, 15 oder 30 Minuten, 1, 4 oder 8 Stunden | 5 Minuten |
| Tresor auch „à la mise en veille du poste“ (*beim Ruhezustand des Rechners*) sperren | Aktiviert oder nicht | Aktiviert |
| Tresor auch „au verrouillage de votre session“ (*beim Sperren Ihrer Sitzung*) sperren | Aktiviert oder nicht | Aktiviert |

Klicken Sie auf **Enregistrer les réglages** (*Einstellungen speichern*). Diese Einstellungen
werden im Tresor gespeichert. Der Tresor wird auch gesperrt, wenn Sie Hirzla beenden, und die
Zwischenablage wird dann geleert, falls sie noch ein kopiertes Geheimnis enthält. Das Anzeigen
eines TOTP-Codes verzögert das automatische Sperren nicht.

Oben im Fenster erinnert der Zustand „Ouvert“ (*Entsperrt*) daran, dass der Tresor entsperrt ist.
Die Schaltfläche **Verrouiller** (*Sperren*) oder ++ctrl+l++ (++cmd+l++ unter macOS) sperrt ihn
sofort.

Auf der Befehlszeile akzeptiert `hirzla settings --verrouillage S` Werte von 30 Sekunden bis
24 Stunden; ein so gesetzter Wert erscheint unverändert in der Liste der Anwendung.

!!! warning "Einschränkung"
    Unter Linux erkennt die Desktop-Anwendung den Ruhezustand und das Sperren der Sitzung: Sie
    muss laufen (auch bei geschlossenem Fenster, im Infobereich). Unter Windows und macOS wurden
    diese Benachrichtigungen noch nicht auf realen Rechnern erprobt. Die Inaktivitätsfrist
    hingegen wird vom Kern durchgesetzt.

## Infobereich { #zone-de-notification }

Standardmäßig wird das Hirzla-Fenster beim Schließen **ausgeblendet, ohne den Tresor zu
sperren**: Er bleibt entsperrt bis zum Ablauf der Inaktivitätsfrist, zum Ruhezustand, zum Sperren
Ihrer Sitzung oder bis zu **Verrouiller**.

Das Menü des Symbols enthält nur **Ouvrir Hirzla** (*Hirzla öffnen*), **Verrouiller** und
**Quitter** (*Beenden*); kein Titel eines Geheimnisses erscheint dort. Bei mehreren Tresoren
listet es jeden Tresor mit seinem Zustand auf, und aus **Verrouiller** wird **Tout verrouiller**
(*Alle sperren*). Der Tooltip zeigt „Hirzla : coffre ouvert“ (*Hirzla: Tresor entsperrt*) oder
„Hirzla : coffre verrouillé“ (*Hirzla: Tresor gesperrt*), und das Symbol wird grau, wenn kein
Tresor entsperrt ist.

**Quitter** sperrt den Tresor und beendet Hirzla. Damit das Schließen des Fensters dasselbe
bewirkt, deaktivieren Sie **Garder Hirzla dans la zone de notification** (*Hirzla im Infobereich
behalten*) unter **Réglages › Général › Sur ce poste** (*Einstellungen › Allgemein › Auf diesem
Rechner*). Auf einem Desktop ohne Infobereich (zum Beispiel GNOME ohne Erweiterung) sperrt das
Schließen des Fensters den Tresor und beendet Hirzla immer.

## Entsperrfenster { #fenetre-de-deverrouillage }

Der Tresor wird im Hauptfenster von Hirzla entsperrt, auf dem Bildschirm „Ouvrir le coffre“. Bei
mehreren Tresoren können Sie über eine Registerkartenleiste oben im Fenster wählen, welchen Sie
öffnen: Ein Wechsel der Registerkarte entsperrt oder sperrt nichts. Siehe
[Mehrere Tresore](plusieurs-coffres.md).

Findet die Browsererweiterung den Tresor gesperrt vor, holt ihre Schaltfläche **Ouvrir Hirzla**
dieses Fenster in den Vordergrund, sofern die Anwendung läuft. Die Erweiterung entsperrt den
Tresor nie selbst.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0071), aber noch nicht programmiert: ein verkleinertes Entsperrfenster.

## Auf der Befehlszeile { #en-ligne-de-commande }

```sh
hirzla unlock                      # entsperrt mit dem Master-Passwort
hirzla unlock --materiel           # mit der ersten auf diesem Rechner nutzbaren Methode
hirzla unlock --materiel 2         # mit der Methode an Position 2
hirzla lock                        # sperrt
hirzla methods                     # Methoden des Tresors und hinzufügbare Methoden
hirzla methods add fido2           # Tresor entsperrt
hirzla methods add hello --accepter-risque-classique   # oder touchid
hirzla methods remove 2            # nur die letzte Methode
hirzla settings --verrouillage 600 --veille oui --session oui
```

Die Einzelheiten der Befehle finden Sie unter
[Tresore, Entsperren, Wiederherstellung](../cli/coffre.md). Die Konzeption des Entsperrens per
Hardware beschreibt
[ADR 0075](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0075-deverrouillage-par-windows-hello-touch-id-et-fido2.md)
(auf Französisch).
