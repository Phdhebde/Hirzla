---
title: Im Browser ausfüllen und speichern
description: Mit der Hirzla-Erweiterung Passwörter in Firefox, Chrome oder Edge auf Anfrage ausfüllen, nur auf der exakten https-Website, und Zugangsdaten speichern.
---

# Im Browser ausfüllen und speichern

Die Hirzla-Erweiterung füllt Zugangsdaten aus Ihrem Tresor aus, wenn Sie es verlangen, und nur auf
genau der `https`-Website, für die sie gespeichert wurden. Außerdem kann sie die Zugangsdaten
speichern, die Sie gerade auf einer Seite eingegeben haben, und ein Passwort erzeugen. Sie
bewahrt keine Geheimnisse auf und entsperrt den Tresor nie: Lesen und Schreiben übernimmt der Kern.

Wie Sie die Erweiterung und ihren nativen Host installieren, lesen Sie unter
[Erweiterung installieren](../installer/extension.md). Passkeys haben eine eigene Seite:
[Passkeys](cles-d-acces.md).

## Bevor Sie beginnen { #avant-de-commencer }

- Entsperren Sie den Tresor mit der Anwendung oder mit `hirzla unlock`. Bei gesperrtem Tresor
  zeigt das Fenster der Erweiterung „Der Tresor ist gesperrt. Entsperren Sie ihn mit der Anwendung oder ‚hirzla unlock‘ und öffnen Sie Hirzla erneut.“ und eine Schaltfläche
  **Hirzla öffnen**.
- **Hirzla öffnen** holt das Fenster der Anwendung in den Vordergrund. Die Anwendung wird dadurch
  nicht gestartet: Läuft sie nicht, antwortet die Erweiterung „Öffnen Sie Hirzla auf diesem Computer.“
  (*Öffnen Sie Hirzla auf diesem Rechner.*).
- Die Schaltfläche mit dem Vorhängeschloss oben im Fenster (**Tresor sperren**, *Tresor
  sperren*) sperrt alle auf diesem Rechner entsperrten Tresore.

## Zugangsdaten ausfüllen { #remplir-un-identifiant }

1. Rufen Sie die Anmeldeseite der Website auf.
2. Klicken Sie auf das Hirzla-Symbol in der Browserleiste oder drücken Sie ++alt+shift+h++
   (Tastenkombination in den Browsereinstellungen änderbar).
3. Das Fenster zeigt den exakten Ursprung der Seite und „Website geprüft: exakte Domain, über https“
   (*Website geprüft: exakte Domain, über https*). Klicken Sie unter **Zugangsdaten für diese Website**
   (*Zugangsdaten für diese Website*) neben dem gewünschten Konto auf **Ausfüllen**.

Die Erweiterung füllt das Passwort aus und den Benutzernamen, sofern er im selben Formular vor dem
Passwortfeld sichtbar ist. Sie sendet das Formular nicht ab: Sie klicken selbst auf die
Anmeldeschaltfläche. Ohne Ihren Klick wird nie etwas ausgefüllt.

Keine Zugangsdaten für diese Adresse: „Keine Zugangsdaten für genau diese Website gespeichert.“ Liste zu lang: „Es gibt weitere Zugangsdaten: Verwenden Sie die Anwendung.“

### Was angeboten wird { #ce-qui-est-propose }

- Geheimnisse vom Typ **Passwort**, die nicht im Papierkorb liegen und eine
  Webadresse tragen.
- Seit Version 2.2.0 auch die aus **geteilten Schließfächern**, die Sie lesen dürfen
  (Server-Modus). Vorher wurde nur das persönliche Schließfach angeboten.
- Bei mehreren entsperrten Tresoren (seit 2.1.0) die Zugangsdaten jedes entsperrten Tresors,
  jeweils mit „Coffre : alias“ (*Tresor: Alias*) gekennzeichnet. Ein gesperrter Tresor wird nie
  abgefragt: Die Erweiterung weist darauf hin („Coffre verrouillé : …“, *Tresor gesperrt: …*) und
  bietet seine Zugangsdaten nicht an. Siehe [Mehrere Tresore](plusieurs-coffres.md).

## Hirzla auf Anmeldeseiten anzeigen { #afficher-hirzla-sur-les-pages-de-connexion }

Der **Hinweis auf Webseiten** zeigt neben dem Anmeldefeld, in dem Sie sich befinden, „Hirzla
verwenden“ an. Ein Klick darauf öffnet das Fenster der Erweiterung, in dem Sie das Konto auswählen.
Der Hinweis ist **standardmäßig deaktiviert**; es gibt ihn seit Version 2.6.0.

1. Beim ersten Öffnen schlägt das Fenster „Hirzla auf Anmeldeseiten anzeigen“ vor. Klicken Sie auf
   **Aktivieren**. Später verwenden Sie **Hinweis auf Webseiten** (++alt+s++).
