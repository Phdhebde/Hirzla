---
title: Fehlerbehebung
description: "Fehlerbehebung bei Hirzla: SmartScreen, Gatekeeper, Zugriff vom Kern verweigert, nativer Host nicht gefunden, Touch ID, FIDO2, Server nicht erreichbar."
---

# Fehlerbehebung

Diese Seite hilft Ihnen, häufige Probleme mit Hirzla 2.2.0 anhand der genauen angezeigten
Meldung zu lösen. Die Anwendung ist auf Französisch: Suchen Sie die französische Meldung mit
++ctrl+f++ in Ihrem Browser. Die Meldungen der Befehlszeile sind dieselben, mit kleinem
Anfangsbuchstaben und dem Präfix `hirzla :`.

## Installation { #installation }

### Windows: „Der Computer wurde durch Windows geschützt“ { #windows-windows-a-protege-votre-ordinateur }

Die Installationsprogramme sind nicht mit Authenticode signiert: Windows SmartScreen warnt beim
ersten Start des MSI.

1. Prüfen Sie zuerst die Datei ([Download prüfen](../securite/verifier.md)).
2. Klicken Sie auf **Weitere Informationen** und dann auf **Trotzdem ausführen**.

Die Echtheit der installierten ausführbaren Dateien prüft anschließend der Kern selbst, anhand
des mit dem Herausgeberschlüssel signierten Client-Manifests.

### macOS: Das Paket wird von Gatekeeper blockiert { #macos-le-paquet-est-bloque-par-gatekeeper }

Das Paket `.pkg` ist nicht von Apple signiert. Wenn macOS das Öffnen verweigert:

1. Klicken Sie in der Warnung auf **OK**.
2. Öffnen Sie Systemeinstellungen › Datenschutz & Sicherheit und klicken Sie neben dem
   Hirzla-Paket auf **Trotzdem öffnen**.
3. Starten Sie das Paket erneut.

Sie können es auch über die Befehlszeile installieren:
`sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /`. Je nach macOS-Version reicht
Rechtsklick › **Öffnen** möglicherweise nicht mehr aus. Siehe [Unter macOS installieren](../installer/macos.md).

!!! warning "Einschränkung"
    Installieren Sie Hirzla nicht, indem Sie `Hirzla.app` an einen anderen Ort ziehen: Das Paket
    legt auch das Client-Manifest in `/Library/Application Support/Hirzla/` ab, ohne das der
    Kern den Start verweigert. Nur Macs mit Apple-Chip werden unterstützt.

### Linux: fehlende Abhängigkeiten { #linux-dependances-manquantes }

Das deb-Paket benötigt `libudev1`, `libayatana-appindicator3-1`, `libwebkit2gtk-4.1-0` und
`libgtk-3-0`; erforderlich ist glibc 2.34 oder neuer. Installieren Sie die Datei mit
`sudo apt install ./Hirzla_2.2.0_amd64.deb` (oder `dnf install` für das rpm), das die
Abhängigkeiten auflöst. Auf einer zu alten Distribution verwenden Sie das Archiv der
Befehlszeile. Siehe [Unter Linux installieren](../installer/linux.md).

## Start und Kern { #demarrage-et-noyau }

