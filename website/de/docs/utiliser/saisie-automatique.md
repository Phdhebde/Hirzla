---
title: Auto-Type in Anwendungen
description: Hirzla einen Benutzernamen oder ein Passwort unter Windows, macOS oder Linux X11 in eine andere Anwendung tippen lassen, ohne je die Eingabetaste zu drücken.
---

# Auto-Type in Anwendungen

Hirzla kann den Benutzernamen oder das Passwort eines Geheimnisses an Ihrer Stelle über die
Tastatur in eine andere Anwendung tippen: einen Desktop-Client, eine Verwaltungskonsole, ein
Anmeldefenster. Der Wert läuft nicht über die Zwischenablage. Hirzla nennt Ihnen zuerst die
Anwendung, die ihn empfangen wird, und drückt nie die Eingabetaste.

Funktion verfügbar seit Version 1.0.0 (ADR 0072), unter **Windows** und unter **Linux in einer
X11-Sitzung** sowie unter **macOS** seit Version 2.6.0.

## Unterstützte Systeme { #systemes-pris-en-charge }

| System | Auto-Type |
| --- | --- |
| Windows | Ja |
| Linux, X11-Sitzung | Ja, wenn der X-Server die Erweiterung XTEST hat |
| Linux, Wayland-Sitzung | Nein, auch nicht mit XWayland: Eine Wayland-Sitzung verbirgt ihre Fenster vor X-Programmen |
| macOS | Ja, seit Version 2.6.0, mit Ihrer Zustimmung, nach der macOS fragt |

Auf einem nicht unterstützten System erscheint die Schaltfläche **In eine Anwendung eingeben…** nicht in der Detailansicht des Geheimnisses.

!!! info "Seit Version 2.6.0"
    **macOS**: Hirzla schreibt den Wert in das Feld, ohne den Weg über die Tastatur. Ein Passwort
    kommt nur in ein Passwortfeld; gibt es keines, wird nichts eingegeben. Beim ersten Mal fragt
    macOS, ob Hirzla auf die Anwendung zugreifen darf: ab macOS 27.3 nur für diese, davor für
    alle. Stimmen Sie zu und beginnen Sie erneut. Die Zustimmung entziehen Sie unter
    **Systemeinstellungen › Datenschutz & Sicherheit**. Ein Terminal nimmt nur Tasten an, die
    macOS ablehnen kann: Kopieren Sie dann den Wert.

    **Browser**: Die Warnung erscheint immer, und das Kästchen „Nicht mehr warnen“ wird nicht
    angeboten, denn Hirzla sieht den Browser, nicht die Adresse der Website. Prüfen Sie diese
    vor der Eingabe. Die Erweiterung prüft die Adresse: Verwenden Sie für eine Website lieber
    sie.

    **Schnellsuche**: **Ausfüllen** (++ctrl+enter++, ++cmd+enter++ unter macOS) gibt den
    Benutzernamen und das Passwort in das Fenster ein, in dem Sie waren. Wählen Sie bei
    einer Seite in zwei Schritten in der Warnung den Benutzernamen, bestätigen Sie selbst und
    beginnen Sie dann mit dem Passwort erneut.

## In eine Anwendung eingeben { #saisir-dans-une-application }

1. Setzen Sie in der anderen Anwendung den Cursor in das gewünschte Feld.
2. Kehren Sie zu Hirzla zurück, öffnen Sie die Detailansicht des Geheimnisses und klicken Sie auf
   **In eine Anwendung eingeben…**.
3. Wählen Sie unter **Was soll eingegeben werden?** den Wert und klicken Sie dann auf
   **Weiter**.
4. Das Hirzla-Fenster wird minimiert. Die Anwendung, die innerhalb von 3 Sekunden die Tastatur
   übernimmt, wird erkannt; dann kehrt Hirzla zurück und zeigt „Hirzla gibt … von ‚titre‘ ein in:“, gefolgt vom Namen der Anwendung, ihrem Pfad und
   dem Titel ihres Fensters.