2. Der Browser fragt Sie, ob Sie die Erweiterung auf allen `https`-Websites zulassen: Stimmen Sie
   zu. Die Erweiterung braucht das, um Anmeldefelder zu erkennen.

- Der Hinweis ist derselbe, ob Sie ein Konto haben oder nicht und ob der Tresor offen oder gesperrt
  ist: Die Website kann daraus nichts ableiten. Vor Ihrem Klick wird der Tresor nicht befragt. Die
  Website kann jedoch erkennen, dass Hirzla installiert ist.
- Das Kreuz blendet ihn bis zum nächsten Laden der Seite aus. Mit der Tastatur öffnet
  ++alt+shift+h++ dasselbe Fenster.
- Durch den Hinweis geöffnet, wartet das Fenster eine halbe Sekunde, bevor es eine Auswahl annimmt:
  Ein Doppelklick oder eine noch gedrückte Taste füllt nichts aus.
- Steht dort „Klicken Sie auf das Hirzla-Symbol“, hat der Browser das Öffnen abgelehnt: Verwenden
  Sie das Symbol in seiner Symbolleiste.
- Erforderlich ist mindestens Chrome, Edge oder Brave 127 oder Firefox 149.

Eine bösartige Seite kann diesen Hinweis nachahmen. **Hirzla fragt Sie niemals auf einer Webseite
nach Ihrem Master-Passwort.**

## Die Regeln für den Ursprung { #les-regles-de-lorigine }

Diese Regeln schützen vor Phishing: Einer gefälschten Website wird kein Passwort angeboten.

| Regel | Wirkung |
| --- | --- |
| `https` erforderlich | Eine `http`-Seite wird abgelehnt: „Hirzla füllt nur über https bereitgestellte Seiten aus.“ |
| Exakter Host | Der Host der Seite muss genau einem der mit dem Geheimnis gespeicherten Hosts entsprechen. Weder Subdomain noch übergeordnete Domain noch `www.`-Variante: `compte.exemple.fr` füllt nicht `exemple.fr` aus und umgekehrt. Ein internationalisierter Name wird in seiner ASCII-Form verglichen. |
| Port | Der Port wird nicht berücksichtigt: `https://exemple.fr:8443` und `https://exemple.fr` sind dieselbe Website. |
| Erneut gelesener Ursprung | Der beim Öffnen des Fensters gelesene Ursprung wird unmittelbar vor dem Ausfüllen erneut gelesen. Hat sich die Seite inzwischen geändert: „Die Seite hat sich inzwischen geändert. Öffnen Sie Hirzla erneut auf der gewünschten Seite.“ |
| Hauptdokument | Nur das Hauptdokument der Seite wird ausgefüllt, nie ein Frame (`iframe`) oder eine geschlossene Komponente (Shadow DOM): „Automatisches Ausfüllen abgelehnt: Nur das Hauptdokument der Seite wird ausgefüllt.“ |
| Sichtbares Feld | Das Passwortfeld muss angezeigt, ausreichend deckend, mindestens 8 × 8 Pixel groß und nicht verdeckt sein, sonst: „Automatisches Ausfüllen abgelehnt: Das Passwortfeld ist ausgeblendet oder verdeckt.“ |

Damit ein Geheimnis auf einer Website angeboten wird, tragen Sie in der Anwendung die exakte
Adresse in das Feld **Webadressen (eine pro Zeile)** des
Geheimnisses ein. Siehe [Geheimnisse verwalten](secrets.md).

## Zugangsdaten speichern { #enregistrer-un-identifiant }

1. Geben Sie Benutzername und Passwort auf der Seite ein, ohne das Formular schon abzusenden.
2. Öffnen Sie das Fenster der Erweiterung und klicken Sie auf **Enregistrer l'identifiant saisi**
   (*Eingegebene Zugangsdaten speichern*).
3. Das Formular **Neue Zugangsdaten** übernimmt die Eingabe der Seite.
   Prüfen Sie **Titel** und **Benutzername**. Wählen Sie bei mehreren
   entsperrten Tresoren den **Tresor**. Wählen Sie bei Bedarf **Schließfach** und **Ordner**.
4. Klicken Sie auf **Speichern**. Die Erweiterung meldet „Zugangsdaten gespeichert.“

