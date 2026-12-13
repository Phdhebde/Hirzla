---
title: Verificare un download
description: "Verificare un download di Hirzla: checksum SHA256SUMS, attestazione Sigstore, manifesto dei client con firma post-quantistica, SBOM CycloneDX."
---

# Verificare un download

Questa pagina spiega come verificare che un file di Hirzla, scaricato dalla
[pagina delle versioni](https://github.com/Phdhebde/Hirzla/releases/latest), sia integro e
provenga davvero dalla catena di distribuzione dell'editore. Oggi sono possibili tre verifiche:
i checksum `SHA256SUMS`, l'attestazione di provenienza Sigstore, e il manifesto dei client firmato
dalla chiave ibrida dell'editore. Non esiste, a oggi, una firma GPG utilizzabile, né una firma
Authenticode (Windows) o Apple (macOS).

## Che cosa dimostra ciascuna verifica { #ce-que-chaque-verification-prouve }

| Verifica | Dimostra | Non dimostra | Rete |
| --- | --- | --- | --- |
| `SHA256SUMS` | Il file non è stato alterato durante il download | Che la pagina delle versioni stessa non sia stata modificata: il file dei checksum è servito dallo stesso luogo | No |
| Attestazione Sigstore | Il file è stato prodotto dal flusso di rilascio del repository `Phdhebde/Hirzla` su GitHub | Che il codice sorgente sia sano | Sì |
| Manifesto dei client | Gli eseguibili installati sono quelli che la chiave dell'editore (ECDSA P-384 + ML-DSA-87) ha firmato | Che il flusso di rilascio non sia stato compromesso: la chiave firma nella pipeline di integrazione (ADR 0073) | No, una volta compilato lo strumento |

Il nucleo di Hirzla esegue da sé la terza verifica a ogni avvio: rifiuta di avviarsi senza un
manifesto valido per la propria versione, e rifiuta qualsiasi client che non vi figuri.

## 1. Verificare i checksum { #1-verifier-les-empreintes }

1. Scarichi, dalla stessa versione, il file desiderato e `SHA256SUMS`.
2. Calcoli il checksum e lo confronti con la riga del file in `SHA256SUMS`:

=== "Linux"

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    ```

    La riga del file deve terminare con `OK`.

=== "macOS"

    ```sh
    shasum -a 256 Hirzla_2.2.0_aarch64.pkg
    grep Hirzla_2.2.0_aarch64.pkg SHA256SUMS
    ```

    I due checksum devono essere identici.

=== "Windows"

    ```powershell
    Get-FileHash .\Hirzla_2.2.0_x64_fr-FR.msi -Algorithm SHA256
    Select-String "Hirzla_2.2.0_x64_fr-FR.msi" .\SHA256SUMS
    ```

    I due checksum devono essere identici (PowerShell li mostra in maiuscolo).

`SHA256SUMS` copre tutti gli altri file della versione.

## 2. Verificare l'attestazione di provenienza (Sigstore) { #2-verifier-lattestation-de-provenance-sigstore }

Ogni versione riporta un'attestazione di provenienza della compilazione, registrata da GitHub in
Sigstore. Con lo strumento [GitHub CLI](https://cli.github.com/):

```sh
gh attestation verify FICHIER --repo Phdhebde/Hirzla
```

Sostituisca `FICHIER` con il percorso del file scaricato. Il comando interroga GitHub: non
funziona in rete isolata (air gap). Lo esegua su una postazione connessa prima di trasferire il
file.

## 3. Verificare il manifesto dei client { #3-verifier-le-manifeste-des-clients }

Ogni versione pubblica un manifesto per piattaforma:
`hirzla-clients-linux-x86_64.manifest`, `hirzla-clients-macos-aarch64.manifest`,
`hirzla-clients-windows-x86_64.manifest`. Elenca il nome, la dimensione e l'impronta SHA-384 di
ogni eseguibile, ed è firmato in modo ibrido dalla chiave dell'editore.

### La chiave dell'editore { #la-cle-dediteur }

| | |
| --- | --- |
| File | [`docs/cles/hirzla-editeur.hex`](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) |
| Algoritmi | ECDSA P-384 + ML-DSA-87 (chiave pubblica ibrida, in esadecimale) |
| SHA-256 del file | `00ed17da78027c2ab4bf713ad4c7d8cc17384b7e84522e97f6393f2b8467fbe6` |

Verifichi il checksum del file prima di usarlo (`sha256sum docs/cles/hirzla-editeur.hex`). È lo
stesso valore compilato nel nucleo e nei client.

### La procedura { #la-procedure }

Lo strumento di verifica, `hirzla-signer`, non è pubblicato tra i file delle versioni: occorre
compilarlo dal codice sorgente, il che richiede una toolchain Rust
(veda [Compilare dai sorgenti](../contribuer/compiler.md)).

1. Recuperi il codice della versione da verificare e compili lo strumento:

    ```sh
    git clone https://github.com/Phdhebde/Hirzla.git
    cd Hirzla
    git checkout v2.2.0
    cargo build --release --locked -p hirzla-release-signer
    ```

2. Verifichi il manifesto scaricato con la chiave dell'editore:

    ```sh
    target/release/hirzla-signer verifier \
      --cles-hex "$(tr -d '\n' < docs/cles/hirzla-editeur.hex)" \
      --version 2.2.0 --plateforme linux-x86_64 \
      hirzla-clients-linux-x86_64.manifest
    ```

    Risultato atteso: `Manifeste des clients 2.2.0 pour linux-x86_64 : authentique.`

3. Facoltativo: aggiunga `--executables DOSSIER` per confrontare il manifesto con gli eseguibili
   installati (ad esempio `--executables /usr/bin` dopo l'installazione del pacchetto deb). Lo
   strumento verifica allora che ogni eseguibile del manifesto sia presente con la stessa
   dimensione e la stessa impronta, e che nessun eseguibile atteso sia presente fuori dal
   manifesto. Risultato atteso, in aggiunta: `Les exécutables du dossier sont ceux du manifeste.`

Per macOS e Windows, sostituisca la piattaforma con `macos-aarch64` o `windows-x86_64` e il nome
del manifesto di conseguenza.

!!! note "Opzione `--publique`"
    Le note di rilascio menzionano `--publique editeur.pub`. Nessun file `editeur.pub` è
    pubblicato: usi `--cles-hex` come sopra.

## Firma GPG: oggi non utilizzabile { #signature-gpg-pas-exploitable-aujourdhui }

!!! warning "Limitazione"
    Solo la versione 1.0.0 è accompagnata da un file `SHA256SUMS.asc` (firma GPG). Le versioni
    dalla 1.1.0 alla 2.2.0 non ne hanno, anche se le loro note di rilascio menzionano ancora
    `gpg --verify`. Soprattutto, la **chiave pubblica GPG non è pubblicata da nessuna parte** a
    oggi: solo la sua impronta figura in `SECURITY.md`
    (`A18F 444F 0C4F 325A 1C90  ECDA 9A51 3A8E 74D4 EDB3`). Una verifica GPG è quindi
    impossibile per un utente. Usi l'attestazione Sigstore e il manifesto dei client.

## Compilazione riproducibile: portata reale { #compilation-reproductible-portee-reelle }

Gli eseguibili Linux sono compilati con impostazioni che mirano alla riproducibilità (data
fissata da `SOURCE_DATE_EPOCH`, percorsi rimappati). Che cosa è verificato, e che cosa non lo è:

- Un controllo della pipeline di integrazione compila due volte lo stesso commit, sulla stessa
  macchina, e confronta gli eseguibili `hirzla-core`, `hirzla` e `hirzlad`. Questo controllo non
  usa né la chiave dell'editore né le opzioni di rilascio.
- L'applicazione desktop (`hirzla-desktop`), l'host nativo dell'estensione e i pacchetti (deb,
  rpm, MSI, pkg) non sono coperti. Nemmeno Windows e macOS.
- Nessuna riproduzione indipendente di un binario pubblicato è documentata, e la riproducibilità
  tra due macchine diverse non è dimostrata. `rust-toolchain.toml` indica il canale `stable`
  senza numero di versione: occorre ritrovare la versione esatta del compilatore usata per il
  rilascio.

Per tentare la riproduzione, i parametri si trovano in
[`docs/livraison.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md)
(in francese); confronti il risultato con le impronte SHA-384 del manifesto dei client.

## Distinta base del software (SBOM) { #nomenclature-logicielle-sbom }

Ogni versione pubblica 16 distinte base in formato **CycloneDX 1.5** (`*.cdx.json`): una per
eseguibile e per piattaforma (nucleo, CLI, host nativo, applicazione), una per il server e lo
strumento di audit su Linux, una per i pacchetti npm dell'applicazione e una per quelli
dell'estensione. Elencano tutte le dipendenze e le loro versioni, e servono a verificare
l'esposizione a un bollettino di sicurezza.

## Nessuna firma Authenticode né Apple { #pas-de-signature-authenticode-ni-apple }

!!! warning "Limitazione"
    A oggi, i programmi di installazione non riportano né la firma Authenticode (Windows) né la
    firma e la notarizzazione Apple (macOS). Windows SmartScreen e macOS Gatekeeper mostrano
    quindi un avviso durante l'installazione. La fiducia si basa sulle verifiche descritte
    sopra. Veda [Installare su Windows](../installer/windows.md) e
    [Installare su macOS](../installer/macos.md).

Il «programma firmato» che il nucleo richiede è un eseguibile iscritto nel manifesto dei client,
non una firma del sistema operativo.
