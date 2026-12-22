---
title: Riga di comando, primi passi
description: "Primi passi con hirzla, la riga di comando del gestore di password post-quantistico: installazione, scelta della cassaforte, script, codici di uscita."
---

# Riga di comando: primi passi

`hirzla` è la riga di comando della cassaforte per password Hirzla. Comunica con lo stesso
nucleo dell'applicazione e apre la stessa cassaforte: può leggere, scrivere e generare segreti
da un terminale o da uno script, senza rete. Questa pagina spiega dove si trova, come sceglie la
cassaforte e come usarla in uno script.

La CLI non fa tutto ciò che fa l'applicazione: niente importazione CSV, niente passkey, e non
avvia le connessioni SSH o RDP (mostra il comando `ssh`). Non mostra nemmeno i file allegati.
Vedere [Segreti, TOTP, connessioni](secrets.md#ce-que-la-cli-ne-fait-pas).

## Dove si trova `hirzla` { #ou-se-trouve-hirzla }

`hirzla` viene installato con l'applicazione. Ha bisogno del suo nucleo, `hirzla-core`, collocato
nella stessa cartella.

=== "Windows"

    Il programma di installazione `.msi` colloca `hirzla.exe` in `C:\Program Files\Hirzla\`. Non
    aggiunge questa cartella al `PATH`: richiami la CLI con il percorso completo, oppure aggiunga
    la cartella al `PATH` del Suo utente.

    ```powershell
    & "C:\Program Files\Hirzla\hirzla.exe" status
    ```

=== "macOS"

    La CLI si trova all'interno dell'applicazione: `/Applications/Hirzla.app/Contents/MacOS/hirzla`.
    Questa cartella non è nel `PATH`. Un collegamento simbolico funziona, perché `hirzla` cerca il
    suo nucleo accanto al vero eseguibile, dopo aver risolto i collegamenti:

    ```sh
    sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
    ```

    Se ha installato Hirzla con Homebrew, verifichi con `which hirzla` se esiste già un
    collegamento.

=== "Linux"

    I pacchetti `.deb` e `.rpm` installano `/usr/bin/hirzla`, già presente nel `PATH`.

    Per un'altra distribuzione, la release contiene un archivio
    `hirzla-cli-<version>-linux-x86_64.tar.gz` (solo x86_64): `hirzla`, `hirzla-core`,
    `hirzla-native-host`, `hirzla-clients.manifest`, le licenze e i modelli di manifesto
    dell'host nativo. Tenga `hirzla`, `hirzla-core`, `hirzla-native-host` e
    `hirzla-clients.manifest` insieme in una stessa cartella.

    ```sh
    tar -xzf hirzla-cli-2.3.0-linux-x86_64.tar.gz
    ```

Non esiste un archivio della sola CLI per Windows o macOS. Prima di installare, verifichi il
file scaricato: [Verificare un download](../securite/verifier.md).

Per conoscere la versione:

```sh
hirzla --version
```

`hirzla` senza argomenti, `hirzla -h`, `hirzla --help` o `hirzla help` mostrano l'elenco
completo dei comandi (sullo standard error). Non esiste un aiuto per singolo sottocomando.

## Come la CLI trova il nucleo { #comment-la-cli-trouve-le-noyau }

Le chiavi della cassaforte risiedono solo nel nucleo, `hirzla-core`. La CLI gli invia richieste
attraverso un canale locale e riceve soltanto il segreto richiesto.

- Per impostazione predefinita, `hirzla` avvia l'`hirzla-core` che si trova accanto al proprio
  eseguibile (collegamenti simbolici risolti). L'opzione globale `--core EXÉCUTABLE` indica un
  altro eseguibile.
- Prima di inviare qualsiasi cosa, la CLI verifica che il nucleo giri con il Suo account e, in
  una versione pubblicata, che sia correttamente firmato (manifesto dei client firmato
  dall'editore, oppure firma del sistema). Il nucleo verifica la CLI allo stesso modo.
- Un nucleo serve una sola cassaforte. La CLI verifica che il nucleo in ascolto serva proprio la
  cassaforte richiesta, altrimenti rifiuta la connessione.

Solo questi comandi avviano il nucleo se non è in esecuzione: `init`, `unlock`,
`unlock --materiel`, `gen`, `recovery unlock`, `coffres creer`, `coffres rejoindre`,
`coffres enroler` e `coffres supprimer`. Gli altri rispondono «Le noyau Hirzla n'est pas
démarré ou ne répond pas. Relancez Hirzla, puis réessayez. Commande : « hirzla unlock ».»
(*Il nucleo di Hirzla non è avviato o non risponde. Riavvii Hirzla, poi riprovi.
Comando: «hirzla unlock».*). `lock`, `status` e `stop` rispondono senza errore quando il nucleo è fermo.

La CLI, l'applicazione, l'host nativo e il nucleo di una stessa postazione devono avere la stessa
versione. Dopo un aggiornamento, un vecchio nucleo ancora in esecuzione rifiuta i nuovi client
(«accès refusé», *accesso negato*): lo arresti con `hirzla stop`, oppure chiuda la sessione.

## Opzioni globali { #options-globales }

Le opzioni globali si collocano **prima** del comando; le opzioni di un comando si collocano dopo
di esso.

```sh
hirzla --coffre travail ls
```

| Opzione | Variabile d'ambiente | Effetto |
| --- | --- | --- |
| `--coffre ALIAS` | `HIRZLA_COFFRE` | Cassaforte registrata a cui si rivolge il comando. L'opzione prevale sulla variabile; una variabile vuota non sceglie nulla. Dalla 2.1.0. |
| `--socket POINT` | `HIRZLA_SOCKET` | Punto di connessione di un nucleo al di fuori dell'elenco delle casseforti. |
| `--vault FICHIER` | `HIRZLA_VAULT` | File di cassaforte passato al nucleo quando `hirzla` lo avvia, al di fuori dell'elenco delle casseforti. |
| `--core EXÉCUTABLE` | nessuna | Eseguibile del nucleo atteso. Predefinito: `hirzla-core` accanto a `hirzla`. |
| `-V`, `--version` | nessuna | Mostra `hirzla X.Y.Z` senza avviare il nucleo. |
| `-h`, `--help` | nessuna | Mostra l'aiuto ed esce con il codice 2. |

## Scegliere la cassaforte { #choisir-le-coffre }

Dalla versione 2.1.0, una postazione può ospitare più casseforti, ciascuna con il proprio nucleo
(vedere [Casseforti, sblocco, recupero](coffre.md#plusieurs-coffres)). Il comando si rivolge:

1. alla cassaforte indicata da `--coffre ALIAS`;
2. altrimenti a quella di `HIRZLA_COFFRE`;
3. altrimenti alla cassaforte predefinita, contrassegnata con `*` in `hirzla coffres`.

Se ci sono più casseforti registrate, nessuna cassaforte predefinita e nessuna scelta, il comando
viene rifiutato e viene mostrato l'elenco degli alias. Se non esiste un elenco di casseforti, la
CLI usa la cassaforte unica, nella sua posizione predefinita.

`--socket` e `--vault` (opzione o variabile) aggirano l'elenco delle casseforti. Escludono
`--coffre`: la combinazione viene rifiutata (codice 2). `HIRZLA_COFFRE`, invece, cede
semplicemente il passo.

| Sistema | Elenco delle casseforti | Cassaforte predefinita |
| --- | --- | --- |
| Linux | `$XDG_CONFIG_HOME/hirzla/coffres` (o `~/.config/hirzla/coffres`) | `$XDG_DATA_HOME/hirzla/coffre.hirzla` (o `~/.local/share/hirzla/coffre.hirzla`) |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |

Il punto di connessione del nucleo è, su Linux, `$XDG_RUNTIME_DIR/hirzla/core.sock` (un
`core-<id>.sock` per ogni cassaforte registrata); su macOS, in `$TMPDIR/hirzla/`; su Windows, la
named pipe `\\.\pipe\hirzla-core-<SID>` seguita dall'identificativo della cassaforte. `--socket`
serve solo per un nucleo avviato a mano al di fuori di questo elenco.

## Password e segreti digitati { #mots-de-passe-et-secrets-saisis }

Nessun segreto è accettato come argomento: comparirebbe nell'elenco dei processi.

- Se lo standard input è un terminale, la password o il valore vengono digitati senza eco. Una
  nuova password principale e un nuovo valore `set` vengono richiesti due volte.
- Altrimenti, `hirzla` legge la **prima riga** dello standard input. Eccezione: `set --note`
  legge l'intero standard input (al massimo 1 MiB).
- `coffres supprimer`, `coffres enroler` e `appareil ajouter` richiedono un terminale.
  `dossier supprimer` e `appareil revoquer` fuori da un terminale richiedono `--oui`.

`passwd` e `recovery unlock` richiedono una nuova password principale di almeno 12 caratteri,
come `init` e `coffres creer`: il nucleo rifiuta una password più corta, anche se letta dallo
standard input. Lo sblocco di una cassaforte esistente non è interessato. Vedere [Scegliere una password principale](../guides/mot-de-passe-maitre.md).

## Appunti { #presse-papiers }

`get`, `totp`, `gen` e `history --version N --champ C` restituiscono un valore:

- se lo standard output non è un terminale (reindirizzamento, `$(…)`, pipe), oppure con
  `--stdout`, il valore viene scritto sullo standard output, seguito da un a capo;
- altrimenti viene copiato negli appunti e compare il messaggio «Copiato negli appunti. Verrà cancellato tra N s.»

La copia è affidata a un piccolo processo separato che esclude il valore dalla cronologia degli
appunti (e, su Windows, dalla sincronizzazione nel cloud), attende il tempo previsto e poi
cancella gli appunti **solo se contengono ancora quel segreto**. Chiudere il terminale o premere
++ctrl+c++ non lascia il segreto al suo posto.

Il tempo è l'impostazione della cassaforte `settings --presse-papiers` (da 5 a 600 secondi, 30
per impostazione predefinita). Vedere [`settings`](coffre.md#settings).

!!! warning "Limitazione"
    Su Linux, gli appunti passano per X11 o XWayland. Una sessione Wayland senza XWayland non è
    supportata: la CLI risponde «presse-papiers indisponible. Utilisez --stdout…» (*appunti non
    disponibili. Usi --stdout…*).

## Codici di uscita { #codes-de-sortie }

| Codice | Significato |
| --- | --- |
| `0` | Successo. |
| `1` | Errore. Il messaggio inizia con `hirzla : ` sullo standard error. |
| `2` | Errore negli argomenti, aiuto mostrato, oppure nessun comando. |

Non esistono altri codici. I messaggi informativi («Copié…», entropia, istruzioni) vanno sullo
standard error; solo i valori richiesti vanno sullo standard output.

## Esempi di script { #exemples-de-script }

Leggere una password in una variabile (la cassaforte deve essere sbloccata):

```sh
motdepasse=$(hirzla get "Sauvegarde nocturne")
```

Leggere un altro campo, oppure rivolgersi a una cassaforte precisa:

```sh
utilisateur=$(hirzla --coffre travail get "Base clients" --champ identifiant)
```

Generare una password e salvarla direttamente in un nuovo segreto:

```sh
hirzla gen --profil compte-de-service | hirzla set "Compte de service CI" --identifiant ci-runner
```

Sbloccare la cassaforte senza terminale, da un file leggibile solo da Lei:

```sh
hirzla unlock < "$HOME/.config/hirzla-unlock"   # prima riga: la password principale
```

!!! warning "Limitazione"
    Una password principale scritta in un file o in una variabile d'ambiente è esposta a
    chiunque legga quel file o quel processo. Riservi questo uso ad account di servizio di cui
    controlla la postazione, e preferisca una cassaforte dedicata con i soli segreti necessari.

Verificare il risultato di un comando:

```sh
if ! hirzla get "Jeton API" > /dev/null; then
  echo "Cassaforte bloccata o segreto assente" >&2
fi
```
