---
title: Häufige Fragen
description: "Häufige Fragen zu Hirzla, dem Open-Source-Passwort-Manager: Preis, Lizenz, offline, KeePass, Passkeys, TOTP, Server, Zertifizierung."
---

# Häufige Fragen

Kurze Antworten auf die häufigsten Fragen zu Hirzla, Version 2.4.0. Jede Antwort verweist auf
die Seite, die das Thema ausführlich behandelt.

## Allgemeines { #generalites }

### Was ist Hirzla? { #quest-ce-que-hirzla }

Hirzla ist ein freier und kostenloser Passwort-Tresor für Windows, macOS und Linux. Er
verschlüsselt Ihre Passwörter, Notizen, SSH-Schlüssel, TOTP-Codes und Passkeys auf Ihrem
Arbeitsplatz, mit einer hybriden Kryptografie aus klassischen und Post-Quanten-Verfahren. Er
funktioniert eigenständig auf einem Arbeitsplatz (Self-Modus) oder verbunden mit einem Server
`hirzlad`, den Sie selbst betreiben und der kein Geheimnis lesen kann (Server-Modus).
Siehe [Überblick](../decouvrir/index.md).

### Ist Hirzla kostenlos? { #hirzla-est-il-gratuit }

Ja. Hirzla ist kostenlos, ohne Abonnement, ohne Konto und ohne kostenpflichtige Version, für
Privatpersonen ebenso wie für Unternehmen und Behörden. Seit Dezember 2026 gibt es kein
Angebot für eine kommerzielle Lizenz mehr.

### Ist Hirzla Open Source? { #hirzla-est-il-open-source }