| Meldung | Ursache | Was tun |
| --- | --- | --- |
| „Accès refusé : cette application n'est pas autorisée à parler au noyau. Si Hirzla vient d'être mis à jour, le noyau de la version précédente tourne encore : fermez votre session ou redémarrez le poste. Sinon, réinstallez Hirzla.“ (*Zugriff verweigert: Diese Anwendung darf nicht mit dem Kern kommunizieren. Wenn Hirzla gerade aktualisiert wurde, läuft der Kern der vorherigen Version noch: Melden Sie sich ab oder starten Sie den Arbeitsplatz neu. Andernfalls installieren Sie Hirzla neu.*) | Direkt nach einem Update läuft der alte Kern noch; oder eine ausführbare Datei wurde verschoben, ersetzt oder mit einer anderen Version vermischt | Melden Sie sich ab oder starten Sie neu. Bleibt die Meldung bestehen, installieren Sie Hirzla aus einer geprüften Datei neu. |
| „Le noyau Hirzla ne répond pas et n'a pas pu être démarré.“ (*Der Hirzla-Kern antwortet nicht und konnte nicht gestartet werden.*) (Bildschirm „Le noyau ne répond pas“ (*Der Kern antwortet nicht*)) | `hirzla-core` fehlt oder wurde beim Start abgewiesen | Klicken Sie auf **Réessayer** (*Erneut versuchen*). Andernfalls neu installieren: Der Kern muss im selben Ordner wie die Anwendung liegen. |
| „Le processus à l'écoute n'est pas le noyau Hirzla attendu, ou son point de connexion n'est pas réservé à votre compte. Rien ne lui a été envoyé.“ (*Der lauschende Prozess ist nicht der erwartete Hirzla-Kern, oder sein Verbindungspunkt ist nicht Ihrem Konto vorbehalten. Es wurde nichts an ihn gesendet.*) | Der Kern entspricht nicht dem Client-Manifest, oder ein anderer Prozess belegt seinen Verbindungspunkt | Installieren Sie aus einer geprüften Datei neu. Tritt das Problem erneut auf, behandeln Sie es als Sicherheitsvorfall. |
| `hirzla : la signature du noyau n'est pas reconnue (éditeur différent ou manifeste des clients non conforme) : connexion refusée, rien n'a été envoyé.` | Der benachbarte Kern ist nicht mit demselben Herausgeberschlüssel signiert | Vermischen Sie keine ausführbaren Dateien unterschiedlicher Versionen oder Herkunft. Installieren Sie neu. |
| „Le noyau ne prend pas en charge cette version de l'application.“ (*Der Kern unterstützt diese Version der Anwendung nicht.*) | Anwendung und Kern haben unterschiedliche Versionen | Installieren Sie dieselbe Version aller Komponenten neu. |
| „La connexion au noyau a été perdue. Redémarrez l'application pour la rétablir.“ (*Die Verbindung zum Kern wurde unterbrochen. Starten Sie die Anwendung neu, um sie wiederherzustellen.*) | Der Kern wurde beendet | Starten Sie die Anwendung neu. |
| „Le fichier de ce coffre est introuvable à l'emplacement inscrit.“ (*Die Datei dieses Tresors wurde am eingetragenen Speicherort nicht gefunden.*) | Die Tresordatei wurde verschoben oder gelöscht | Legen Sie die Datei wieder an ihren Platz oder stellen Sie eine Sicherung wieder her. |

## Den Tresor öffnen { #ouvrir-le-coffre }

| Meldung | Was tun |
| --- | --- |
| „Déverrouillage refusé : mot de passe incorrect, ou coffre altéré.“ (*Entsperren verweigert: falsches Passwort oder veränderter Tresor.*) | Prüfen Sie die Tastaturbelegung und den Hinweis „Verrouillage des majuscules activé.“ (*Feststelltaste aktiviert.*). |
| „Trop d'essais. Réessayez dans N s.“ (*Zu viele Versuche. Versuchen Sie es in N s erneut.*) | Nach drei Fehlversuchen erzwingt der Kern eine zunehmende Wartezeit von bis zu 300 Sekunden. Die Schaltfläche **Ouvrir** (*Öffnen*) zeigt den Countdown an. |
| „Le coffre a été verrouillé : inactivité, mise en veille ou verrouillage de la session.“ (*Der Tresor wurde gesperrt: Inaktivität, Ruhezustand oder Sperren der Sitzung.*) | Normales Verhalten; die Fristen stellen Sie unter Réglages › Sécurité › Coffre (*Einstellungen › Sicherheit › Tresor*) ein. |
| „Le coffre est corrompu ou a été modifié.“ (*Der Tresor ist beschädigt oder wurde verändert.*) | Verändern Sie die Datei nicht; stellen Sie eine Sicherung wieder her. |

Passwort vergessen: Nur das [Wiederherstellungskit](../utiliser/recouvrement.md) öffnet den
Tresor wieder, über den Link **Mot de passe perdu ? Ouvrir avec le kit de recouvrement**
(*Passwort verloren? Mit dem Wiederherstellungskit öffnen*). Ohne Kit kann niemand den Tresor
wieder öffnen.

## Windows Hello, Touch ID, FIDO2-Schlüssel { #windows-hello-touch-id-cle-fido2 }

