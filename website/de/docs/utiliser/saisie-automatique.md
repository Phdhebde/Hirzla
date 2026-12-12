---
title: Automatisches Ausfüllen in Anwendungen
description: Hirzla einen Benutzernamen oder ein Passwort unter Windows oder Linux X11 in eine andere Anwendung tippen lassen, ohne je die Eingabetaste zu drücken.
---

# Automatisches Ausfüllen in Anwendungen

Hirzla kann den Benutzernamen oder das Passwort eines Geheimnisses an Ihrer Stelle über die
Tastatur in eine andere Anwendung tippen: einen Desktop-Client, eine Verwaltungskonsole, ein
Anmeldefenster. Der Wert läuft nicht über die Zwischenablage. Hirzla nennt Ihnen zuerst die
Anwendung, die ihn empfangen wird, und drückt nie die Eingabetaste.

Funktion verfügbar seit Version 1.0.0 (ADR 0072), unter **Windows** und unter **Linux in einer
X11-Sitzung**.

## Unterstützte Systeme { #systemes-pris-en-charge }

| System | Automatisches Ausfüllen |
| --- | --- |
| Windows | Ja |
| Linux, X11-Sitzung | Ja, wenn der X-Server die Erweiterung XTEST hat |
| Linux, Wayland-Sitzung | Nein, auch nicht mit XWayland: Eine Wayland-Sitzung verbirgt ihre Fenster vor X-Programmen |
| macOS | Nein |

Auf einem nicht unterstützten System erscheint die Schaltfläche **Saisir dans une application…**
(*In eine Anwendung eingeben …*) nicht in der Detailansicht des Geheimnisses.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0072), aber noch nicht programmiert: automatisches Ausfüllen unter macOS.

## In eine Anwendung eingeben { #saisir-dans-une-application }

1. Setzen Sie in der anderen Anwendung den Cursor in das gewünschte Feld.
2. Kehren Sie zu Hirzla zurück, öffnen Sie die Detailansicht des Geheimnisses und klicken Sie auf
   **Saisir dans une application…**.
3. Wählen Sie unter **Que saisir ?** (*Was eingeben?*) den Wert und klicken Sie dann auf
   **Continuer** (*Weiter*).
4. Das Hirzla-Fenster wird minimiert. Die Anwendung, die innerhalb von 3 Sekunden die Tastatur
   übernimmt, wird erkannt; dann kehrt Hirzla zurück und zeigt „Hirzla va saisir … de « titre »
   dans :“ (*Hirzla gibt … von „Titel“ ein in:*), gefolgt vom Namen der Anwendung, ihrem Pfad und
   dem Titel ihres Fensters.
5. Prüfen Sie, ob es wirklich die erwartete Anwendung ist, und klicken Sie dann auf **Saisir**
   (*Eingeben*). Andernfalls **Annuler** (*Abbrechen*).
6. Hirzla tippt den Wert und meldet „Saisi dans … Validez vous-même dans l'application.“
   (*Eingegeben in … Bestätigen Sie selbst in der Anwendung.*). Bestätigen Sie in der Anwendung.

![Dialog Saisir dans une application: Auswahl des einzugebenden Werts](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog Saisir dans une application: Auswahl des einzugebenden Werts](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Warnung, die Anwendung und Fenster nennt, die die Eingabe empfangen werden](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Warnung, die Anwendung und Fenster nennt, die die Eingabe empfangen werden](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Unmittelbar vor dem ersten Tastendruck prüft Hirzla noch einmal, ob das Fenster mit dem
Tastaturfokus dasselbe ist wie das angekündigte. Hat es sich geändert, wird nichts getippt.

## Was eingegeben werden kann { #ce-qui-peut-etre-saisi }

| Typ des Geheimnisses | Angebotene Auswahl unter „Que saisir ?“ |
| --- | --- |
| Passwort | „L'identifiant, Tab, puis le mot de passe“ (*Benutzername, Tab, dann Passwort*), „Le mot de passe“ (*Das Passwort*), „L'identifiant“ (*Der Benutzername*), „Le contenu ou les notes (une seule ligne)“ (*Der Inhalt oder die Notizen (nur eine Zeile)*) |
| Notiz | „Le contenu ou les notes (une seule ligne)“ |
| SSH-Schlüssel | „La phrase de passe“ (*Die Passphrase*) |
| TOTP-Code | „L'identifiant“ (der Code selbst wird nicht angeboten) |
| SSH-Verbindung, RDP-Verbindung, Passkey | Keine: Die Schaltfläche erscheint nicht |

Angeboten wird nur, was ein ausgefülltes Feld hat. Ein Geheimnis im Papierkorb lässt sich nicht
eingeben. Der eingegebene Wert darf 4 096 Zeichen nicht überschreiten und keine Steuerzeichen
enthalten: Eine mehrzeilige Notiz wird abgelehnt.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0072), aber noch nicht programmiert: die Eingabe des TOTP-Einmalcodes.
    Kopieren Sie den Code in der Detailansicht mit **Copier le code TOTP** (*TOTP-Code kopieren*).

## Die Warnung und Terminals { #lavertissement-et-les-terminaux }

- In der Warnung überspringt das Kästchen **Ne plus m'avertir pour cette application** (*Für diese
  Anwendung nicht mehr warnen*) diesen Schritt beim nächsten Mal: Hirzla tippt, sobald die
  Anwendung erkannt ist. Die Liste dieser Anwendungen gilt nur für diesen Rechner. Sie verwalten
  sie unter **Réglages › Général › Sur ce poste › Applications sans avertissement de saisie**
  (*Einstellungen › Allgemein › Auf diesem Rechner › Anwendungen ohne Eingabewarnung*; **Avertir
  de nouveau**, *Wieder warnen*, **Avertir de nouveau pour toutes**, *Für alle wieder warnen*).
  Siehe [Einstellungen](reglages.md).
- Bei einem Terminal oder einer Konsole (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty …)
  erscheint die Warnung immer, mit dem Hinweis „C'est un terminal : ce qui y est saisi peut
  rester dans l'historique des commandes.“ (*Dies ist ein Terminal: Was dort eingegeben wird, kann
  im Befehlsverlauf bleiben.*). Das Kästchen wird dort nicht angeboten.

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    Nach der Eingabe ist der Wert für die empfangende Anwendung und jedes Programm sichtbar, das
    die Tastatur beobachtet, wie bei einer Eingabe von Hand. Der Name eines Programms ist ein
    Hinweis, kein Beweis: Schadsoftware kann den Namen eines bekannten Programms tragen.
    Hirzla drückt nie die Eingabetaste: Ein falsch angesteuertes Feld bestätigt nichts von selbst.

Auf der Befehlszeile gibt es kein automatisches Ausfüllen: Die CLI kopiert in die Zwischenablage.
Siehe [Geheimnisse auf der Befehlszeile](../cli/secrets.md).
