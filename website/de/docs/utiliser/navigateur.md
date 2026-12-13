---
title: Im Browser ausfüllen und speichern
description: Mit der Hirzla-Erweiterung Passwörter in Firefox, Chrome oder Edge auf Anfrage ausfüllen, nur auf der exakten https-Website, und Zugangsdaten speichern.
---

# Im Browser ausfüllen und speichern

Die Hirzla-Erweiterung füllt Zugangsdaten aus Ihrem Tresor aus, wenn Sie es verlangen, und nur auf
genau der `https`-Website, für die sie gespeichert wurden. Außerdem kann sie die Zugangsdaten
speichern, die Sie gerade auf einer Seite eingegeben haben, und ein Passwort erzeugen. Sie
bewahrt nichts auf und entsperrt den Tresor nie: Lesen und Schreiben übernimmt der Kern.

Wie Sie die Erweiterung und ihren nativen Host installieren, lesen Sie unter
[Erweiterung installieren](../installer/extension.md). Passkeys haben eine eigene Seite:
[Passkeys](cles-d-acces.md).

## Bevor Sie beginnen { #avant-de-commencer }

- Entsperren Sie den Tresor mit der Anwendung oder mit `hirzla unlock`. Bei gesperrtem Tresor
  zeigt das Fenster der Erweiterung „Le coffre est verrouillé. Ouvrez-le avec l'application ou
  « hirzla unlock », puis rouvrez Hirzla.“ (*Der Tresor ist gesperrt. Entsperren Sie ihn mit der
  Anwendung oder „hirzla unlock“ und öffnen Sie Hirzla dann erneut.*) und eine Schaltfläche
  **Ouvrir Hirzla** (*Hirzla öffnen*).
- **Ouvrir Hirzla** holt das Fenster der Anwendung in den Vordergrund. Die Anwendung wird dadurch
  nicht gestartet: Läuft sie nicht, antwortet die Erweiterung „Ouvrez Hirzla sur ce poste.“
  (*Öffnen Sie Hirzla auf diesem Rechner.*).
- Die Schaltfläche mit dem Vorhängeschloss oben im Fenster (**Verrouiller le coffre**, *Tresor
  sperren*) sperrt alle auf diesem Rechner entsperrten Tresore.

## Zugangsdaten ausfüllen { #remplir-un-identifiant }

1. Rufen Sie die Anmeldeseite der Website auf.
2. Klicken Sie auf das Hirzla-Symbol in der Browserleiste oder drücken Sie ++alt+shift+h++
   (Tastenkombination in den Browsereinstellungen änderbar).
3. Das Fenster zeigt den exakten Ursprung der Seite und „Site vérifié : domaine exact, en https“
   (*Website geprüft: exakte Domain, über https*). Klicken Sie unter **Identifiants pour ce site**
   (*Zugangsdaten für diese Website*) neben dem gewünschten Konto auf **Remplir** (*Ausfüllen*).

Die Erweiterung füllt das Passwort aus und den Benutzernamen, sofern er im selben Formular vor dem
Passwortfeld sichtbar ist. Sie sendet das Formular nicht ab: Sie klicken selbst auf die
Anmeldeschaltfläche. Ohne Ihren Klick wird nie etwas ausgefüllt.

Keine Zugangsdaten für diese Adresse: „Aucun identifiant enregistré pour ce site exact.“ (*Keine
Zugangsdaten für genau diese Website gespeichert.*). Liste zu lang: „D'autres identifiants
existent : utilisez l'application.“ (*Es gibt weitere Zugangsdaten: Verwenden Sie die
Anwendung.*).

### Was angeboten wird { #ce-qui-est-propose }

- Geheimnisse vom Typ **Mot de passe** (*Passwort*), die nicht im Papierkorb liegen und eine
  Webadresse tragen.
- Seit Version 2.2.0 auch die aus **geteilten Schließfächern**, die Sie lesen dürfen
  (Server-Modus). Vorher wurde nur das persönliche Schließfach angeboten.
- Bei mehreren entsperrten Tresoren (seit 2.1.0) die Zugangsdaten jedes entsperrten Tresors,
  jeweils mit „Coffre : alias“ (*Tresor: Alias*) gekennzeichnet. Ein gesperrter Tresor wird nie
  abgefragt: Die Erweiterung weist darauf hin („Coffre verrouillé : …“, *Tresor gesperrt: …*) und
  bietet seine Zugangsdaten nicht an. Siehe [Mehrere Tresore](plusieurs-coffres.md).

