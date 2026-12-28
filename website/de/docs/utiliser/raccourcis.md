---
title: Tastenkombinationen
description: "Alle Tastenkombinationen von Hirzla: Palette Strg+K, Suche, neues Geheimnis, Sperren, Generator, Liste und Browsererweiterung."
---

# Tastenkombinationen

!!! info "Seit Version 2.6.0"

    Die Desktop-Anwendung hat eine neue Oberfläche: Eine Seitenleiste zeigt die Schließfächer, ihre
    Ordner, den Papierkorb und die Einstellungen, und die Detailansicht hat eine einzige
    Hauptschaltfläche. Die Bildschirmfotos und ein Teil der Beschriftungen und Tastenkombinationen
    auf dieser Seite zeigen noch die vorherige.

Hirzla lässt sich mit der Tastatur bedienen. Diese Seite listet die Tastenkombinationen der
Desktop-Anwendung 2.3.0 und die der Browsererweiterung auf. Unter macOS ersetzt ++cmd++ die Taste
++ctrl++.

## Tresor entsperrt { #coffre-ouvert }

Diese Tastenkombinationen gelten, wenn der Tresor entsperrt ist und kein Dialog angezeigt wird.

| Tastenkombination | Wirkung |
| --- | --- |
| ++ctrl+k++ | Öffnet die Palette „Geheimnis oder Aktion suchen“ |
| ++ctrl+f++ | Zeigt die Liste und setzt den Cursor in „Liste filtern“ |
| ++ctrl+n++ | Öffnet „Neues Geheimnis“ |
| ++ctrl+l++ | Sperrt den Tresor |
| ++ctrl+g++ | Öffnet den Generator |

## Suche { #recherche }

| Tastenkombination | Wirkung |
| --- | --- |
| ++escape++ | Leert die Suche |
| ++arrow-down++ | Wechselt von der Suche zur Liste |

Wenn Sie in einer anderen Ansicht in die Suche tippen, erscheint die gefilterte Liste.

## Liste der Geheimnisse { #liste-des-secrets }

| Tastenkombination | Wirkung |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Vorheriges Geheimnis, nächstes Geheimnis |
| ++home++ | Erstes Geheimnis |
| ++end++ | Letztes Geheimnis |
| ++enter++ | Wechselt zur Detailansicht des ausgewählten Geheimnisses |

## Palette { #palette }

| Tastenkombination | Wirkung |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Wählt ein Ergebnis |
| ++enter++ | Öffnet das Geheimnis oder führt die Aktion aus |
| ++ctrl+enter++ | Kopiert das Passwort des gewählten Geheimnisses |
| ++escape++ | Schließt die Palette |

## Detailansicht, Dialoge und Einstellungen { #fiche-dialogues-et-reglages }

| Tastenkombination | Wirkung |
| --- | --- |
| ++escape++ (Menü **⋯** geöffnet) | Schließt das Menü „Weitere Aktionen“ |
| ++escape++ (Dialog geöffnet) | Schließt den Dialog ohne zu speichern |
| ++arrow-left++, ++arrow-right++ (Registerkarten der Einstellungen) | Wechselt zwischen den Registerkarten: Allgemein, Sicherheit, Daten |
| ++tab++ | Springt zum nächsten Feld oder zur nächsten Schaltfläche |

## Browsererweiterung { #extension-de-navigateur }

| Tastenkombination | Wirkung |
| --- | --- |
| ++alt+shift+h++ | „Hirzla auf dieser Seite öffnen“: öffnet das Fenster der Erweiterung |

Der Browser erlaubt es, diese Tastenkombination zu ändern: in Firefox unter `about:addons`, Menü
des Zahnrads; in Chrome, Edge und Brave unter `chrome://extensions/shortcuts`.

## Aus einer anderen Anwendung { #depuis-une-autre-application }

!!! info "Seit Version 2.6.0"

    Die **Schnellsuche** öffnet aus jeder Anwendung ein kleines Suchfenster, mit
    ++alt+shift+space++ (++option+shift+space++ unter macOS). ++enter++ kopiert das Passwort, das
    Fenster verschwindet und Sie sind wieder bei Ihrer Arbeit; ++escape++ blendet es aus.

    Schaltflächen unter den Ergebnissen öffnen die Website oder kopieren den Benutzernamen oder den
    TOTP-Code.

    **Ausfüllen** (++ctrl+enter++, ++cmd+enter++ unter macOS) gibt den Benutzernamen, Tab und das
    Passwort in das Fenster ein, in dem Sie waren, und drückt nie die Eingabetaste. Setzen Sie den
    Cursor zuerst in das Feld für den Benutzernamen. Siehe [Auto-Type](saisie-automatique.md).

    Ist das Hauptfenster von Hirzla anderswo offen, wird es geschlossen; geben Sie dort gerade
    etwas ein, bringt die Tastenkombination Sie dorthin zurück.

    Sie ist standardmäßig ausgeschaltet. Schalten Sie sie unter **Einstellungen › Allgemein ›
    Schnellsuche mit einer systemweiten Tastenkombination** ein oder ändern Sie dort die Tasten,
    und drücken Sie diese dann: „Funktioniert“ erscheint, sobald Hirzla sie erhält. Hirzla muss
    laufen, mit offenem oder geschlossenem Fenster. Wayland lässt eine Anwendung nicht auf eine
    solche Tastenkombination hören.

## Was keine Tastenkombination hat { #ce-qui-na-pas-de-raccourci }

Außer der Schnellsuche öffnet keine systemweite Tastenkombination Hirzla oder gibt ein Geheimnis aus einer anderen
Anwendung heraus ein: Verwenden Sie das Symbol im Infobereich oder **In eine Anwendung eingeben…** in der Detailansicht (siehe
[Auto-Type](saisie-automatique.md)). Hirzla fügt kein Kontextmenü hinzu, außer in
Eingabefeldern.
