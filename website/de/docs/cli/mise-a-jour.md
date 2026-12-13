---
title: Offline-Update per Kommandozeile
description: "Ein signiertes Hirzla-Update ohne Netzwerk mit hirzla mise-a-jour einspielen: hybride Post-Quanten-Signatur, geprüfter Inhalt, kein Downgrade."
---

# Offline-Update

`hirzla mise-a-jour` prüft und installiert ein vom Herausgeber signiertes Aktualisierungspaket, das auf
einem Wechseldatenträger oder mit den Werkzeugen Ihrer Geräteverwaltung transportiert wird. Weder
das Netzwerk noch der Kern werden verwendet: Dies ist der vorgesehene Weg für Arbeitsplätze in
einem isolierten Netzwerk (Air-Gap).

!!! warning "Einschränkung"
    Bisher wird kein Offline-Aktualisierungspaket (`.hirzla-maj`) veröffentlicht: Die Releases enthalten
    nur die Installationsprogramme. Zum Aktualisieren installieren Sie die neue Version mit ihrem
    Installationsprogramm (`.msi`, `.pkg`, `.deb`, `.rpm`): siehe
    [Aktualisieren](../installer/mise-a-jour.md). Die folgenden Befehle dienen für Pakete, die
    der Herausgeber gesondert bereitstellen würde.

## Was geprüft wird { #ce-qui-est-verifie }

Vor jeder Installation kontrolliert die CLI:

1. **Die Signatur**: Das Paket muss die hybride Signatur des Herausgebers tragen (ECDSA P-384 und
   ML-DSA-87, beide müssen standhalten), geprüft mit dem in `hirzla` einkompilierten
   Herausgeberschlüssel, noch bevor das Manifest gelesen wird.
2. **Den Inhalt**: Jede Datei wird gehasht (SHA-384) und mit dem signierten Manifest verglichen;
   ein veränderter, abgeschnittener oder von zusätzlichen Bytes gefolgter Inhalt wird abgelehnt.
   Zugelassen sind nur die Dateien `hirzla`, `hirzla-core`, `hirzla-desktop`,
   `hirzla-native-host` und `hirzla-clients.manifest`.
3. **Das enthaltene Client-Manifest**: Es muss mit demselben Schlüssel signiert sein, dieselbe
   Version und dasselbe System betreffen und genau die ausführbaren Dateien des Pakets nennen.
4. **Das System**: Das Paket muss für das System und die Architektur von `hirzla` bestimmt sein
   (`linux-x86_64`, `windows-x86_64`, `macos-aarch64`).
5. **Die Version**: Sie muss echt höher sein als die installierte Version.

### Kein Downgrade { #pas-de-retour-en-arriere }

`appliquer` lehnt eine Version ab, die gleich der installierten oder älter ist („retour en
arrière refusé“, *Downgrade verweigert*), ohne Option zum Erzwingen. Die installierte Version ist
die höhere von der Version von `hirzla` und der in der Datei `.hirzla-version` des
Installationsordners. Ein altes, aber echtes Paket kann daher keine Version wieder installieren,
die eine inzwischen behobene Sicherheitslücke enthielt.

Die Dateien werden neben ihr Ziel geschrieben, geprüft und dann gemeinsam durch Umbenennen an
ihren Platz gebracht. Ein Fehler vor diesem Schritt verändert nichts.

## `mise-a-jour verifier` { #mise-a-jour-verifier }

Prüft ein Paket und zeigt seinen Inhalt an, ohne etwas zu installieren.

```text
hirzla mise-a-jour verifier FICHIER [--cle-editeur FICHIER]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--cle-editeur` | Datei | einkompilierter Schlüssel | Zu verwendender öffentlicher Herausgeberschlüssel. Nur für die Entwicklung: von veröffentlichten Versionen abgelehnt. |

Die CLI zeigt „Paquet authentique : signature hybride de l'éditeur vérifiée, contenu intact.“
(*Paket echt: hybride Signatur des Herausgebers geprüft, Inhalt unversehrt.*) an, dann die
Version, das System, jede Datei mit ihrer Größe und ihrem SHA-384 und schließlich, ob das Paket
auf diesem Arbeitsplatz anwendbar ist.

```sh
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
```

## `mise-a-jour appliquer` { #mise-a-jour-appliquer }

Prüft das Paket und installiert es dann.

```text
hirzla mise-a-jour appliquer FICHIER [--repertoire DOSSIER] [--cle-editeur FICHIER]
```

| Option | Wert | Standard | Wirkung |
| --- | --- | --- | --- |
| `--repertoire` | Ordner | tatsächlicher Ordner von `hirzla` (symbolische Links aufgelöst) | Zu aktualisierender Installationsordner. |
| `--cle-editeur` | Datei | einkompilierter Schlüssel | Wie bei `verifier`: nur für die Entwicklung. |

Vorgehen:

1. Halten Sie Kern und Anwendung an: `hirzla stop`, dann beenden Sie Hirzla.
2. Prüfen Sie das Paket mit `hirzla mise-a-jour verifier`.
3. Wenden Sie es mit Schreibrechten auf den Installationsordner an.
4. Starten Sie die Anwendung neu und entsperren Sie dann den Tresor.

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-2.3.0-linux-x86_64.hirzla-maj
```

Antwort: „Mise à jour X installée dans D. Redémarrez le noyau et l'application.“ (*Update X in
D installiert. Starten Sie Kern und Anwendung neu.*)

!!! warning "Einschränkung"
    - Unter macOS wird die Installation in `Hirzla.app` abgelehnt (das Siegel der Anwendung
      deckt ihre ausführbaren Dateien ab): Installieren Sie das `.pkg` der neuen Version.
    - Für die Pakete `.deb` und `.rpm` sollten Sie die Paketverwaltung verwenden: Das
      Überschreiben von Dateien, die `dpkg` oder `rpm` verfolgen, bringt diese aus dem Takt.
    - Unter Windows verlangt `C:\Program Files\Hirzla\` Administratorrechte.

Der Name `.hirzla-maj` ist nur eine Konvention: Die CLI beurteilt das Paket nach seinem Inhalt
und seiner Signatur, nicht nach seiner Endung.
