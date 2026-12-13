---
title: Einen Download prüfen
description: "Einen Download von Hirzla prüfen: SHA256SUMS-Prüfsummen, Sigstore-Attestierung, postquantensicher signiertes Manifest der Clients, SBOM CycloneDX."
---

# Einen Download prüfen

Diese Seite erklärt, wie Sie prüfen, ob eine von der
[Seite der Versionen](https://github.com/Phdhebde/Hirzla/releases/latest) heruntergeladene Datei
von Hirzla unversehrt ist und tatsächlich aus der Lieferkette des Herausgebers stammt. Derzeit sind
drei Prüfungen möglich: die Prüfsummen in `SHA256SUMS`, die Sigstore-Attestierung der Herkunft und
das mit dem hybriden Herausgeberschlüssel signierte Manifest der Clients. Es gibt derzeit weder
eine nutzbare GPG-Signatur noch eine Authenticode-Signatur (Windows) oder Apple-Signatur (macOS).

## Was jede Prüfung beweist { #ce-que-chaque-verification-prouve }

| Prüfung | Beweist | Beweist nicht | Netzwerk |
| --- | --- | --- | --- |
| `SHA256SUMS` | Die Datei wurde beim Herunterladen nicht verändert | Dass die Seite der Versionen selbst nicht verändert wurde: Die Prüfsummendatei wird am selben Ort bereitgestellt | Nein |
| Sigstore-Attestierung | Die Datei wurde von der Lieferpipeline des Repositorys `Phdhebde/Hirzla` auf GitHub erzeugt | Dass der Quellcode einwandfrei ist | Ja |
| Manifest der Clients | Die installierten ausführbaren Dateien sind die, die der Herausgeberschlüssel (ECDSA P-384 + ML-DSA-87) signiert hat | Dass die Lieferpipeline nicht kompromittiert wurde: Der Schlüssel signiert in der Integrationspipeline (ADR 0073) | Nein, sobald das Werkzeug kompiliert ist |

Der Kern von Hirzla führt die dritte Prüfung bei jedem Start selbst durch: Er verweigert den Start
ohne gültiges Manifest für seine Version und lehnt jeden Client ab, der nicht darin steht.

## 1. Die Prüfsummen prüfen { #1-verifier-les-empreintes }

1. Laden Sie aus derselben Version die gewünschte Datei und `SHA256SUMS` herunter.
2. Berechnen Sie die Prüfsumme und vergleichen Sie sie mit der Zeile der Datei in `SHA256SUMS`:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    Die Zeile der Datei muss mit `OK` enden.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    Die beiden Prüfsummen müssen identisch sein.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String "Hirzla_2.2.0_x64_fr-FR.msi" .\SHA256SUMS
    ```

    Die beiden Prüfsummen müssen identisch sein (PowerShell zeigt sie in Großbuchstaben an).

`SHA256SUMS` deckt alle anderen Dateien der Version ab.

## 2. Die Herkunftsattestierung prüfen (Sigstore) { #2-verifier-lattestation-de-provenance-sigstore }

Jede Version trägt eine Attestierung der Build-Herkunft, die GitHub in Sigstore einträgt. Mit dem
Werkzeug [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Ersetzen Sie `FICHIER` durch den Pfad der heruntergeladenen Datei. Der Befehl fragt GitHub ab: Er
funktioniert nicht in einem isolierten Netzwerk (Air-Gap). Führen Sie ihn auf einem verbundenen
Rechner aus, bevor Sie die Datei übertragen.

## 3. Das Manifest der Clients prüfen { #3-verifier-le-manifeste-des-clients }

Jede Version veröffentlicht ein Manifest je Plattform:
`hirzla-clients-linux-x86_64.manifest`, `hirzla-clients-macos-aarch64.manifest`,
`hirzla-clients-windows-x86_64.manifest`. Es listet Namen, Größe und SHA-384-Prüfsumme jeder
ausführbaren Datei auf und ist hybrid mit dem Herausgeberschlüssel signiert.

### Der Herausgeberschlüssel { #la-cle-dediteur }

| | |
| --- | --- |
| Datei | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algorithmen | ECDSA P-384 + ML-DSA-87 (hybrider öffentlicher Schlüssel, hexadezimal) |
| SHA-256 der Datei | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

Prüfen Sie die Prüfsumme der Datei, bevor Sie sie verwenden
(`sha256sum docs/cles/hirzla-editeur.hex`). Es ist derselbe Wert, der in den Kern und die Clients
einkompiliert ist.

### Das Vorgehen { #la-procedure }

Das Prüfwerkzeug `hirzla-signer` wird nicht mit den Dateien der Versionen veröffentlicht: Sie
müssen es aus dem Quellcode kompilieren, wofür eine Rust-Toolchain nötig ist
(siehe [Aus dem Quellcode bauen](../contribuer/compiler.md)).

1. Holen Sie den Code der zu prüfenden Version und kompilieren Sie das Werkzeug:

    ```sh
    git clone https://github.com/Phdhebde/Hirzla.git
    cd Hirzla
    git checkout v2.2.0
    cargo build --release --locked -p hirzla-release-signer
    ```

2. Prüfen Sie das heruntergeladene Manifest mit dem Herausgeberschlüssel:

    ```sh
    target/release/hirzla-signer verifier \
      --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" \
      --version 2.2.0 --plateforme linux-x86_64 \
      hirzla-clients-linux-x86_64.manifest
    ```

    Erwartetes Ergebnis: `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Optional: Fügen Sie `--executables DOSSIER` hinzu, um das Manifest mit den installierten
   ausführbaren Dateien zu vergleichen (zum Beispiel `--executables /usr/bin` nach der
   Installation des deb-Pakets). Das Werkzeug prüft dann, dass jede ausführbare Datei des
   Manifests mit derselben Größe und derselben Prüfsumme vorhanden ist und dass keine erwartete
   ausführbare Datei außerhalb des Manifests vorhanden ist. Zusätzliches erwartetes Ergebnis:
   `Les exécutables du dossier sont ceux du manifeste.`

Für macOS und Windows ersetzen Sie die Plattform durch `macos-aarch64` oder `windows-x86_64` und
den Namen des Manifests entsprechend.

!!! note "Option `--publique`"
    Die Versionshinweise erwähnen `--publique editeur.pub`. Es wird keine Datei `editeur.pub`
    veröffentlicht: Verwenden Sie `--cles-hex` wie oben.

## GPG-Signatur: derzeit nicht nutzbar { #signature-gpg-pas-exploitable-aujourdhui }

!!! warning "Einschränkung"
    Nur Version 1.0.0 wird von einer Datei `SHA256SUMS.asc` (GPG-Signatur) begleitet. Die
    Versionen 1.1.0 bis 2.2.0 haben keine, auch wenn ihre Versionshinweise noch `gpg --verify`
    erwähnen. Vor allem ist der **öffentliche GPG-Schlüssel bis heute nirgends veröffentlicht**:
    Nur sein Fingerabdruck steht in `SECURITY.md`
    (`A18F 444F 0C4F 325A 1C90  ECDA 9A51 3A8E 74D4 EDB3`). Eine GPG-Prüfung ist für Benutzer
    daher unmöglich. Verwenden Sie die Sigstore-Attestierung und das Manifest der Clients.

## Reproduzierbarer Build: tatsächliche Reichweite { #compilation-reproductible-portee-reelle }

Die ausführbaren Dateien für Linux werden mit Einstellungen kompiliert, die auf Reproduzierbarkeit
abzielen (durch `SOURCE_DATE_EPOCH` festgelegtes Datum, umgeschriebene Pfade). Was geprüft wird
und was nicht:

- Eine Prüfung in der Integrationspipeline kompiliert denselben Commit zweimal auf demselben
  Rechner und vergleicht die ausführbaren Dateien `hirzla-core`, `hirzla` und `hirzlad`. Diese
  Prüfung verwendet weder den Herausgeberschlüssel noch die Lieferoptionen.
- Die Desktop-Anwendung (`hirzla-desktop`), der native Host der Erweiterung und die Pakete (deb,
  rpm, MSI, pkg) sind nicht abgedeckt. Windows und macOS ebenfalls nicht.
- Es ist keine unabhängige Reproduktion einer veröffentlichten Binärdatei dokumentiert, und die
  Reproduzierbarkeit zwischen zwei verschiedenen Rechnern ist nicht nachgewiesen.
  `rust-toolchain.toml` bezeichnet den Kanal `stable` ohne Versionsnummer: Sie müssen die genaue
  Compilerversion ermitteln, die für die Lieferung verwendet wurde.

Wenn Sie die Reproduktion versuchen wollen: Die Parameter stehen in
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) (auf
Französisch); vergleichen Sie das Ergebnis mit den SHA-384-Prüfsummen des Manifests der Clients.

