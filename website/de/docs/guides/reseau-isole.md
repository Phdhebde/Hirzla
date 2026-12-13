---
title: Im isolierten Netzwerk einsetzen
description: "Hirzla im isolierten Netzwerk ohne Internet einsetzen: keine ausgehenden Verbindungen, Offline-Installation, WebView2, Prüfung, Updates, hirzlad intern."
---

# Im isolierten Netzwerk einsetzen

Hirzla funktioniert ohne Internetzugang: Es sendet keine Telemetrie, lädt nichts von einem CDN,
und die Suche nach neuen Versionen der Anwendung ist standardmäßig deaktiviert. Der einzige
mögliche Netzwerkverkehr ist der eines Rechners im Server-Modus zum verbundenen Server `hirzlad`, und `hirzlad` selbst öffnet keine ausgehende
Verbindung. Diese Anleitung beschreibt einen vollständigen Einsatz in einem isolierten Netzwerk:
Vorbereitung der Dateien, Installation der Rechner, interner Server, Updates und die derzeitigen
Einschränkungen.

## Was sich womit verbindet { #ce-qui-se-connecte-et-a-quoi }

| Komponente | Netzwerkverbindungen |
| --- | --- |
| Kern `hirzla-core` im Self-Modus | Keine. |
| Kern im Server-Modus | Nur zum verbundenen Server, während einer Synchronisierung oder einer Freigabeaktion, und keine, bevor dessen Fingerabdruck bestätigt ist. |
| Desktop-Anwendung, CLI, nativer Host | Keine: Sie sprechen mit dem Kern über einen lokalen Kanal (Unix-Socket oder Named Pipe), nie über TCP. |
| Browsererweiterung | Keine: Sie spricht mit dem nativen Host des Rechners. |
| Server `hirzlad` | Er lauscht auf zwei Ports (Geräte und Administration) und öffnet keine ausgehende Verbindung. Ein Test des Projekts prüft das unter `strace`. |

Es gibt keine Online-Prüfung von Lizenz, Zertifikatswiderruf oder Version.

## 1. Die Dateien auf einem verbundenen Rechner vorbereiten { #1-preparer-les-fichiers-sur-un-poste-connecte }