Der Text des Formulars erinnert daran, dass das Passwort nur für den angezeigten Ursprung
gespeichert wird. Die Listen **Schließfach** und **Ordner** (mit der Option „Oberste Ebene des
Schließfachs“) bieten die Schließfächer an, in die Sie schreiben dürfen: das persönliche
Schließfach, standardmäßig gewählt, und im Server-Modus die geteilten Schließfächer, in denen
Ihre Rolle Bearbeiter oder höher ist. Ohne Wahl eines Tresors landen die Zugangsdaten im
Standardtresor, falls er entsperrt ist, sonst im ersten entsperrten Tresor. Mit einem Kern 2.2.0
oder älter erscheinen die Listen nicht, und die Zugangsdaten landen im persönlichen Schließfach,
in der obersten Ebene.

- Bereits vorhandene Zugangsdaten für diese Website mit demselben Benutzernamen werden nie
  ersetzt: „Für diese Website gibt es bereits Zugangsdaten mit diesem Benutzernamen. Bearbeiten Sie sie in der Anwendung.“
- Nach Version 2.6.0 kann die Erweiterung es auch von sich aus anbieten: siehe unten.

### Nach einer Anmeldung anbieten { #le-proposer-apres-une-connexion }

**Speichern anbieten** (++alt+p++) ist standardmäßig deaktiviert. Ist es aktiviert, liest Hirzla beim
Absenden eines Anmeldeformulars Benutzername und Passwort. Sind sie für diese Website unbekannt, öffnet
sich das Fenster: Klicken Sie auf **Speichern**, wenn die Anmeldung erfolgreich war, sonst auf **Nicht
jetzt**.

- Ohne Ihren Klick wird nichts gespeichert. Das Passwort wird nach höchstens zwei Minuten vergessen.
- Ein „+“ bleibt am Symbol, solange das Angebot wartet.
- Nichts wird angeboten, wenn der Tresor gesperrt ist, im privaten Modus oder bei einer
  Passwortänderung. Manche Websites werden nicht erkannt: Speichern Sie dann wie oben beschrieben.
- Der Browser fragt nach dem Zugriff auf alle `https`-Websites.

## Passwort erzeugen { #generer-un-mot-de-passe }

Die Karte **Generator** im Fenster lässt den Kern ein Passwort erzeugen:

1. Stellen Sie die **Longueur** (*Länge*; 8 bis 128, standardmäßig 20) und das Kästchen
   **Symboles** (*Symbole*; standardmäßig aktiviert) ein.
2. Klicken Sie auf **Generieren**.
3. Klicken Sie auf einer Registrierungs- oder Passwortänderungsseite auf **Auf dieser Seite
   verwenden**. Das Formular **Neue Zugangsdaten** öffnet sich („Das generierte Passwort wird
   gespeichert und dann auf der Seite ausgefüllt, nur für …“).
4. Klicken Sie auf **Speichern und ausfüllen**. Das Passwort wird im Tresor gespeichert, bevor es
   in die Felder für das neue Passwort auf der Seite eingetragen wird: Es geht nicht verloren,
   wenn die Seite geschlossen wird. Die Erweiterung meldet „Zugangsdaten gespeichert und auf der
   Seite ausgefüllt.“

Dieser Generator hat weder Modi noch Profile. Für eine Passphrase, eine PIN oder ein Profil
verwenden Sie den [Generator der Anwendung](generateur.md).

## Fehlermeldungen { #messages-derreur }

| Meldung | Was tun |
| --- | --- |
| „Der Hirzla-Host ist für diesen Browser nicht installiert…“ | Das Manifest des nativen Hosts fehlt: siehe [Erweiterung installieren](../installer/extension.md). |
| „Der Hirzla-Kern läuft nicht…“ | Entsperren Sie den Tresor mit der Anwendung oder mit `hirzla unlock`. |
| „Der lauschende Prozess ist nicht der erwartete Hirzla-Kern: Verbindung abgelehnt.“ | Ein anderes Programm gibt sich als Kern aus. Beenden Sie Hirzla und installieren Sie es aus einer geprüften Quelle neu. |
| „Kein sichtbares Passwortfeld auf dieser Seite.“ | Öffnen Sie das Anmeldeformular der Website und versuchen Sie es erneut. |
| „Geben Sie zuerst ein Passwort auf der Seite ein.“ | Für **Enregistrer l'identifiant saisi** muss die Seite das eingetippte Passwort enthalten. |
| „Dieser Tresor ist auf diesem Computer nicht mehr eingetragen. Öffnen Sie Hirzla erneut.“ | Der Tresor wurde inzwischen entfernt oder gelöscht: Schließen Sie das Fenster und öffnen Sie es erneut. |

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    Die Erweiterung aktualisiert kein vorhandenes Passwort: Bearbeiten Sie es in der Anwendung.
    Sie gibt keine TOTP-Codes ein, füllt weder Frames noch `http`-Seiten aus und merkt sich beim
    Ausfüllen keine neue Adresse (ADR 0092). Sie ist in keinem Store veröffentlicht (Firefox
    Add-ons, Chrome Web Store): Sie wird von Hand installiert.