## Die Regeln für den Ursprung { #les-regles-de-lorigine }

Diese Regeln schützen vor Phishing: Einer gefälschten Website wird kein Passwort angeboten.

| Regel | Wirkung |
| --- | --- |
| `https` erforderlich | Eine `http`-Seite wird abgelehnt: „Hirzla ne remplit que les pages servies en https.“ (*Hirzla füllt nur über https ausgelieferte Seiten aus.*) |
| Exakter Host | Der Host der Seite muss genau einem der mit dem Geheimnis gespeicherten Hosts entsprechen. Weder Subdomain noch übergeordnete Domain noch `www.`-Variante: `compte.exemple.fr` füllt nicht `exemple.fr` aus und umgekehrt. Ein internationalisierter Name wird in seiner ASCII-Form verglichen. |
| Port | Der Port wird nicht berücksichtigt: `https://exemple.fr:8443` und `https://exemple.fr` sind dieselbe Website. |
| Erneut gelesener Ursprung | Der beim Öffnen des Fensters gelesene Ursprung wird unmittelbar vor dem Ausfüllen erneut gelesen. Hat sich die Seite inzwischen geändert: „La page a changé entre-temps. Rouvrez Hirzla sur la page voulue.“ (*Die Seite hat sich inzwischen geändert. Öffnen Sie Hirzla erneut auf der gewünschten Seite.*) |
| Hauptdokument | Nur das Hauptdokument der Seite wird ausgefüllt, nie ein Frame (`iframe`) oder eine geschlossene Komponente (Shadow DOM): „Remplissage refusé : seul le document principal de la page est rempli.“ (*Ausfüllen abgelehnt: Nur das Hauptdokument der Seite wird ausgefüllt.*) |
| Sichtbares Feld | Das Passwortfeld muss angezeigt, ausreichend deckend, mindestens 8 × 8 Pixel groß und nicht verdeckt sein, sonst: „Remplissage refusé : le champ de mot de passe est masqué ou recouvert.“ (*Ausfüllen abgelehnt: Das Passwortfeld ist ausgeblendet oder verdeckt.*) |

Damit ein Geheimnis auf einer Website angeboten wird, tragen Sie in der Anwendung die exakte
Adresse in das Feld **Adresses web (une par ligne)** (*Webadressen (eine pro Zeile)*) des
Geheimnisses ein. Siehe [Geheimnisse verwalten](secrets.md).

## Zugangsdaten speichern { #enregistrer-un-identifiant }

1. Geben Sie Benutzername und Passwort auf der Seite ein, ohne das Formular schon abzusenden.
2. Öffnen Sie das Fenster der Erweiterung und klicken Sie auf **Enregistrer l'identifiant saisi**
   (*Eingegebene Zugangsdaten speichern*).
3. Das Formular **Nouvel identifiant** (*Neue Zugangsdaten*) übernimmt die Eingabe der Seite.
   Prüfen Sie **Titre** (*Titel*) und **Identifiant** (*Benutzername*). Wählen Sie bei mehreren
   entsperrten Tresoren den **Coffre** (*Tresor*).
4. Klicken Sie auf **Enregistrer** (*Speichern*). Die Erweiterung meldet „Identifiant
   enregistré.“ (*Zugangsdaten gespeichert.*).

Der Text des Formulars erinnert daran, dass das Passwort nur für den angezeigten Ursprung
gespeichert wird. In Version 2.2.0 landen die Zugangsdaten im persönlichen Schließfach des
gewählten Tresors, in der obersten Ebene. Ohne Wahl eines Tresors landen sie im Standardtresor,
falls er entsperrt ist, sonst im ersten entsperrten Tresor.

- Bereits vorhandene Zugangsdaten für diese Website mit demselben Benutzernamen werden nie
  ersetzt: „Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans
  l'application.“ (*Für diese Website gibt es bereits Zugangsdaten mit diesem Namen. Bearbeiten
  Sie sie in der Anwendung.*).
- Die Erweiterung erkennt das Absenden eines Formulars nicht: Sie schlägt von sich aus nichts
  vor, Sie klicken selbst auf **Enregistrer l'identifiant saisi**.

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).