Ja. Der gesamte Code (Anwendung, Kern, Befehlszeile, Erweiterung, Server) ist auf
[GitHub](https://github.com/Phdhebde/Hirzla) unter der Lizenz AGPL-3.0-or-later veröffentlicht,
zusammen mit den Spezifikationen des Tresorformats und des Synchronisierungsprotokolls. Siehe
[Lizenz](licence.md).

### Auf welchen Systemen läuft Hirzla? { #sur-quels-systemes-hirzla-fonctionne-t-il }

Windows 10 und 11 auf x64, macOS 11 und neuer auf Apple-Chip (nicht auf Intel-Macs) und Linux
x86-64 mit deb- und rpm-Paketen oder einem Archiv für die Befehlszeile. Die Erweiterung
funktioniert mit Firefox ab 128 und Chromium-Browsern ab 121 (Chrome, Edge, Brave). Der Server
`hirzlad` läuft unter Linux x86-64. Siehe
[Unterstützte Systeme](../decouvrir/plateformes.md).

### Gibt es eine App für das Smartphone? { #existe-t-il-une-application-pour-telephone }

Nicht in den veröffentlichten Versionen. Android- und iOS-Apps gibt es im Repository, in
Entwicklung: Sie sind weder im App Store noch bei Google Play erhältlich und lassen sich nur
über ein Entwicklerverfahren installieren. Siehe [Hirzla auf einem Smartphone](../installer/telephones.md).

### Braucht Hirzla Internet? { #hirzla-a-t-il-besoin-dinternet }

Nein. Hirzla lässt sich ohne Netzwerk installieren und nutzen; es sendet keine Telemetrie. Im
Server-Modus verbindet sich der Kern ausschließlich mit dem Server, den Sie angebunden haben. Die
Desktop-Anwendung kann nach neuen Versionen suchen, doch diese Funktion ist standardmäßig
deaktiviert: Nichts verlässt den Rechner, solange Sie oder Ihre Organisation sie nicht aktivieren
([Hirzla aktualisieren](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree)). Siehe [In einem isolierten Netzwerk bereitstellen](../guides/reseau-isole.md).

### Muss ich ein Konto anlegen? { #faut-il-creer-un-compte }

Nein. Im Self-Modus gibt es weder Konto noch Server: Ihr Tresor ist eine Datei auf Ihrem
Arbeitsplatz. Im Server-Modus legt der Administrator Ihrer Organisation Ihr Konto auf seinem
eigenen Server an, anhand Ihres öffentlichen Schlüssels.

## Nutzung { #utilisation }

### Wie importiere ich meine Passwörter aus KeePass? { #comment-importer-mes-mots-de-passe-depuis-keepass }

Öffnen Sie in der Anwendung Réglages › Données › **Aus KeePass importieren (KDBX)…** und wählen Sie Ihre Datenbank. Die
Datenbanken KDBX 3.1 und 4 werden akzeptiert, mit Passwort, Schlüsseldatei oder beidem; Gruppen
werden zu Ordnern und Anhänge bleiben erhalten. Siehe
[Von KeePass zu Hirzla wechseln](../guides/quitter-keepass.md).

### Wie importiere ich aus Chrome, Firefox, Bitwarden oder 1Password? { #comment-importer-depuis-chrome-firefox-bitwarden-ou-1password }

Exportieren Sie Ihre Zugangsdaten im CSV-Format und verwenden Sie dann Réglages › Données ›
**CSV-Datei importieren…**. Hirzla erkennt die Spalten an ihrer
Überschrift (Titel, Benutzername, Passwort, Adresse, Notizen, Gruppe). TOTP-Codes aus einer CSV
werden nicht importiert. Löschen Sie die CSV-Datei danach: Sie enthält Ihre Passwörter im
Klartext. Siehe [Per CSV importieren](../guides/migrer-csv.md).

### Füllt Hirzla Passwörter im Browser aus? { #hirzla-remplit-il-les-mots-de-passe-dans-le-navigateur }

Ja, mit der Erweiterung, auf Ihren Klick hin und nur auf einer Website mit https, deren Adresse
genau mit der beim Geheimnis gespeicherten übereinstimmt. Es füllt nie automatisch aus und auch
nicht in einem in die Seite eingebetteten Frame. Die Erweiterung wird von Hand installiert, da
sie in keinem Store veröffentlicht ist. Siehe [Im Browser ausfüllen und speichern](../utiliser/navigateur.md).

### Unterstützt Hirzla Codes für die Zwei-Faktor-Authentifizierung (TOTP)? { #hirzla-gere-t-il-les-codes-de-double-authentification-totp }

Ja, seit Version 1.1.0. Der Kern berechnet die TOTP-Codes, eigenständig oder an ein Passwort
gebunden, aus einem Link `otpauth://` oder einem Schlüssel. Die Erweiterung füllt die Codes noch
nicht in Seiten aus. Siehe [TOTP-Codes](../utiliser/totp.md).

### Unterstützt Hirzla Passkeys? { #hirzla-gere-t-il-les-cles-dacces-passkeys }

Ja, seit Version 1.2.0, über die Browsererweiterung. Die Funktion ist standardmäßig
deaktiviert: Sie aktivieren sie in der Erweiterung. Ein im Tresor aufbewahrter Passkey ist
weniger geschützt als ein Hardware-Sicherheitsschlüssel, worauf Hirzla beim Anlegen hinweist.
Siehe [Passkeys](../utiliser/cles-d-acces.md).

### Kann ich meinen Tresor mit Windows Hello, Touch ID oder einem FIDO2-Schlüssel öffnen? { #puis-je-ouvrir-mon-coffre-avec-windows-hello-touch-id-ou-une-cle-fido2 }

Ja, seit Version 1.1.0, unter Réglages › Sécurité › Déverrouillage (*Einstellungen ›
Sicherheit › Entsperren*). Ein FIDO2-Schlüssel muss die Erweiterung `hmac-secret` unterstützen.
Windows Hello und Touch ID sind standardmäßig deaktiviert, da sie auf klassischen Algorithmen
beruhen: Sie erlauben sie nach einem Warnhinweis. Das Master-Passwort bleibt immer gültig. Siehe
[Sperren und entsperren](../utiliser/deverrouillage.md).

### Was passiert, wenn ich mein Master-Passwort vergesse? { #que-se-passe-t-il-si-joublie-mon-mot-de-passe-maitre }

Niemand kann es zurücksetzen: Es ist nirgends gespeichert. Ihr einziger Ausweg ist das
Wiederherstellungskit, eine Reihe von Notfallanteilen, von denen eine Mindestanzahl den Tresor
wieder öffnet und ein neues Passwort erzwingt. Ohne Kit ist der Tresor verloren. Legen Sie es
gleich beim Anlegen des Tresors an. Siehe [Wiederherstellungskit](../utiliser/recouvrement.md).

### Wie wähle ich ein gutes Master-Passwort? { #comment-choisir-un-bon-mot-de-passe-maitre }

Verwenden Sie eine Passphrase aus mindestens sechs zufällig gezogenen Wörtern, zum Beispiel mit
dem Modus **Passphrase** des Passwort-Generators von Hirzla, und verwenden
Sie sie nirgendwo sonst. Die Anwendung verlangt mindestens 12 Zeichen. Siehe
[Ein Master-Passwort wählen](../guides/mot-de-passe-maitre.md).

### Werden meine Passwörter zwischen meinen Geräten synchronisiert? { #mes-mots-de-passe-sont-ils-synchronises-entre-mes-appareils }

Nur die geteilten Schließfächer, im Server-Modus. Das persönliche Schließfach jedes Geräts wird
nie synchronisiert: Um Geheimnisse auf einem anderen Arbeitsplatz wiederzufinden, legen Sie sie
in einem geteilten Schließfach ab oder übertragen Sie einen verschlüsselten Export des
Schließfachs. Im Self-Modus gibt es keine Synchronisierung. Siehe
[Self-Modus und Server-Modus](../decouvrir/modes.md).

### Kann ich mehrere Tresore haben? { #puis-je-avoir-plusieurs-coffres }

Ja, seit Version 2.1.0: bis zu 16 Tresore pro Gerät, jeder mit eigenem Passwort, eigenem Server
und eigenen Regeln. Die Anwendung zeigt sie als Registerkarten an; einen Tresor anlegen,
umbenennen oder entfernen geht noch über die Befehlszeile. Siehe [Mehrere Tresore](../utiliser/plusieurs-coffres.md).

### Wie sichere ich meinen Tresor? { #comment-sauvegarder-mon-coffre }

Der Tresor ist eine verschlüsselte Datei (`coffre.hirzla`): Kopieren Sie sie regelmäßig auf ein
sicheres Medium, am besten nachdem Sie Hirzla beendet haben. Eine Kopie lässt sich nur mit Ihrem
Master-Passwort, einem registrierten FIDO2-Schlüssel oder dem Wiederherstellungskit öffnen; die
eines an den Arbeitsplatz gebundenen Tresors nur auf diesem Arbeitsplatz oder mit dem Kit. Um
jemandem Geheimnisse zu übergeben, verwenden Sie den verschlüsselten Export eines Schließfachs.
Siehe [Wiederherstellungskit und Master-Passwort](../utiliser/recouvrement.md).

## Sicherheit { #securite }

### Was bedeutet „postquantensicher“ bei einem Passwort-Manager? { #que-signifie-post-quantique-pour-un-gestionnaire-de-mots-de-passe }

Es bedeutet, dass die Verschlüsselung auch einem künftigen Quantencomputer standhalten muss,
der RSA und elliptische Kurven brechen würde. Ein Angreifer kann heute verschlüsselte Daten
aufzeichnen, um sie später zu entschlüsseln. Hirzla kombiniert einen klassischen Algorithmus mit
einem vom NIST standardisierten Algorithmus: ML-KEM-1024 und ML-DSA-87, mit P-384. Siehe
[Warum Post-Quanten-Kryptografie](../guides/post-quantique.md).

### Ist in Hirzla alles postquantensicher? { #tout-est-il-post-quantique-dans-hirzla }

Nein. Windows Hello, Touch ID, Passkeys und TOTP-Codes verwenden klassische Algorithmen, die
von Dritten vorgegeben sind, und der TLS-Kanal zum Server verwendet P-384 mit ML-KEM-1024. Ihre
Geheimnisse dagegen sind Ende-zu-Ende-verschlüsselt, hybrid mit ML-KEM-1024 für das Teilen und
mit AES-256 im Ruhezustand. Siehe [Post-Quanten-Kryptografie](../securite/cryptographie.md).

### Kann der Server meine Passwörter lesen? { #le-serveur-peut-il-lire-mes-mots-de-passe }

Nein. `hirzlad` erhält nur auf den Arbeitsplätzen verschlüsselte und signierte Operationen; er
besitzt keinen Schließfachschlüssel. Er sieht hingegen Metadaten: Kennungen der Schließfächer
und Mitglieder, Größen, Verbindungszeiten. Siehe
[Blinder Server und Schlüsseltransparenz](../securite/serveur-aveugle.md).

### Wovor schützt Hirzla, und wovor nicht? { #que-protege-hirzla-et-que-ne-protege-t-il-pas }

Es schützt Ihre Geheimnisse gegen den Diebstahl der Tresordatei, einen kompromittierten Server,
das Netzwerk und eine Phishing-Website. Es schützt keinen bereits kompromittierten Arbeitsplatz:
Eine Schadsoftware, die aktiv ist, während der Tresor entsperrt ist, liest, was Sie lesen. Auf
einer SSD garantiert das Löschen nicht das physische Überschreiben. Siehe
[Bedrohungsmodell und Grenzen](../securite/modele-de-menace.md).

### Wurde Hirzla auditiert? { #hirzla-a-t-il-ete-audite }

Nicht von einem unabhängigen Dritten. Das Projekt hat interne Sicherheitsprüfungen
durchgeführt, die im Repository veröffentlicht sind, testet seine Primitiven gegen die
offiziellen Testvektoren des NIST und betreibt Fuzzing. Das ist kein externes Audit. Siehe
[Tests, Prüfung und Evaluierung](../securite/evaluation.md).

### Wie prüfe ich, ob eine heruntergeladene Datei echt ist? { #comment-verifier-quun-fichier-telecharge-est-authentique }

Vergleichen Sie ihre Prüfsumme mit der Datei `SHA256SUMS` der Version (`sha256sum -c`) und prüfen
Sie ihre Herkunft mit `gh attestation verify`. Das Client-Manifest, signiert mit dem hybriden
Herausgeberschlüssel, prüfen Sie mit dem Werkzeug `hirzla-signer`. Siehe
[Download prüfen](../securite/verifier.md).

### Warum zeigen Windows oder macOS bei der Installation eine Warnung an? { #pourquoi-windows-ou-macos-affichent-ils-un-avertissement-a-linstallation }

Die Installationsprogramme sind weder mit einem Authenticode-Zertifikat noch von Apple signiert:
Windows SmartScreen und macOS Gatekeeper warnen deshalb. Die Echtheit beruht auf dem
Herausgeberschlüssel von Hirzla, den der Kern bei jedem Start prüft. Siehe [Fehlerbehebung](depannage.md).

### Wie melde ich eine Sicherheitslücke? { #comment-signaler-une-faille-de-securite }

Eröffnen Sie kein öffentliches Ticket. Nutzen Sie die
[private Meldung bei GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new) oder
schreiben Sie an contact@hirzla.fr mit „Sécurité“ (Sicherheit) im Betreff. Die
Eingangsbestätigung erfolgt innerhalb von 3 Werktagen. Siehe [Eine Sicherheitslücke melden](../securite/signaler.md).

## Teams und Administratoren { #equipes-et-administrateurs }

### Wie teile ich Passwörter im Team? { #comment-partager-des-mots-de-passe-en-equipe }

Mit dem Server-Modus: Sie installieren `hirzlad` auf Ihrer Infrastruktur, jedes Mitglied bindet
seinen Tresor daran an, und ein Eigentümer legt geteilte Schließfächer an und weist Rollen zu
(Eigentümer, Verwalter, Bearbeiter, Leser, Nutzer ohne Einsicht, Prüfer). Siehe
[Geteilte Schließfächer und Rollen](../equipe/casiers-partages.md).

### Lässt sich Hirzla selbst hosten? { #hirzla-peut-il-etre-auto-heberge }

Ja, das ist der einzige Servermodus: Es gibt keinen Hirzla-Onlinedienst. `hirzlad` ist ein
Linux-x86-64-Archiv ohne Netzwerkabhängigkeit, das versiegelt startet und auf ein Quorum von
Anteilen wartet, die an Treuhänder ausgegeben wurden. Siehe
[Überblick über die Administration](../administrer/index.md).

### Was passiert, wenn ein Mitarbeiter geht oder seinen Rechner verliert? { #que-se-passe-t-il-si-un-collaborateur-part-ou-perd-son-ordinateur }

Entfernen Sie das Mitglied aus seinen Schließfächern: Der Schließfachschlüssel wird gewechselt,
und neue Versionen sind für ihn nicht lesbar. Ein verlorenes Gerät wird von einem anderen Gerät
desselben Mitglieds aus widerrufen; das widerrufene Gerät löscht seine geteilten Schließfächer,
sobald es sich wieder verbindet. Was eine Person bereits gelesen hat, bleibt für sie lesbar:
Ändern Sie die betroffenen Geheimnisse. Siehe [Ihre Geräte](../equipe/appareils.md).

### Kann das Audit-Protokoll in unser SIEM fließen? { #le-journal-daudit-peut-il-aller-dans-notre-siem }

Das Protokoll von `hirzlad` ist verkettet, signiert und offline mit `hirzla-audit-verify`
prüfbar, das es als JSON, CEF oder syslog auf seiner Standardausgabe exportiert. `hirzlad`
sendet das Protokoll nicht selbst an ein SIEM: Die Weiterleitung übernehmen Ihre Werkzeuge. Siehe
[Audit-Protokoll und SIEM](../administrer/audit.md).

### Ist der Server redundant? { #le-serveur-est-il-redondant }

Nein, noch nicht: `hirzlad` läuft auf einem einzigen Knoten. Die Replikation auf drei Knoten
ist beschlossen, aber nicht implementiert. Ein Serverausfall hält niemanden auf: Jeder
Arbeitsplatz behält seine Schließfächer und bleibt nutzbar, und synchronisiert sich, sobald der
Server zurück ist. Siehe [Sicherung und Wiederherstellung](../administrer/sauvegarde.md).

## Lizenz und Projekt { #licence-et-projet }

### Darf ich Hirzla in meinem Unternehmen einsetzen? { #puis-je-utiliser-hirzla-dans-mon-entreprise }

Ja, kostenlos und ohne Formalitäten, solange Sie die Software nicht verändern. Wenn Sie
`hirzlad` verändern und Nutzer ihn über das Netzwerk verwenden, verlangt die AGPL, dass Sie
ihnen den Quellcode Ihrer Version anbieten. Siehe [Lizenz](licence.md).

### Ist Hirzla von der ANSSI zertifiziert? { #hirzla-est-il-certifie-par-lanssi }

Nein. Hirzla ist nach den Empfehlungen der ANSSI (die französische Cybersicherheitsbehörde)
entwickelt, ist aber bis heute weder zertifiziert noch qualifiziert. Ein Evaluierungsdossier für
eine CSPN ist in Vorbereitung; die Evaluierung ist verschoben. Siehe
[Das Projekt](projet.md#evaluation-et-certification).

### Was ist der Unterschied zu KeePass oder Bitwarden? { #quelle-difference-avec-keepass-ou-bitwarden }

Wie KeePass bewahrt Hirzla einen lokalen verschlüsselten Tresor auf, ohne Konto. Wie Bitwarden
ermöglicht es Ende-zu-Ende-verschlüsseltes Teilen im Team; Hirzla gibt es nur selbst gehostet,
ohne Onlinedienst. Es
unterscheidet sich durch die hybride Post-Quanten-Verschlüsselung, den isolierten Kern, der
allein die Schlüssel besitzt, und das Transparenzprotokoll der Schlüssel. Dafür hat es noch keine
veröffentlichte mobile App.

### Wie kann ich beitragen oder das Projekt kontaktieren? { #comment-contribuer-ou-contacter-le-projet }

Der Code steht Beiträgen auf GitHub offen, unter Bedingungen (DCO und Beitragsvereinbarung).
Für alle anderen Fragen: contact@hirzla.fr. Siehe [Beitragen](../contribuer/index.md) und
[Das Projekt](projet.md).