1. Laden Sie auf einem Rechner mit Internetzugang von der
   [Seite der neuesten Version](https://github.com/Phdhebde/Hirzla/releases/latest) die Dateien
   herunter, die Sie benötigen, und immer `SHA256SUMS`:

    | Datei | Für |
    | --- | --- |
    | `Hirzla_2.3.0_x64_fr-FR.msi` | Windows-10- und -11-Rechner, x64 |
    | `Hirzla_2.3.0_aarch64.pkg` | Rechner mit macOS 11 und neuer, Apple Silicon |
    | `Hirzla_2.3.0_amd64.deb`, `Hirzla-2.3.0-1.x86_64.rpm` | Linux-Rechner x86-64 |
    | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | CLI, Kern und nativer Host für eine andere Linux-Distribution sowie Vorlagen für das Manifest des nativen Hosts |
    | `hirzla-extension-2.3.0.zip` | Browsererweiterung |
    | `hirzlad-2.3.0-linux-x86_64.tar.gz` | Server `hirzlad` und `hirzla-audit-verify` |

2. Überprüfen Sie die Prüfsummen und dann, solange Sie Netzwerk haben, die Provenienz (siehe
   [Einen Download überprüfen](../securite/verifier.md)):

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    gh attestation verify Hirzla_2.3.0_amd64.deb --repo Phdhebde/Hirzla
    ```

    `sha256sum` funktioniert offline; `gh attestation verify` benötigt Netzwerkzugang.

3. Besorgen Sie auch, was Hirzla nicht mitbringt:
    - für Windows das **eigenständige** Installationsprogramm der „WebView2 Runtime Evergreen“
      von Microsoft, falls Ihre Rechner sie noch nicht haben;
    - für Linux die Pakete, von denen Hirzla abhängt, aus Ihrem internen Spiegel:
      `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1`, `libudev1` (Namen unter
      Debian und Ubuntu).

4. Übertragen Sie alles über Ihren üblichen Weg in das isolierte Netzwerk (kontrollierter
   Wechseldatenträger, Schleuse) und überprüfen Sie `SHA256SUMS` nach der Ankunft erneut.

!!! warning "Einschränkung"
    `SHA256SUMS` ist nur für Version 1.0.0 mit GPG signiert, und der öffentliche GPG-Schlüssel
    ist noch nicht veröffentlicht. Für einen offline überprüfbaren Herkunftsnachweis gleichen Sie
    das Manifest der Clients mit `hirzla-signer` gegen den Herausgeberschlüssel ab; das Werkzeug
    bauen Sie selbst aus dem Tag der Version: siehe
    [Einen Download überprüfen](../securite/verifier.md).

## 2. Die Rechner installieren { #2-installer-les-postes }

=== "Windows"

    1. Verteilen Sie bei Bedarf zuerst die WebView2 Runtime offline mit Ihren üblichen
       Werkzeugen. Das Installationsprogramm von Hirzla bringt sie nicht mit und lädt sie nicht
       herunter.
    2. Verteilen Sie das MSI. Es installiert Hirzla in `C:\Program Files\Hirzla\`.
    3. Das MSI ist nicht mit Authenticode signiert: Windows kann eine SmartScreen-Warnung
       anzeigen. Siehe [Unter Windows installieren](../installer/windows.md).

=== "macOS"

    1. Installieren Sie das Paket über die Kommandozeile:
       `sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`.
    2. Das Paket ist nicht von Apple signiert: Gatekeeper kann es blockieren, wenn es aus dem
       Finder geöffnet wird. Siehe [Unter macOS installieren](../installer/macos.md).
    3. Homebrew benötigt Netzwerkzugang: Es eignet sich nicht für ein isoliertes Netzwerk.

=== "Linux"

    1. Stellen Sie die Abhängigkeiten über Ihren internen Spiegel bereit.
    2. Installieren Sie das lokale Paket: `sudo apt install ./Hirzla_2.3.0_amd64.deb` oder
       `sudo dnf install ./Hirzla-2.3.0-1.x86_64.rpm`.
    3. Erforderlich sind glibc 2.34 oder neuer (Ubuntu 22.04, Debian 12 oder neuer) und
       WebKitGTK 4.1.

Für die Erweiterung laden Sie den entpackten Ordner von `hirzla-extension-2.3.0.zip` und legen
das Manifest des nativen Hosts von Hand ab: Kein Installationsprogramm erledigt das. Siehe
[Die Erweiterung installieren](../installer/extension.md).

!!! warning "Einschränkung"
    Die Erweiterung ist in keinem Store veröffentlicht, und es gibt kein von Mozilla signiertes
    Paket. Unter Firefox wird sie als temporäres Add-on geladen und verschwindet beim Neustart
    des Browsers; unter Chromium erfordert sie den Entwicklermodus.

## 3. Überprüfen, dass keine Verbindung nach außen geht { #3-verifier-quaucun-appel-ne-sort }

- Blockieren Sie jeden ausgehenden Verkehr der Rechner, außer zum Server `hirzlad`, falls Sie ihn
  verwenden, und prüfen Sie, dass Hirzla funktioniert: Anlegen des Tresors, Entsperren,
  Ausfüllen im Browser, Synchronisierung.
- Beobachten Sie die Verbindungen eines Rechners mit Ihren üblichen Werkzeugen (Firewall-Protokoll,
  `ss -tnp` unter Linux): Nur der Kern im Server-Modus darf erscheinen, mit der Adresse des
  Servers als Ziel.
- Der Code ist öffentlich: Die Regel „keine nicht konfigurierte ausgehende Netzwerkverbindung“
  gehört zu den nicht verhandelbaren Regeln des Projekts
  ([Mitwirken](../contribuer/index.md#regles-non-negociables)).

## 4. Einen internen Server `hirzlad` installieren { #4-installer-un-serveur-hirzlad-interne }

Der Server ist ein Linux-x86-64-Archiv ohne Netzwerkabhängigkeit. Er eignet sich unverändert für
ein isoliertes Netzwerk:

- `hirzlad` lauscht auf zwei literalen IP-Adressen, einer für die Geräte und einer für die
  Administration, mit Zertifikaten, die von der **Zertifizierungsstelle Ihres Standorts**
  ausgestellt sind. Er erzeugt kein Zertifikat.
- Die Rechner verbinden sich über einen Einladungslink `hirzla-invitation:…` oder über die
  Adresse `hirzla://HÔTE[:PORT]` (standardmäßig Port 7443 auf Seiten des Rechners), das
  Zertifikat der Zertifizierungsstelle und den Fingerabdruck des Servers. Der Hostname wird über
  das interne DNS des Rechners aufgelöst.
- Das Audit-Protokoll wird offline mit `hirzla-audit-verify` überprüft und exportiert.

Das vollständige Vorgehen steht unter [hirzlad installieren und initialisieren](../administrer/installer.md).

!!! warning "Einschränkung"
    `hirzlad` sendet sein Protokoll nicht selbst an ein SIEM: Der Syslog-Transport über TLS ist
    nicht programmiert. `hirzla-audit-verify --export syslog` gibt die Meldungen auf seiner
    Standardausgabe aus; die Weiterleitung übernehmen Ihre eigenen Werkzeuge. Es gibt weder eine
    Replikation auf mehrere Knoten noch ein Siegel per HSM: ein einziger Knoten, versiegelt durch
    ein Quorum von Treuhändern.

## 5. Offline aktualisieren { #5-mettre-a-jour-hors-ligne }

In einem isolierten Netzwerk ändert sich nichts: Die Suche nach neuen Versionen der
Desktop-Anwendung bleibt deaktiviert, solange niemand sie aktiviert. Um sie für den ganzen
Bestand zu verbieten, legen Sie auf jedem Rechner die Datei `mise-a-jour.conf` mit
`source = aucune` ab oder setzen die entsprechende Regel der Organisationsrichtlinie
([Für Administratoren](../installer/mise-a-jour.md#pour-un-administrateur)). Der heute tatsächlich gangbare Weg:

1. Lesen Sie die Hinweise zur neuen Version. Wenn dort „Mettez à jour le serveur“ (*Aktualisieren
   Sie den Server*) steht, aktualisieren Sie `hirzlad` (und `hirzla-audit-verify`) vor den
   Rechnern.
2. Bereiten Sie die neuen Dateien vor und überprüfen Sie sie wie in Schritt 1.
3. Installieren Sie das neue Installationsprogramm über das alte: MSI, `.pkg` oder `apt`/`dnf`
   mit dem neuen lokalen Paket.
4. Auf jedem Rechner müssen Anwendung, CLI, nativer Host und Kern dieselbe Version haben. Läuft
   der alte Kern noch, zeigt die Anwendung „Accès refusé : cette application n'est pas autorisée
   à parler au noyau…“ (*Zugriff verweigert: Diese Anwendung darf nicht mit dem Kern
   kommunizieren…*) an: Melden Sie sich ab oder starten Sie den Rechner neu. Das macOS-Paket
   beendet den alten Kern selbst.

!!! warning "Einschränkung"
    Hirzla kann ein mit dem Herausgeberschlüssel signiertes Offline-Updatepaket anwenden
    (`.hirzla-maj`, über die Kommandozeile: `hirzla mise-a-jour verifier`, dann `appliquer`),
    aber **bisher wurde kein solches Paket veröffentlicht**. Die Installationsprogramme MSI, deb,
    rpm und `.pkg` verhindern kein Zurückstufen auf eine ältere Version. Siehe
    [Offline-Update](../cli/mise-a-jour.md).

Seit Version 2.3.0 kann die Desktop-Anwendung auch auf einer konfigurierten Quelle nach neuen
Versionen suchen (ADR 0094, auf Französisch), zum Beispiel auf einem internen
`https://`-Spiegel. Diese Suche ist standardmäßig deaktiviert; ohne einen Spiegel, der aus dem
isolierten Netzwerk erreichbar ist, bleiben die oben genannten Wege die vorgesehenen. Siehe
[Aktualisieren](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Siehe auch { #voir-aussi }

- [Unterstützte Systeme](../decouvrir/plateformes.md)
- [Aktualisieren](../installer/mise-a-jour.md)
- [Überblick über die Administration](../administrer/index.md)