Im Entwicklungszweig erhält das Formular **Nouvel identifiant** zwei Listen, **Casier**
(*Schließfach*) und **Dossier** (*Ordner*; mit der Option „Racine du casier“, *Oberste Ebene des
Schließfachs*). Sie bieten die Schließfächer an, in die Sie schreiben dürfen, einschließlich eines
geteilten Schließfachs, in dem Ihre Rolle Bearbeiter oder höher ist. Mit einem älteren Kern
erscheinen die Listen nicht, und die Zugangsdaten landen im persönlichen Schließfach.

## Passwort erzeugen { #generer-un-mot-de-passe }

Die Karte **Générateur** (*Generator*) im Fenster lässt den Kern ein Passwort erzeugen:

1. Stellen Sie die **Longueur** (*Länge*; 8 bis 128, standardmäßig 20) und das Kästchen
   **Symboles** (*Symbole*; standardmäßig aktiviert) ein.
2. Klicken Sie auf **Générer** (*Generieren*).
3. Klicken Sie auf einer Registrierungs- oder Passwortänderungsseite auf **Utiliser sur cette
   page** (*Auf dieser Seite verwenden*). In Version 2.2.0 füllt die Erweiterung die Felder für
   das neue Passwort auf der Seite aus und öffnet dann das Formular **Nouvel identifiant**, um es
   zu speichern.

Dieser Generator hat weder Modi noch Profile. Für eine Passphrase, eine PIN oder ein Profil
verwenden Sie den [Generator der Anwendung](generateur.md).

!!! info "Nächste Version"
    Im Entwicklungszweig verfügbar, noch nicht in einer veröffentlichten Version (2.2.0).

Im Entwicklungszweig öffnet **Utiliser sur cette page** zuerst das Formular („Le mot de passe
généré sera enregistré, puis rempli dans la page, pour …“, *Das erzeugte Passwort wird
gespeichert und dann auf der Seite ausgefüllt, für …*) mit der Schaltfläche **Enregistrer et
remplir** (*Speichern und ausfüllen*). Das Passwort wird im Tresor gespeichert, bevor es
ausgefüllt wird: Es kann nicht mehr verloren gehen, wenn die Seite geschlossen wird. Die
Erweiterung meldet danach „Identifiant enregistré et rempli dans la page.“ (*Zugangsdaten
gespeichert und auf der Seite ausgefüllt.*).

## Fehlermeldungen { #messages-derreur }

| Meldung | Was tun |
| --- | --- |
| „L'hôte Hirzla n'est pas installé pour ce navigateur…“ (*Der Hirzla-Host ist für diesen Browser nicht installiert …*) | Das Manifest des nativen Hosts fehlt: siehe [Erweiterung installieren](../installer/extension.md). |
| „Le noyau Hirzla n'est pas démarré…“ (*Der Hirzla-Kern ist nicht gestartet …*) | Entsperren Sie den Tresor mit der Anwendung oder mit `hirzla unlock`. |
| „Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.“ (*Der lauschende Prozess ist nicht der erwartete Hirzla-Kern: Verbindung abgelehnt.*) | Ein anderes Programm gibt sich als Kern aus. Beenden Sie Hirzla und installieren Sie es aus einer geprüften Quelle neu. |
| „Aucun champ de mot de passe visible sur cette page.“ (*Kein sichtbares Passwortfeld auf dieser Seite.*) | Öffnen Sie das Anmeldeformular der Website und versuchen Sie es erneut. |
| „Saisissez d'abord un mot de passe dans la page.“ (*Geben Sie zuerst ein Passwort auf der Seite ein.*) | Für **Enregistrer l'identifiant saisi** muss die Seite das eingetippte Passwort enthalten. |
| „Ce coffre n'est plus inscrit sur ce poste. Rouvrez Hirzla.“ (*Dieser Tresor ist auf diesem Rechner nicht mehr eingetragen. Öffnen Sie Hirzla erneut.*) | Der Tresor wurde inzwischen entfernt oder gelöscht: Schließen Sie das Fenster und öffnen Sie es erneut. |

## Einschränkungen { #limites }

!!! warning "Einschränkung"
    Die Erweiterung aktualisiert kein vorhandenes Passwort: Bearbeiten Sie es in der Anwendung.
    Sie gibt keine TOTP-Codes ein, füllt weder Frames noch `http`-Seiten aus und merkt sich beim
    Ausfüllen keine neue Adresse (ADR 0092). Sie ist in keinem Store veröffentlicht (Firefox
    Add-ons, Chrome Web Store): Sie wird von Hand installiert.