| Meldung oder Symptom | Was tun |
| --- | --- |
| „Windows Hello et Touch ID sont désactivés par défaut. Autorisez-les dans Réglages › Déverrouillage, après avoir lu l'avertissement.“ (*Windows Hello und Touch ID sind standardmäßig deaktiviert. Erlauben Sie sie unter Einstellungen › Entsperren, nachdem Sie den Warnhinweis gelesen haben.*) | Öffnen Sie Réglages › Sécurité › Déverrouillage (*Einstellungen › Sicherheit › Entsperren*), aktivieren Sie **Autoriser Windows Hello / Touch ID** (*Windows Hello / Touch ID erlauben*), lesen Sie den Post-Quanten-Warnhinweis und bestätigen Sie. |
| Touch ID wird immer abgewiesen, ohne Abfrage des Fingerabdrucks | Fehler der Version 1.1.0, behoben in 1.1.1. Aktualisieren Sie; bereits hinzugefügte Methoden bleiben gültig. |
| Unter Windows 11 schlägt das Hinzufügen eines FIDO2-Schlüssels mit der Meldung fehl, dass bei der Verbindung mit Ihrem Passkey ein Problem aufgetreten ist | Fehler der Versionen 1.1.0 und 1.1.1, behoben in 1.1.2. Aktualisieren Sie. |
| „Cette méthode n'est pas disponible sur ce poste : matériel absent, système trop ancien ou prise en charge non incluse.“ (*Diese Methode ist auf diesem Arbeitsplatz nicht verfügbar: Hardware fehlt, System zu alt oder Unterstützung nicht enthalten.*) | Die Hardware wird nicht erkannt. Ein FIDO2-Schlüssel muss die Erweiterung `hmac-secret` unterstützen. |
| „La clé matérielle n'existe plus ou ne correspond plus (réinitialisée, empreintes modifiées, autre clé présentée). Ouvrez le coffre avec le mot de passe maître, retirez cette méthode puis ajoutez-la de nouveau.“ (*Der Hardwareschlüssel existiert nicht mehr oder passt nicht mehr (zurückgesetzt, Fingerabdrücke geändert, anderer Schlüssel vorgelegt). Öffnen Sie den Tresor mit dem Master-Passwort, entfernen Sie diese Methode und fügen Sie sie erneut hinzu.*) | Folgen Sie der Meldung. Wenn Sie Ihre Touch-ID-Fingerabdrücke ändern oder Windows Hello zurücksetzen, wird die Methode ungültig. |
| „Code PIN de la clé de sécurité requis ou incorrect.“ (*PIN des Sicherheitsschlüssels erforderlich oder falsch.*) | Geben Sie die PIN des Schlüssels in **Code PIN de la clé de sécurité** (*PIN des Sicherheitsschlüssels*) ein. |
| „La clé de sécurité est bloquée après trop de codes PIN erronés. Ouvrez le coffre avec le mot de passe maître.“ (*Der Sicherheitsschlüssel ist nach zu vielen falschen PINs gesperrt. Öffnen Sie den Tresor mit dem Master-Passwort.*) | Öffnen Sie mit dem Passwort; entsperren oder setzen Sie den Schlüssel mit dem Werkzeug seines Herstellers zurück und fügen Sie ihn dann erneut hinzu. |
| Beim Öffnen wird nur eine Hardwaremethode angeboten | Der Bildschirm bietet die erste auf diesem Arbeitsplatz nutzbare Methode an. Die anderen bleiben gültig. |
| Ein an den Arbeitsplatz gebundener Tresor wird unter Réglages › Sécurité › Déverrouillage als „Méthode inconnue“ (*Unbekannte Methode*) angezeigt | Einschränkung der Anwendung 2.2.0: Der gebundene Tresor wird über die Befehlszeile verwaltet (`hirzla methods`). Er lässt sich normal mit dem Master-Passwort öffnen. Behoben in der nächsten Version. |

In allen Fällen öffnet das Master-Passwort den Tresor immer.

## Browsererweiterung { #extension-de-navigateur }