5. Prüfen Sie, ob es wirklich die erwartete Anwendung ist, und klicken Sie dann auf **Saisir**
   (*Eingeben*). Andernfalls **Abbrechen**.
6. Hirzla tippt den Wert und meldet „Saisi dans … Validez vous-même dans l'application.“
   (*Eingegeben in … Bestätigen Sie selbst in der Anwendung.*). Bestätigen Sie in der Anwendung.

![Dialog Saisir dans une application: Auswahl des einzugebenden Werts](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Dialog Saisir dans une application: Auswahl des einzugebenden Werts](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Warnung, die Anwendung und Fenster nennt, die die Eingabe empfangen werden](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Warnung, die Anwendung und Fenster nennt, die die Eingabe empfangen werden](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Unmittelbar vor dem ersten Tastendruck prüft Hirzla noch einmal, ob das Fenster mit dem
Tastaturfokus dasselbe ist wie das angekündigte. Hat es sich geändert, wird nichts getippt.

## Was eingegeben werden kann { #ce-qui-peut-etre-saisi }

| Typ des Geheimnisses | Angebotene Auswahl unter „Was soll eingegeben werden?“ |
| --- | --- |
| Passwort | „Den Benutzernamen, Tab, dann das Passwort“, „Das Passwort“, „Den Benutzernamen“, „Den Inhalt oder die Notizen (eine einzige Zeile)“ |
| Notiz | „Den Inhalt oder die Notizen (eine einzige Zeile)“ |
| SSH-Schlüssel | „Die Passphrase“ |
| TOTP-Code | „Den Benutzernamen“ (der Code selbst wird nicht angeboten) |
| SSH-Verbindung, RDP-Verbindung, Passkey | Keine: Die Schaltfläche erscheint nicht |

Angeboten wird nur, was ein ausgefülltes Feld hat. Ein Geheimnis im Papierkorb lässt sich nicht
eingeben. Der eingegebene Wert darf 4 096 Zeichen nicht überschreiten und keine Steuerzeichen
enthalten: Eine mehrzeilige Notiz wird abgelehnt.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0072), aber noch nicht programmiert: die Eingabe des TOTP-Einmalcodes.
    Kopieren Sie den Code in der Detailansicht mit **TOTP-Code kopieren**.

## Die Warnung und Terminals { #lavertissement-et-les-terminaux }

- In der Warnung überspringt das Kästchen **Für diese Anwendung nicht mehr warnen** diesen Schritt beim nächsten Mal: Hirzla tippt, sobald die
  Anwendung erkannt ist. Die Liste dieser Anwendungen gilt nur für diesen Rechner. Sie verwalten
  sie unter **Einstellungen › Allgemein › Auf diesem Computer › Anwendungen ohne Auto-Type-Warnung**
  (*Einstellungen › Allgemein › Auf diesem Rechner › Anwendungen ohne Eingabewarnung*; **Avertir
  de nouveau**, *Wieder warnen*, **Für alle wieder warnen**, *Für alle wieder warnen*).
  Siehe [Einstellungen](reglages.md).
- Bei einem Terminal oder einer Konsole (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty …)
  erscheint die Warnung immer, mit dem Hinweis „Dies ist ein Terminal: Was dort eingegeben wird, kann im Befehlsverlauf bleiben.“ Das Kästchen wird dort nicht angeboten.

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    Nach der Eingabe ist der Wert für die empfangende Anwendung und jedes Programm sichtbar, das
    die Tastatur beobachtet, wie bei einer Eingabe von Hand. Der Name eines Programms ist ein
    Hinweis, kein Beweis: Schadsoftware kann den Namen eines bekannten Programms tragen.
    Hirzla drückt nie die Eingabetaste: Ein falsch angesteuertes Feld bestätigt nichts von selbst.

Auf der Befehlszeile gibt es kein Auto-Type: Die CLI kopiert in die Zwischenablage.
Siehe [Geheimnisse auf der Befehlszeile](../cli/secrets.md).
