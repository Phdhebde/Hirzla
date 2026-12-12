---
title: Glossar
description: "Glossar des Passwort-Managers Hirzla: Tresor, Schließfach, versiegeltes Geheimnis, befristeter Zugriff, Kern, Transparenzprotokoll, mit Namen im Code."
---

# Glossar

Dieses Glossar definiert die Begriffe, die Hirzla in der Anwendung und in dieser Dokumentation
verwendet. Zu jedem Begriff nennt es den französischen Begriff, wie er in der (französischen)
Anwendung erscheint, und den englischen Namen, der im Code verwendet wird. Es übernimmt das
Referenzglossar des Projekts,
[`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) (auf Französisch).

## Tresor und Geheimnisse { #coffre-et-secrets }

| Begriff | Französisch | Im Code | Definition |
| --- | --- | --- | --- |
| Tresor | coffre | `Vault` | Die Gesamtheit der Schließfächer eines Nutzers oder einer Organisation. Auf einem Arbeitsplatz eine Datei `.hirzla`. |
| Schließfach | casier | `Locker` | Gruppe von Geheimnissen, die einen Schlüssel und Rechte teilen. |
| Persönliches Schließfach | casier personnel | `PersonalLocker` | Schließfach eines einzelnen Mitglieds; es enthält auch die Liste seiner Geräte. Es wird nicht vom Server synchronisiert. |
| Ordner | dossier | `Folder` | Ablage der Geheimnisse eines Schließfachs, als Baumstruktur. Ein Ordner hat weder Schlüssel noch Rechte. |
| Angezeigter Baum | arbre affiché | `FolderTree` | Die Ordnerstruktur, wie jeder Arbeitsplatz sie aus dem zusammengeführten Zustand berechnet. |
| Geheimnis | secret | `Secret` | Ein Eintrag im Tresor: Passwort, Notiz, SSH-Schlüssel, Verbindung, TOTP-Code, Passkey, Datei. |
| Versiegelt / entsiegelt | scellé / descellé | `sealed` / `unsealed` | Zustand eines Geheimnisses: im Ruhezustand verschlüsselt oder im Speicher entschlüsselt. |
| Gesperrt / entsperrt | verrouillé / ouvert | `locked` / `unlocked` | Zustand des Tresors: Sein Schlüssel ist nicht verfügbar oder verfügbar. |
| Version | version | `Version` | Vollständiger Zustand eines Geheimnisses zu einem bestimmten Zeitpunkt; der Verlauf bewahrt die früheren Versionen. |
| Befristeter Zugriff | bail | `Lease` | Zeitlich begrenzter Zugriff auf ein Geheimnis. |
| Passphrase | phrase de passe | `Passphrase` | Zufällig aus einer Liste gezogene, getrennte Wörter; einer der Modi des Generators. |
| Muster | modèle | `Template` | Platzhalterfolge, die die Art jeder Position eines generierten Werts festlegt (Buchstabe, Ziffer, Symbol). |
| Generierungsprofil | profil de génération | `Profile` | Benannte Einstellungen des Generators, zum Beispiel „Site capricieux“ (*Launische Website*). |
| SSH-Verbindung | connexion SSH | `SshConnection` | Geheimnis, das einen SSH-Zugang beschreibt: Host, Port, Konto, Passwort oder verknüpfter Schlüssel, Sprunghost, Host-Fingerabdruck. |
| RDP-Verbindung | connexion RDP | `RdpConnection` | Geheimnis, das einen Remotedesktop-Zugang beschreibt: Host, Port, Domäne, Konto, Passwort, Sprunghost. |
| Sprunghost | rebond | `Jump` | SSH-Verbindung, über die eine andere Verbindung läuft (Bastion). |
| Host-Fingerabdruck | empreinte de l'hôte | `HostKey` | SHA-256-Fingerabdruck des Schlüssels eines SSH-Hosts oder des Zertifikats eines RDP-Servers. |
| Geheimnisverknüpfung | lien de secret | `SecretLink` | Verweis eines Geheimnisses auf ein anderes; er gewährt keine Rechte und kann unterbrochen werden. |

## Arbeitsplatz, Kern und Entsperren { #poste-noyau-et-deverrouillage }

| Begriff | Französisch | Im Code | Definition |
| --- | --- | --- | --- |
| Kern | noyau | `Core` | Der Prozess `hirzla-core`, der als einziger die Schlüssel besitzt. Anwendung, Erweiterung und Befehlszeile kommunizieren mit ihm, ohne seine Schlüssel zu sehen. |
| Gerät | appareil | `Device` | Ein Arbeitsplatz oder ein Smartphone, das ein Mitglied registriert hat. |
| Geräteschlüssel | clé du poste | `DeviceKey` | Schlüssel, der den lokalen Tresor öffnet. Jede Entsperrmethode (Passwort, Windows Hello, Touch ID, FIDO2-Schlüssel, Kit) umhüllt ihn auf ihre Weise. |
| Wiederherstellungskit | kit de recouvrement | `RecoveryKit` | Notfallanteile eines Tresors im Self-Modus; eine Mindestanzahl von Anteilen öffnet den Tresor wieder und erzwingt ein neues Master-Passwort. |
| Treuhänder | dépositaire | `Trustee` | Person, die einen Wiederherstellungsanteil besitzt. |
| Tresorverzeichnis | registre des coffres | `VaultRegistry` | Lokale Liste der Tresore eines Geräts, ohne Schlüssel oder Geheimnis. |
| Tresoralias | alias de coffre | `VaultAlias` | Lokaler, vom Nutzer gewählter Name eines Tresors, lesbar ohne Entsperren. |
| Aktiver Tresor | coffre actif | `ActiveVault` | In einer Anwendung der Tresor, auf den sich die Befehle des aktuellen Bildschirms beziehen. |
| Weiche | aiguillage | `VaultRouter` | Teil des Clients, der den Kern eines Tresors findet, startet und prüft. |
| Kern-Slot | emplacement de noyau | `CoreSlot` | Unter Android einer der sechzehn im Voraus deklarierten Prozesse, der höchstens einen Tresor bedient. |
| Herausgeberschlüssel | clé d'éditeur | `PublisherKey` | Hybrider Schlüssel des Herausgebers; er signiert das Client-Manifest und die Aktualisierungspakete. |
| Client-Manifest | manifeste des clients | `ClientManifest` | Signierte Liste der Fingerabdrücke der installierten ausführbaren Dateien; der Kern weist einen Client ab, der darin nicht aufgeführt ist. |
| Aktualisierungspaket | paquet de mise à jour | `UpdatePackage` | Signierte Datei mit einer neuen Version, die ohne Netzwerk angewendet wird. |

## Server-Modus, Teilen und Rollen { #mode-serveur-partage-et-roles }

| Begriff | Französisch | Im Code | Definition |
| --- | --- | --- | --- |
| Mitglied | membre | `Member` | Person oder Maschine, die eine Rolle innehat. |
| Maschinenmitglied | membre machine | `MachineMember` | Agent (Hornn-Bastion, Rotation), der Mitglied eines Schließfachs ist. |
| Mitgliedsschlüssel | clé du membre | `MemberKey` | Signaturschlüssel, der ein Mitglied identifiziert und seine Geräte zertifiziert. |
| Gerätezertifikat | certificat d'appareil | `DeviceCert` | Öffentliche Schlüssel eines Geräts, signiert mit dem Mitgliedsschlüssel. |
| Zertifizierungsgerät | appareil de certification | `CertificationDevice` | Gerät, das den privaten Schlüssel des Mitglieds besitzt; nur es fügt Geräte hinzu oder widerruft sie. |
| Geräteregistrierung | enrôlement | `Enrolment` | Hinzufügen eines Geräts zu einem Mitglied. |
| Gerätewiderruf | révocation d'appareil | `DeviceRevocation` | Endgültiges Entfernen eines Geräts, signiert mit dem Mitgliedsschlüssel. |
| Widerrufsmitteilung | avis de révocation | `DeviceRevokedNotice` | Nachricht des Servers, die einem widerrufenen Gerät seinen eigenen Widerruf übergibt. |
| Löschung beim Widerruf | effacement à la révocation | `RevocationErase` | Entfernen seiner geteilten Schließfächer durch das Gerät selbst, sobald sein Widerruf geprüft ist; das persönliche Schließfach bleibt erhalten. |
| Anzeigename | nom affiché | `DisplayName` | Name, den sich ein Mitglied gibt, signiert und im Protokoll eingetragen; er beweist nichts. |
| Mitgliedsprofil | profil de membre | `MemberProfile` | Mit dem Mitgliedsschlüssel signiertes Objekt, das seinen Anzeigenamen enthält. |
| Zuweisung | attribution | `Grant` | Signierte Operation, die eine Rolle vergibt. |
| Dienstalter | ancienneté | `Seniority` | Rang eines Eigentümers; nur ein dienstälterer Eigentümer kann ihn entfernen. |
| Zustimmung | accord | `Approval` | Signatur eines Eigentümers, die einer Aktion beigefügt wird, die mehrere erfordert. |
| Quorum | quorum | `Quorum` | Anzahl der Eigentümer, die nötig sind, um einen dienstälteren Eigentümer zu entfernen. |
| Zustimmungspost | courrier des accords | `ApprovalMail` | Versiegeltes, vom Server transportiertes Paket, das eine Anfrage, eine Zustimmung oder eine Ablehnung enthält. |
| Zu prüfende Anfrage | demande à examiner | `ReceivedRequest` | Empfangene Zustimmungsanfrage, die bis zur Antwort aufbewahrt wird. |
| Tarnpaket | paquet leurre | `Cover` | Paket gleicher Größe, das an das Ziel einer Anfrage gesendet und von dessen Kern verworfen wird, damit der Server das Ziel nicht erkennen kann. Nicht zu verwechseln mit einem Köder. |
| Quarantäne | quarantaine | `Quarantine` | Verdächtige Operation, weder angewendet noch verbreitet, die auf die Entscheidung eines Eigentümers wartet. |
| Fingerabdruck | empreinte | `Fingerprint` | Kurze Zusammenfassung eines öffentlichen Schlüssels, über einen anderen Kanal zu vergleichen (Telefon, persönlich). |
| Fingerabdruck verglichen | empreinte comparée | `verified` | Der Nutzer hat den Fingerabdruck des aktuellen Schlüssels eines Mitglieds über einen anderen Kanal verglichen. |
| Transparenzprotokoll | registre de transparence | `KeyLog` | Öffentliches und prüfbares Protokoll der öffentlichen Schlüssel, nur erweiterbar; jeder Arbeitsplatz prüft es vor dem Teilen. |
| Siegel | sceau | `Seal` | Was den Wurzelschlüssel des Servers schützt: ein Quorum von Anteilen, die an Treuhänder ausgegeben wurden. |
| Köder | leurre | `Decoy` | Fiktive Zugangsdaten, die einen Diebstahl melden sollen. Geplant, noch nicht implementiert. |
| Sitzungsfreigabe | autorisation de session | `SessionGrant` | Vom Hornn-Bastion signierte Einmalfreigabe, bevor ein Agent ein Geheimnis entsiegelt. |
| Kontotyp | type de compte | `AccountKind` | Intern, externer Dienstleister oder Maschine; von einem Eigentümer der Organisation signiert. |
| Richtlinien-Schließfach | casier de politique | `PolicyLocker` | Schließfach ohne Geheimnisse, das die Kontotypen und die Organisationsrichtlinie enthält. |
| Organisationsrichtlinie | politique d'organisation | `OrgPolicy` | Den angebundenen Tresoren auferlegte Regeln, je nach Kontotyp. |
| Ablaufdatum | échéance | `NotAfter` | Datum, nach dem das Konto eines externen Dienstleisters oder einer Maschine keine Sitzung und seinen Tresor nicht mehr öffnet. |
| Von der Organisation vorgegeben | imposé par l'organisation | `PolicyEnforced` | Einstellung, die auf die Regel der Richtlinie zurückgesetzt wurde, oder von ihr verweigerte Aktion. |
| Genehmigungsgerät | appareil d'approbation | `ApproverDevice` | Gerät eines Mitglieds, das vor einer Entsiegelung seine Zustimmung gibt. Spezifiziert, noch nicht implementiert. |
| Genehmigungsliste | liste d'approbation | `ApproverSet` | Geordnete und signierte Genehmigungsgeräte eines Mitglieds. Spezifiziert, noch nicht implementiert. |

## Technische Begriffe { #termes-techniques }

| Begriff | Französisch | Im Code | Definition |
| --- | --- | --- | --- |
| Operation | opération | `Operation` | Eine verschlüsselte und signierte Änderung; die Einheit der Synchronisierung. |
| Kopf | tête | `Head` | Operation oder Version, die in der Vergangenheit keiner anderen liegt. |
| Epoche | époque | `Epoch` | Ein Schließfachschlüssel, identifiziert durch die Operation, die ihn erzeugt hat; er ändert sich, wenn ein Mitglied oder Gerät entfernt wird. |
| Verzweigung | bifurcation | `Fork` | Zwei Operationen desselben Geräts mit demselben Rang: ein Anzeichen für eine Anomalie. |
| Neuversiegelung | rescellement | `Reseal` | Neue, identische Version eines Geheimnisses, versiegelt unter der aktuellen Epoche. |
| Verdichtung | compaction | `Compaction` | Beschneiden unnötiger Versionen eines Protokolls. |
| Stumpf | souche | `Stub` | Was von einer beschnittenen Operation übrig bleibt. |
| Austauschdatei | fichier d'échange | `ExchangeFile` | Versiegelte Datei, die im Self-Modus Operationen transportiert. |
| Schließfachschlüssel | clé de casier | `LockerKey` | Symmetrischer Schlüssel eines Schließfachs. |
| Datenschlüssel | clé de donnée | `DataKey` | Schlüssel einer Version eines Geheimnisses. |
| Umschlag | enveloppe | `KeyEnvelope` | Für ein Gerät eines Mitglieds verschlüsselter Schließfachschlüssel. |
| Versiegelte Box | boîte scellée | `SealedBox` | Unter einem neuen Datenschlüssel verschlüsselte Daten, wobei dieser selbst umhüllt ist. |
| Blockkennung | identifiant de bloc | `BlockId` | Undurchsichtige Kennung eines versiegelten Inhalts, gebunden an die zugehörigen Daten der Verschlüsselung. |
| Suite | suite | `SuiteId` | Kennung eines Satzes von Algorithmen (die Suite V1 ist hybrid). |

## Weitere auf dieser Website verwendete Begriffe { #autres-termes-employes-sur-ce-site }

| Begriff | Französisch | Definition |
| --- | --- | --- |
| Self-Modus | mode Self | Hirzla allein auf einem Arbeitsplatz, ohne Server oder Konto. |
| Server-Modus | mode Serveur | Hirzla verbunden mit einem Server `hirzlad`, der die geteilten Schließfächer synchronisiert und die Rechte verwaltet, ohne ein Geheimnis lesen zu können. |
| `hirzlad` | `hirzlad` | Der Server von Hirzla, zur Installation auf Ihrer Infrastruktur. |
| Nativer Host | hôte natif | Das Programm `hirzla-native-host`, das die Browsererweiterung mit dem Kern des Arbeitsplatzes verbindet. |
| An den Arbeitsplatz gebundener Tresor | coffre lié au poste | Tresor, den das Master-Passwort allein nicht mehr öffnet: Es braucht zusätzlich den Chip des Arbeitsplatzes (macOS, über die Befehlszeile). |
| Hybrid | hybride | Kombination eines klassischen und eines Post-Quanten-Algorithmus; beide müssen gebrochen werden. Siehe [Warum Post-Quanten-Kryptografie](../guides/post-quantique.md). |
| ML-KEM-1024, ML-DSA-87 | ML-KEM-1024, ML-DSA-87 | Vom NIST standardisierte Post-Quanten-Algorithmen (FIPS 203 und 204) für den Schlüsselaustausch und die Signatur. |
| Argon2id | Argon2id | Langsame und speicherintensive Ableitungsfunktion, die auf das Master-Passwort angewendet wird. |