| Meldung | Was tun |
| --- | --- |
| „L'hôte Hirzla n'est pas installé pour ce navigateur. Voir la notice d'installation de l'extension.“ (*Der Hirzla-Host ist für diesen Browser nicht installiert. Siehe die Installationsanleitung der Erweiterung.*) | Das Manifest des nativen Hosts fehlt oder ist falsch. Siehe unten. |
| „Le noyau Hirzla n'est pas démarré. Ouvrez le coffre avec l'application ou « hirzla unlock ».“ (*Der Hirzla-Kern ist nicht gestartet. Öffnen Sie den Tresor mit der Anwendung oder „hirzla unlock“.*) | Öffnen Sie Ihren Tresor. |
| „Le coffre est verrouillé. Ouvrez-le avec l'application ou « hirzla unlock », puis rouvrez Hirzla.“ (*Der Tresor ist gesperrt. Öffnen Sie ihn mit der Anwendung oder „hirzla unlock“ und öffnen Sie Hirzla dann erneut.*) | Die Erweiterung öffnet den Tresor nie: Öffnen Sie ihn in der Anwendung und öffnen Sie dann die Erweiterung erneut. |
| „Ouvrez Hirzla sur ce poste.“ (*Öffnen Sie Hirzla auf diesem Arbeitsplatz.*) | Die Schaltfläche **Ouvrir Hirzla** (*Hirzla öffnen*) holt das Anwendungsfenster in den Vordergrund, startet die Anwendung aber nicht. Starten Sie die Anwendung. |
| „Aucun identifiant enregistré pour ce site exact.“ (*Keine Zugangsdaten für genau diese Website gespeichert.*) | Die gespeicherte Adresse muss genau denselben Hostnamen wie die Seite haben: keine Subdomain, keine übergeordnete Domain, kein „www.“ mehr oder weniger. Korrigieren Sie die Adressen des Geheimnisses. |
| „Hirzla ne remplit que les pages servies en https.“ (*Hirzla füllt nur Seiten aus, die über https ausgeliefert werden.*) | Gewolltes Verhalten: Keine Seite über `http` wird ausgefüllt. |
| „Remplissage refusé : le champ de mot de passe est masqué ou recouvert.“ (*Ausfüllen verweigert: Das Passwortfeld ist ausgeblendet oder verdeckt.*) | Das Feld muss sichtbar sein; scrollen Sie die Seite oder schließen Sie das Fenster, das es verdeckt. |
| „Remplissage refusé : seul le document principal de la page est rempli.“ (*Ausfüllen verweigert: Nur das Hauptdokument der Seite wird ausgefüllt.*) | Das Formular befindet sich in einem eingebetteten Frame: Hirzla füllt es nicht aus. Kopieren Sie das Passwort aus der Anwendung. |
| „Le processus à l'écoute n'est pas le noyau Hirzla attendu : connexion refusée.“ (*Der lauschende Prozess ist nicht der erwartete Hirzla-Kern: Verbindung verweigert.*) | Siehe den Abschnitt Start und Kern. |
| „Un identifiant avec ce nom existe déjà pour ce site. Modifiez-le dans l'application.“ (*Für diese Website gibt es bereits Zugangsdaten mit diesem Namen. Bearbeiten Sie sie in der Anwendung.*) | Die Erweiterung ersetzt nie vorhandene Zugangsdaten. |
| Die Erweiterung ist nach dem Neustart von Firefox verschwunden | Sie ist als temporäres Add-on geladen: Laden Sie sie über `about:debugging` neu. Ein von Mozilla signiertes Paket gibt es noch nicht. |

### Der native Host wird nicht gefunden { #lhote-natif-est-introuvable }

Kein Installationsprogramm legt das Manifest des nativen Hosts ab: Das müssen Sie von Hand
erledigen. Prüfen Sie:

1. Die Datei heißt `hirzla.native_host.json` und liegt im Ordner des betreffenden Browsers
   (unter Windows: Der Registrierungsschlüssel
   `HKCU\Software\…\NativeMessagingHosts\hirzla.native_host` verweist auf sie).
2. Ihr Feld `path` ist der absolute Pfad von `hirzla-native-host`: `C:\Program Files\Hirzla\hirzla-native-host.exe`,
   `/usr/bin/hirzla-native-host` oder `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host`.
3. Für Chromium, Chrome, Edge oder Brave enthält `allowed_origins` die aktuelle ID der
   Erweiterung (`chrome://extensions`). Diese ID hängt vom Ordner ab, aus dem die Erweiterung
   geladen wurde: Hat sie sich geändert, aktualisieren Sie das Manifest.
4. Für Firefox enthält `allowed_extensions` den Eintrag `extension@hirzla.invalid`.
5. Ein als Snap oder Flatpak installierter Browser kann den nativen Host in der Regel nicht
   starten: Verwenden Sie ein deb- oder rpm-Paket oder das Paket des Browserherstellers.
6. `hirzla-native-host` muss im selben Ordner wie `hirzla-core` bleiben.

Die genauen Ordner für jeden Browser finden Sie unter [Die Erweiterung installieren](../installer/extension.md).

## Server-Modus { #mode-serveur }

