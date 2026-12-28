---
title: hirzlad verwalten, Überblick
description: Was hirzlad, der selbst gehostete blinde Server des Passwort-Managers Hirzla, tut und was nicht, und welche Linux-Voraussetzungen er hat.
---

# `hirzlad` verwalten: Überblick

`hirzlad` ist der Server für den Server-Modus von Hirzla, einem selbst gehosteten
postquantensicheren Passwort-Manager. Er leitet Operationen weiter, die die Arbeitsplätze bereits
verschlüsselt haben, bringt sie in eine Reihenfolge, führt das Verzeichnis der öffentlichen
Schlüssel und ein signiertes Audit-Protokoll. Er ist **blind**: Er empfängt, speichert und
protokolliert kein Geheimnis im Klartext und keinen Schlüssel, der eines entschlüsseln könnte.

Dieser Teil richtet sich an die Administratorin oder den Administrator des Servers. Er beschreibt
die veröffentlichte Version 2.4.0; was nur im Entwicklungszweig existiert, ist gekennzeichnet.

## Was `hirzlad` tut { #ce-que-fait-hirzlad }

| Funktion | Einzelheiten |
| --- | --- |
| Synchronisierung | Empfängt die verschlüsselten und signierten Operationen der geteilten Schließfächer, bringt sie in eine Reihenfolge und verteilt sie weiter. Das persönliche Schließfach jedes Arbeitsplatzes wird nie synchronisiert. |
| Verzeichnis und Transparenzprotokoll | Führt die öffentlichen Schlüssel der Mitglieder und ihrer Geräte in einem Protokoll, an das nur angefügt wird und dessen signierten Kopf jeder Arbeitsplatz prüft. |
| Post zwischen Arbeitsplätzen | Befördert Zustimmungsanfragen zwischen Eigentümern und Pakete der Geräteregistrierung eines neuen Geräts, Ende-zu-Ende versiegelt. |
| Audit-Protokoll | Schreibt ein verkettetes und signiertes Protokoll der Verbindungen, der angenommenen Operationen und der Verwaltungsvorgänge ([Audit-Protokoll](audit.md)). |
| Siegel mit Quorum | Schützt seinen eigenen Wurzelschlüssel durch eine Aufteilung auf Treuhänder; er startet immer versiegelt ([Siegel](sceau.md)). |
| Grenzen und Kontingente | Begrenzt die Verbindungen, die Größe der Frames und das gespeicherte Volumen je Schließfach ([Grenzen](limites.md)). |

## Was `hirzlad` nicht tut { #ce-que-hirzlad-ne-fait-pas }

| Was er nicht tut | Folge für Sie |
| --- | --- |
| Ein Geheimnis lesen | Kein Schließfachschlüssel erreicht ihn. Ein vollständig kompromittierter Server entsiegelt nichts. |
| Eine ausgehende Verbindung öffnen | Keine Telemetrie, keine Online-Prüfung, keine Namensauflösung. Er funktioniert in einem isolierten Netzwerk (Air-Gap). |
| Eine Konfigurationsdatei lesen | Alles läuft über Befehlszeilenoptionen. Es wird keine Umgebungsvariable gelesen. |
| Einen Standardport wählen | `--listen` und `--admin-listen` sind Pflicht. |
| TLS-Zertifikate erzeugen | Sie stellen die Zertifikate und Zertifizierungsstellen im PEM-Format bereit ([Installieren](installer.md)). |
| Seinen Systembenutzer oder eine systemd-Unit anlegen | Es wird weder ein Skript noch eine Unit mitgeliefert. Die Seite [Installieren](installer.md) enthält ein Beispiel. |
| Ein Konto deaktivieren oder löschen | Kein Befehl ermöglicht das ([Konten](comptes.md)). |
| Das Protokoll laufend an ein SIEM exportieren | Der Export erfolgt offline mit `hirzla-audit-verify` ([Audit-Protokoll](audit.md)). |
| Sich replizieren | Ein einziger Knoten, ohne Hochverfügbarkeit ([Grenzen](limites.md)). |
| Sich aktualisieren | Sie ersetzen die Binärdatei selbst ([Aktualisierung](mise-a-jour.md)). |

## Bereitstellungsschema { #schema-de-deploiement }

`hirzlad` lauscht auf zwei getrennten TCP-Ports, beide mit TLS 1.3 und hybridem
Schlüsselaustausch (`SecP384r1MLKEM1024`, klassisch und postquantensicher):