## Software-Stückliste (SBOM) { #nomenclature-logicielle-sbom }

Jede Version veröffentlicht 16 Stücklisten im Format **CycloneDX 1.5** (`*.cdx.json`): eine je
ausführbarer Datei und Plattform (Kern, CLI, nativer Host, Anwendung), eine für den Server und das
Audit-Werkzeug unter Linux, eine für die npm-Pakete der Anwendung und eine für die der Erweiterung.
Sie listen alle Abhängigkeiten und ihre Versionen auf und dienen dazu, die Betroffenheit von einer
Sicherheitsmeldung zu prüfen.

## Keine Authenticode- oder Apple-Signatur { #pas-de-signature-authenticode-ni-apple }

!!! warning "Einschränkung"
    Derzeit tragen die Installationsprogramme weder eine Authenticode-Signatur (Windows) noch eine
    Apple-Signatur und -Notarisierung (macOS). Windows SmartScreen und macOS Gatekeeper zeigen
    daher bei der Installation eine Warnung an. Das Vertrauen beruht auf den oben beschriebenen
    Prüfungen. Siehe [Unter Windows installieren](../installer/windows.md) und
    [Unter macOS installieren](../installer/macos.md).

Das „signierte Programm“, das der Kern verlangt, ist eine im Manifest der Clients eingetragene
ausführbare Datei, keine Signatur des Betriebssystems.