| Meldung | Ursache | Was tun |
| --- | --- | --- |
| „Serveur injoignable, ou connexion sécurisée impossible. Vérifiez l'adresse et le réseau, puis réessayez. Vos secrets restent disponibles sur ce poste.“ (*Server nicht erreichbar oder sichere Verbindung nicht möglich. Prüfen Sie die Adresse und das Netzwerk und versuchen Sie es erneut. Ihre Geheimnisse bleiben auf diesem Arbeitsplatz verfügbar.*) | Falsche Adresse oder falscher Port (standardmäßig 7443), Firewall, Serverzertifikat, das den verwendeten Namen nicht abdeckt, falsche Zertifizierungsstelle oder Server gestoppt | Prüfen Sie Adresse und Netzwerk. Ein neu gestarteter Server bleibt versiegelt, bis seine Treuhänder ihn entsiegelt haben: Benachrichtigen Sie den Administrator, wenn das andauert. |
| „L'empreinte du serveur n'est pas encore confirmée : rien n'est envoyé au serveur avant. Comparez-la avec celle que vous a transmise l'administrateur, puis confirmez-la.“ (*Der Fingerabdruck des Servers ist noch nicht bestätigt: Vorher wird nichts an den Server gesendet. Vergleichen Sie ihn mit dem, den Ihnen der Administrator übermittelt hat, und bestätigen Sie ihn dann.*) | Normaler Schritt beim Anbinden | Übertragen Sie den vom Administrator übermittelten Fingerabdruck, auf einem anderen Weg als über das Netzwerk. |
| „Empreinte inattendue : elle ne correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose peut-être entre vous et le serveur.“ (*Unerwarteter Fingerabdruck: Er passt nicht zum vorgelegten Schlüssel. Es wurde nichts gespeichert oder gesendet. Prüfen Sie den Fingerabdruck über einen anderen Kanal bei seinem Inhaber; ist er korrekt, schaltet sich möglicherweise jemand zwischen Sie und den Server.*) | Tippfehler oder Abfangen | Prüfen Sie den Fingerabdruck mündlich nach. Ist er korrekt, machen Sie nicht weiter und benachrichtigen Sie Ihr Sicherheitsteam. |
| „Lien d'invitation non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez l'adresse, l'autorité et l'empreinte séparément.“ (*Einladungslink ungültig oder verändert. Fordern Sie ihn erneut beim Administrator des Servers an, oder geben Sie Adresse, Zertifizierungsstelle und Fingerabdruck getrennt ein.*) | Link abgeschnitten oder verändert | Folgen Sie der Meldung. |
| „Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos appareils, c'est définitif : il ne recevra plus rien.“ (*Der Server weist diesen Arbeitsplatz ab. Wenn Ihr Konto noch nicht existiert, übermitteln Sie Ihre Identität an seinen Administrator und synchronisieren Sie dann. Wenn dieser Arbeitsplatz von einem Ihrer anderen Geräte aus widerrufen wurde, ist das endgültig: Er erhält nichts mehr.*) | Konto noch nicht angelegt, oder Arbeitsplatz widerrufen | Übermitteln Sie Ihre Identität an den Administrator, oder fügen Sie diesen Arbeitsplatz als neues Gerät hinzu. |
| „Ce poste a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte comme un nouvel appareil.“ (*Dieser Arbeitsplatz wurde von einem Ihrer anderen Geräte aus widerrufen. Die geteilten Schließfächer wurden darauf gelöscht; Ihr persönliches Schließfach bleibt erhalten. Um sie zurückzuerhalten, fügen Sie diesen Arbeitsplatz Ihrem Konto als neues Gerät hinzu.*) | Widerruf empfangen und geprüft | Siehe [Ihre Geräte](../equipe/appareils.md). |
| „Accès perdu : le serveur ne vous sert plus ce casier. Demandez l'accès à son propriétaire.“ (*Zugriff verloren: Der Server stellt Ihnen dieses Schließfach nicht mehr bereit. Bitten Sie seinen Eigentümer um Zugriff.*) | Sie wurden aus dem Schließfach entfernt | Bitten Sie den Eigentümer um Zugriff. |
| „Registre des clés suspect : la clé de ce membre n'est pas prouvée par le registre de transparence, ou le serveur présente un registre incohérent. Le partage est suspendu. Prévenez votre administrateur de sécurité.“ (*Schlüsselprotokoll verdächtig: Der Schlüssel dieses Mitglieds ist durch das Transparenzprotokoll nicht belegt, oder der Server legt ein inkonsistentes Protokoll vor. Das Teilen ist ausgesetzt. Benachrichtigen Sie Ihren Sicherheitsverantwortlichen.*) (Banner „Registre suspect : partage suspendu“ (*Protokoll verdächtig: Teilen ausgesetzt*)) | Das vom Server vorgelegte Transparenzprotokoll ist inkonsistent, oder ein Schlüssel ist darin nicht belegt | Ihre Schließfächer bleiben lesbar und bearbeitbar, aber neues Teilen ist nicht möglich. Der Zustand wird nicht von selbst wieder gesund: Benachrichtigen Sie Ihren Sicherheitsverantwortlichen. |
| „Écritures gelées dans ce casier : une révocation annoncée par le registre des clés n'a pas été reçue depuis plus d'une heure. Synchronisez ; si le gel persiste, prévenez votre administrateur de sécurité. La lecture reste possible.“ (*Schreibvorgänge in diesem Schließfach eingefroren: Ein vom Schlüsselprotokoll angekündigter Widerruf ist seit mehr als einer Stunde nicht eingetroffen. Synchronisieren Sie; hält das Einfrieren an, benachrichtigen Sie Ihren Sicherheitsverantwortlichen. Lesen bleibt möglich.*) | Ein angekündigter Widerruf fehlt | Synchronisieren Sie. Das Einfrieren hebt sich von selbst auf, sobald der Widerruf eintrifft. |
| „Accès refusé : votre rôle dans ce casier ne permet pas cette action, ou elle exige l'accord de plusieurs propriétaires.“ (*Zugriff verweigert: Ihre Rolle in diesem Schließfach erlaubt diese Aktion nicht, oder sie erfordert die Zustimmung mehrerer Eigentümer.*) | Unzureichende Rolle, oder Quorum erforderlich | Siehe [Zustimmungen und Quorum](../equipe/accords.md). |
| „Quota du serveur dépassé. Prévenez son administrateur.“ (*Serverkontingent überschritten. Benachrichtigen Sie seinen Administrator.*) | Speichergrenze des Schließfachs erreicht | Benachrichtigen Sie den Administrator. |