| Wer sich verbindet | Port | Option | Authentifizierung |
| --- | --- | --- | --- |
| Arbeitsplätze der Mitglieder (Anwendung, Befehlszeile, Erweiterung über den Kern) | Geräteport | `--listen IP:PORT` | Serverzertifikat, ausgestellt von der Zertifizierungsstelle Ihres Standorts; danach weist jedes Gerät seinen Schlüssel nach |
| Administratoren und Treuhänder (`hirzlad admin`) | Verwaltungsport | `--admin-listen IP:PORT` | Serverzertifikat, dazu ein verpflichtendes **Clientzertifikat**, ausgestellt von `--admin-client-ca` |

```text
 Arbeitsplätze der Mitglieder               Verwaltungsarbeitsplatz
 (Windows, macOS, Linux)                    (hirzlad admin)
        |                                          |
        | TLS 1.3 hybrid                           | TLS 1.3 hybrid
        |                                          | + Clientzertifikat
        v                                          v
 +--------------------------------------------------------------+
 |  Geräteport                    Verwaltungsport               |
 |  --listen 192.0.2.10:7443      --admin-listen 10.0.0.10:7444 |
 |                                                              |
 |                          hirzlad                             |
 |                                                              |
 |  Datenverzeichnis (--data):                                  |
 |  hirzlad.seal, records.log, audit/server.log, hirzlad.lock   |
 +--------------------------------------------------------------+
                  keine ausgehende Verbindung
```

Die Adressen in diesem Schema sind Beispiele. Der Arbeitsplatz verwendet Port 7443, wenn der Link
`hirzla://HÔTE` keinen angibt; wählen Sie 7443 für `--listen`, müssen Sie ihn also nicht in den
Einladungslink schreiben.

## Voraussetzungen { #prerequis }

| Element | Anforderung |
| --- | --- |
| System | Linux x86-64 mit der C-Bibliothek glibc. Die Binärdatei wird unter Ubuntu 22.04 kompiliert und dynamisch gegen die glibc gelinkt: Planen Sie eine mindestens ebenso aktuelle Distribution ein. Die genaue Mindestversion ist nicht dokumentiert. |
| Datei | `hirzlad-<version>-linux-x86_64.tar.gz` von der [Seite der Versionen](https://github.com/Phdhebde/Hirzla/releases/latest), [geprüft](../securite/verifier.md). |
| Arbeitsspeicher | Nach gespeichertem Volumen zu bemessen: Bei der Entsiegelung liest `hirzlad` seinen gesamten Zustand in den Speicher ein, einschließlich der Teilstücke angehängter Dateien. Das Kontingent beträgt 4 GiB Operationen und 1 GiB Teilstücke je Schließfach ([Grenzen](limites.md)). |
| Festplatte | Das Datenvolumen, dazu noch einmal so viel für das regelmäßige Neuschreiben des Protokolls (`records.log.tmp`, dann Umbenennung): Rechnen Sie mit etwa der doppelten Größe von `records.log`. |
| Netzwerk | Eine für die Arbeitsplätze erreichbare IP-Adresse, eine weitere (oder eine eigene Schnittstelle) für die Verwaltung. Die Lauschoptionen akzeptieren nur **literale IP-Adressen**. |
| Zertifikate | Eine Zertifizierungsstelle für den Geräteport, eine für die Verwaltung, im PEM-Format ([Installieren](installer.md)). |
| Treuhänder | Mehrere Vertrauenspersonen, die die Anteile des Siegels verwahren ([Siegel](sceau.md)). |
| Ausgehender Zugriff | Keiner. |

!!! warning "Einschränkung"
    Der Server hat keine eigene Überwachung: keine Metriken, keine Health-Check-Sonde, kein
    Betriebsprotokoll. Seine einzigen Ausgaben sind zwei Zeilen auf der Standardfehlerausgabe beim
    Start, `hirzlad admin etat` und das Audit-Protokoll.

## Seiten dieses Teils { #pages-de-cette-partie }

1. [`hirzlad` installieren und initialisieren](installer.md)
2. [Siegel, Treuhänder und Entsiegelung](sceau.md)
3. [Konten und Einladungen](comptes.md)
4. [Audit-Protokoll und SIEM](audit.md)
5. [Sicherung und Wiederherstellung](sauvegarde.md)
6. [`hirzlad` aktualisieren](mise-a-jour.md)
7. [Grenzen, Kontingente und Aufbewahrung](limites.md)
8. [Befehlsreferenz](reference.md)

Zur Funktionsweise auf Seiten der Mitglieder siehe [Einem Server beitreten](../equipe/index.md) und
[Blinder Server und Schlüsseltransparenz](../securite/serveur-aveugle.md).
