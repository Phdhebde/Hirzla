---
title: Ihre Geräte
description: Rechner zu Ihrem Hirzla-Konto im Server-Modus hinzufügen, verlorenes oder gestohlenes Gerät widerrufen und danach die richtigen Passwörter ändern.
---

# Ihre Geräte

Im Server-Modus kann Ihr Konto mehrere Geräte umfassen: Jedes erhält Ihre geteilten
Schließfächer, mit eigenem Tresor und eigenem Master-Passwort. Die Karte **Serveur › Vos
appareils** (*Server › Ihre Geräte*) listet sie auf und ermöglicht es, ein verlorenes,
gestohlenes oder gelöschtes Gerät zu widerrufen. Diese Funktionen sind seit Version 2.1.0
verfügbar, ebenso wie die Geräteregistrierung (ADR 0081, angekündigt in den
Versionshinweisen zu 2.0.0, die nicht veröffentlicht wurde).

## Bestätigungsgerät { #appareil-de-certification }

Der Arbeitsplatz, der dem Server als erster beigetreten ist, besitzt Ihren
**Mitgliedsschlüssel**: Er ist ein **Bestätigungsgerät**. Nur er kann Ihrem Konto ein Gerät
hinzufügen und ein Gerät widerrufen. Ein später hinzugefügtes Gerät ist **nie**
Bestätigungsgerät: Es liest und schreibt in Ihren geteilten Schließfächern, kann aber weder
registrieren noch widerrufen.

## Die Liste Ihrer Geräte { #la-liste-de-vos-appareils }

**Serveur › Vos appareils** zeigt die auf Ihren Namen registrierten Geräte, so wie dieser
Arbeitsplatz sie seit der letzten Synchronisierung kennt:

- „Ce poste“ (*Dieser Arbeitsplatz*) zuerst, dann „Appareil“ (*Gerät*), gefolgt vom Anfang
  seiner Kennung;
- der **Code**, den das Gerät anzeigte, als es Ihrem Konto beitrat (20 Zeichen in
  Fünfergruppen): An ihm erkennen Sie ein Telefon oder einen Arbeitsplatz wieder;
- das Datum der Registrierung, dann die Anzahl der Schließfächer, die es liest, oder „révoqué“
  (*widerrufen*);
- eine Schaltfläche **Révoquer** (*Widerrufen*) für jedes andere aktive Gerät.

![Karte „Vos appareils“: dieser Arbeitsplatz, dann ein weiteres aktives Gerät](/assets/captures/vos-appareils-clair.webp){ .capture width="1296" height="732" loading="lazy" }

Per Kommandozeile: `hirzla appareil liste`.

## Ein Gerät hinzufügen { #ajouter-un-appareil }

In Version 2.2.0 ist das hinzuzufügende Gerät ein **Arbeitsplatz**, auf dem Sie die
**Kommandozeile** verwenden. Die Desktop-Anwendung kann ein neues Gerät bestätigen, aber nicht
selbst das neue Gerät sein: Ihr erster Start bietet nur an, einen Tresor anzulegen.

Sie benötigen: den Einladungslink des Servers (denselben wie zum Beitreten), Ihr
Bestätigungsgerät in Reichweite und mindestens **ein geteiltes Schließfach** in Ihrem Konto.

**Auf dem neuen Arbeitsplatz** (N):

1. Führen Sie `hirzla coffres enroler ALIAS LIEN` in einem Terminal aus (ALIAS ist der lokale
   Name des neuen Tresors, LIEN der Link `hirzla-invitation:…` oder `@fichier`).
2. Der Befehl zeigt einen 20-stelligen **Kontrollcode** an und wartet dann höchstens 10 Minuten.

**Auf dem Bestätigungsgerät** (E), in der Anwendung:

3. Öffnen Sie **Serveur › Ajouter un appareil** (*Server › Gerät hinzufügen*).
4. Geben Sie den Code in **Code affiché par l'appareil** (*Vom Gerät angezeigter Code*) ein und
   klicken Sie auf **Chercher l'appareil** (*Gerät suchen*).
5. Die Anwendung zeigt den **Empreinte de votre clé de membre** (*Fingerabdruck Ihres
   Mitgliedsschlüssels*) an. Vergleichen Sie ihn Zeichen für Zeichen mit dem, den der neue
   Arbeitsplatz anzeigt. Sind sie identisch, klicken Sie auf **Les empreintes sont identiques :
   ajouter** (*Die Fingerabdrücke sind identisch: hinzufügen*); andernfalls auf **Annuler**
   (*Abbrechen*): Jemand schaltet sich dazwischen.
6. Die Anwendung zeigt „Appareil certifié. Terminez sur l'appareil (mot de passe maître) ; ce
   poste attend…“ (*Gerät bestätigt. Schließen Sie auf dem Gerät ab (Master-Passwort); dieser
   Arbeitsplatz wartet…*) an.