Die Warnungen des Transparenzprotokolls werden unter
[Quarantäne, Einfrieren, verdächtiges Protokoll](../equipe/alertes.md) ausführlich erläutert.

## Linux { #linux }

- **Der Tresor wird im Ruhezustand nicht gesperrt**: Unter Linux erkennt die
  Arbeitsplatzanwendung den Ruhezustand und das Sperren der Sitzung. Sie muss laufen.
- **Das Schließen des Fensters beendet Hirzla**: Ohne Infobereich (GNOME ohne Erweiterung)
  sperrt das Schließen des Fensters den Tresor und beendet die Anwendung. Das ist gewollt.
- **„Attention : la mémoire du noyau n'est pas verrouillée ; des secrets peuvent être écrits dans
  le fichier d'échange.“** (*Achtung: Der Speicher des Kerns ist nicht gesperrt; Geheimnisse
  können in die Auslagerungsdatei geschrieben werden.*) (angezeigt von `hirzla status`): Starten
  Sie den Kern mit unbegrenztem gesperrtem Speicher (`LimitMEMLOCK=infinity` in einer
  systemd-Unit) oder verschlüsseln Sie die Auslagerungsdatei.
- **`hirzla : presse-papiers indisponible. Utilisez --stdout pour écrire le secret sur la sortie
  standard.`**: Die CLI unterstützt die Zwischenablage nicht unter reinem Wayland, nur unter X11
  oder XWayland.
- **Keine Schaltfläche „Saisir dans une application…“** (*In eine Anwendung eingeben…*): Das
  automatische Ausfüllen erfordert X11; unter reinem Wayland und unter macOS gibt es das nicht.

## Import { #import }

Die Importmeldungen werden unter [Per CSV importieren](../guides/migrer-csv.md#format-du-fichier)
und [Von KeePass zu Hirzla wechseln](../guides/quitter-keepass.md#bases-acceptees) erklärt.

## Ein Problem melden { #signaler-un-probleme }

- Eine Fehlfunktion: Eröffnen Sie ein [GitHub-Ticket](https://github.com/Phdhebde/Hirzla/issues/new/choose)
  mit der Version (`hirzla --version`, oder Réglages › Sécurité › Coffre), dem System und der
  genauen Meldung, ohne jedes Geheimnis.
- Eine Sicherheitslücke: Eröffnen Sie **kein** öffentliches Ticket, siehe
  [Eine Sicherheitslücke melden](../securite/signaler.md).