**Wieder auf dem neuen Arbeitsplatz**:

7. Tippen Sie `oui`, wenn die Fingerabdrücke identisch sind.
8. Wählen Sie das **Master-Passwort** dieses neuen Tresors (zweimal). Es gilt nur für dieses
   Gerät.
9. Der Befehl antwortet „Appareil enrôlé : le coffre est rattaché à votre compte et
   synchronisé.“ (*Gerät registriert: Der Tresor ist an Ihr Konto angebunden und
   synchronisiert.*). Das Bestätigungsgerät meldet „Appareil ajouté à N casier(s) partagé(s).“
   (*Gerät zu N geteilten Schließfach/Schließfächern hinzugefügt.*).

Per Kommandozeile erledigt das Bestätigungsgerät die Schritte 3 bis 6 mit
`hirzla appareil ajouter CODE`, und `hirzla serveur invitation` zeigt den Link an (in einem
Terminal mit QR-Code). Die Schaltfläche **Afficher le lien d'invitation en code QR**
(*Einladungslink als QR-Code anzeigen*) der Anwendung tut dasselbe.

!!! warning "Einschränkung"
    - Das neue Gerät erhält Ihre **geteilten Schließfächer**, nicht das persönliche Schließfach
      des Bestätigungsgeräts: Jedes Gerät hat sein eigenes.
    - Das Zeitfenster beträgt **10 Minuten**. Danach: „L'appareil ne s'est pas présenté en
      10 minutes : recommencez.“ (*Das Gerät hat sich nicht innerhalb von 10 Minuten gemeldet:
      Beginnen Sie von vorn.*)
    - Ohne geteiltes Schließfach in Ihrem Konto wird das Hinzufügen abgelehnt. Legen Sie zuerst
      ein geteiltes Schließfach an (siehe [Geteilte Schließfächer und Rollen](casiers-partages.md)).
    - Ein Server in Version 1.x lehnt die Geräteregistrierung ab: „Ce serveur ne permet pas encore
      l'enrôlement“ (*Dieser Server unterstützt die Geräteregistrierung noch nicht*).

!!! note "In Entwicklung"
    Nicht in den veröffentlichten Dateien: die Anwendungen für Android und iOS, deren Bildschirm
    „Rejoindre mon compte“ (*Meinem Konto beitreten*) die Rolle des neuen Geräts übernimmt. Die
    Karte **Ajouter un appareil** spricht bereits von einem Telefon; in Version 2.2.0 kann nur
    ein Arbeitsplatz mit der Kommandozeile Ihrem Konto beitreten. Siehe
    [Telefone](../installer/telephones.md).

## Ein Gerät widerrufen { #revoquer-un-appareil }

1. Öffnen Sie auf einem **Bestätigungsgerät** **Serveur › Vos appareils** und synchronisieren
   Sie.
2. Erkennen Sie das Gerät an seinem Code und klicken Sie in seiner Zeile auf **Révoquer**.
3. Lesen Sie die Bestätigung **Révoquer cet appareil ?** (*Dieses Gerät widerrufen?*) und
   klicken Sie auf **Révoquer**.
4. Die Anwendung meldet „Appareil révoqué dans N casier(s). Leur clé a tourné.“ (*Gerät in N
   Schließfach/Schließfächern widerrufen. Ihr Schlüssel wurde gewechselt.*) und zeigt die Liste
   der **secrets à changer** (*zu ändernde Geheimnisse*) an.

![„Vos appareils“ nach einem Widerruf: widerrufene Geräte und Liste der zu ändernden Geheimnisse](/assets/captures/appareil-revoque-clair.webp){ .capture width="1296" height="1308" loading="lazy" }

Was der Widerruf bewirkt:

- Er wird mit Ihrem Mitgliedsschlüssel signiert und in jedem Schließfach veröffentlicht, in dem
  das Gerät eingetragen ist;
- der Schlüssel jedes dieser Schließfächer **wird gewechselt**: Das Gerät liest die neuen
  Versionen nicht mehr;
- er wird in das Transparenzprotokoll der Schlüssel eingetragen, auch wenn das Gerät in keinem
  Schließfach eingetragen ist;
- er ist **endgültig**: Ein widerrufenes Gerät kommt nicht zurück. Um es wiederzuverwenden,
  fügen Sie es als neues Gerät hinzu.

Auf einem Gerät, das kein Bestätigungsgerät ist: „Ce poste ne détient pas votre clé de membre.
Révoquez l'appareil depuis un appareil de certification.“ (*Dieser Arbeitsplatz besitzt Ihren
Mitgliedsschlüssel nicht. Widerrufen Sie das Gerät von einem Bestätigungsgerät aus.*)

Per Kommandozeile: `hirzla appareil revoquer APPAREIL` (Bestätigung mit `oui` oder `--oui` ohne
Terminal).

### Die zu ändernden Geheimnisse { #les-secrets-a-changer }

Nach dem Widerruf listet der Hinweiskasten die Geheimnisse der Schließfächer auf, die das Gerät
lesen konnte: „L'appareil révoqué ne recevra plus rien. Ce qu'il lisait déjà, il a pu le
copier : changez ces mots de passe sur leurs sites ou leurs machines, puis mettez-les à jour
ici.“ (*Das widerrufene Gerät erhält nichts mehr. Was es bereits lesen konnte, kann es kopiert
haben: Ändern Sie diese Passwörter auf den jeweiligen Websites oder Rechnern und aktualisieren
Sie sie dann hier.*) Ändern Sie sie, beginnend mit den sensibelsten.

## Löschen beim Widerruf { #effacement-a-la-revocation }

Bei seiner nächsten Verbindung zum Server prüft ein widerrufenes Gerät seinen signierten Widerruf
und **löscht dann seine geteilten Schließfächer** sowie seine Anbindung an den Server. Sein
persönliches Schließfach und sein Tresor bleiben erhalten; es kehrt in den Self-Modus zurück. Die
Anwendung zeigt dort an: „Ce poste a été révoqué depuis un autre de vos appareils. Les casiers
partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce
poste à votre compte comme un nouvel appareil.“ (*Dieser Arbeitsplatz wurde von einem Ihrer
anderen Geräte aus widerrufen. Die geteilten Schließfächer wurden darauf gelöscht; Ihr
persönliches Schließfach bleibt erhalten. Um sie zurückzuerhalten, fügen Sie diesen Arbeitsplatz
Ihrem Konto als neues Gerät hinzu.*)

!!! warning "Einschränkung"
    Das Löschen ist **kooperativ**: Es setzt einen Server in Version 2.1.0 oder höher voraus und
    ein Gerät, das sich mit einer unveränderten Version von Hirzla wieder verbindet. Ein Gerät,
    das offline bleibt oder dessen Software verändert wurde, behält seine Kopie. Was es vorher
    gelesen hat, kann es kopiert haben: Nur das Ändern der Passwörter und der Schlüsselwechsel
    schützen Sie.

## Verlorenes oder gestohlenes Gerät { #appareil-perdu-ou-vole }

1. Widerrufen Sie es sofort von einem anderen Bestätigungsgerät aus (siehe oben). Der Tresor des
   verlorenen Geräts bleibt durch sein Master-Passwort verschlüsselt, aber der Widerruf hindert
   es daran, zu lesen, was danach geschrieben wird.
2. **Ändern Sie die Geheimnisse** aus der nach dem Widerruf angezeigten Liste, auf den
   jeweiligen Websites und Rechnern und dann in Hirzla.
3. Benachrichtigen Sie den Sicherheitsverantwortlichen Ihrer Organisation.

War das verlorene Gerät Ihr **einziges** Bestätigungsgerät, können Sie selbst keine Geräte mehr
widerrufen oder hinzufügen. Bitten Sie die Eigentümer Ihrer geteilten Schließfächer, Sie aus
jedem davon zu entfernen (der Schlüssel wird gewechselt), und klären Sie dann mit dem
Administrator, wie mit Ihrem Konto weiter verfahren wird. Das
[Wiederherstellungskit](../utiliser/recouvrement.md) öffnet den Tresor nur, wenn Sie noch eine
Kopie seiner Datei haben.

!!! warning "Noch nicht verfügbar"
    Spezifiziert (ADR 0084), aber noch nicht programmiert: die Zustimmung eines anderen Ihrer
    Geräte vor jedem Öffnen eines geteilten Schließfachs, die auch ein zusammen mit seinem
    Passwort gestohlenes Gerät schützen würde. Die Wiederherstellung eines Kontos durch
    Treuhänder (`roles.md`) ist in einer Bibliothek programmiert, aber weder in der Anwendung
    noch in der Kommandozeile zugänglich.

## Wenn ein unbekanntes Gerät erscheint { #si-un-appareil-inconnu-apparait }

Das Transparenzprotokoll der Schlüssel meldet „Appareil inconnu inscrit à votre nom“
(*Unbekanntes Gerät auf Ihren Namen registriert*), wenn ein Gerät, das Sie nicht registriert
haben, unter Ihrer Identität eingetragen ist. Die Warnung trägt eine Schaltfläche **Révoquer cet
appareil** (*Dieses Gerät widerrufen*). Widerrufen Sie es, wenn Sie es nicht wiedererkennen, und
benachrichtigen Sie Ihren Sicherheitsverantwortlichen. Siehe
[Warnungen im Server-Modus](alertes.md).
