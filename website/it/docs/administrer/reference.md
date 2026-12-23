---
title: Riferimento di hirzlad e hirzla-audit-verify
description: Riferimento completo di comandi e opzioni di hirzlad, hirzlad admin e hirzla-audit-verify, strumenti del server self-hosted del gestore di password Hirzla.
---

# Riferimento di `hirzlad` e `hirzla-audit-verify`

Questa pagina elenca tutti i comandi e le opzioni del server `hirzlad`, del suo strumento di
amministrazione `hirzlad admin` e dello strumento di verifica `hirzla-audit-verify`, nella
versione 2.3.0.

Regole comuni a `hirzlad`:

- Nessun file di configurazione né variabile d'ambiente: tutto passa per le opzioni.
- Ogni opzione richiede un valore (`--option valeur`), tranne `--v1` di `invitation`.
- Un'opzione sconosciuta o ripetuta viene rifiutata.
- Gli indirizzi si scrivono come IP letterale (`192.0.2.10:7443`, `[2001:db8::10]:7443`), mai
  come nome host.

## `hirzlad` { #hirzlad }

| Comando | Ruolo |
| --- | --- |
| `hirzlad init` | Crea la directory dei dati e le parti del sigillo. Una sola volta. |
| `hirzlad invitation` | Scrive il link di invito sullo standard output. |
| `hirzlad serve` | Avvia il server, sigillato. |
| `hirzlad admin …` | Strumento di amministrazione, veda più sotto. |
| `hirzlad --version` | Mostra `hirzlad: X.Y.Z` sullo standard error. |

Output: i messaggi per l'operatore vanno sullo **standard error**, preceduti da `hirzlad:`;
solo `invitation` scrive sullo standard output. Codici di uscita: 0 successo, 2 errore
(configurazione, lettura, rifiuto), seguito dal promemoria di utilizzo.

### `hirzlad init` { #hirzlad-init }

```text
hirzlad init --data DIR --threshold T --shares N --shares-out DIR
```

| Opzione | Obbligatoria | Valore |
| --- | --- | --- |
| `--data DIR` | sì | Directory dei dati da creare. Rifiutata se contiene già un server o se è usata da un altro `hirzlad`. |
| `--threshold T` | sì | Numero di parti necessarie al dissigillo, almeno 2. |
| `--shares N` | sì | Numero di parti, da `T` a 255. |
| `--shares-out DIR` | sì | Cartella in cui scrivere da `share-1.bin` a `share-N.bin` (permessi `0600`, mai sovrascritti). |

Output: `server_id` (32 caratteri esadecimali), `server_key_fingerprint` (SHA-384 della chiave
del server, 96 caratteri esadecimali), `fingerprint` (impronta da trasmettere ai membri,
20 caratteri base32), promemoria della soglia.

### `hirzlad invitation` { #hirzlad-invitation }

```text
hirzlad invitation --data DIR --address hirzla://HOST[:PORT] --ca PEM [--v1]
```

| Opzione | Obbligatoria | Valore |
| --- | --- | --- |
| `--data DIR` | sì | Directory dei dati. Viene letta solo l'intestazione in chiaro: né dissigillo né lock; utilizzabile con il server in funzione. |
| `--address hirzla://HOST[:PORT]` | sì | Indirizzo fornito alle postazioni. Nome DNS o IP; senza `/`, `@`, `?`, `#`. Senza porta, la postazione usa la 7443. |
| `--ca PEM` | sì | Certificato dell'autorità che ha emesso il certificato della porta dei dispositivi, al massimo 64 KiB. |
| `--v1` | no | Forza un link versione 1, senza armadietto dei criteri, per le postazioni 2.2.0 o precedenti. |

Dalla versione 2.3.0, il link è in versione 2 non appena un armadietto dei criteri è registrato.

### `hirzlad serve` { #hirzlad-serve }

```text
hirzlad serve --data DIR --listen IP:PORT --cert PEM --key PEM
              --admin-listen IP:PORT --admin-cert PEM --admin-key PEM --admin-client-ca PEM
              [--max-connections N] [--max-per-source N] [--auth-timeout SECONDES]
              [--admin-max-connections N] [--admin-max-per-source N]
              [--late-retention-days JOURS]
```

| Opzione | Obbligatoria | Predefinito | Valore |
| --- | --- | --- | --- |
| `--data DIR` | sì | | Directory dei dati creata da `init`. |
| `--listen IP:PORT` | sì | nessuno | Ascolto della porta dei dispositivi. |
| `--cert PEM` | sì | | Certificato (catena) della porta dei dispositivi. |
| `--key PEM` | sì | | Chiave privata di questo certificato. |
| `--admin-listen IP:PORT` | sì | nessuno | Ascolto della porta di amministrazione, distinta dalla porta dei dispositivi. |
| `--admin-cert PEM` | sì | | Certificato della porta di amministrazione. |
| `--admin-key PEM` | sì | | Chiave privata di questo certificato. |
| `--admin-client-ca PEM` | sì | | Autorità che emette i certificati client degli amministratori. |
| `--max-connections N` | no | 1.024 | da 1 a 65.536. |
| `--max-per-source N` | no | 32 | da 1 a 65.536, al massimo `--max-connections`. |
| `--auth-timeout SECONDES` | no | 60 | da 10 a 3.600. |
| `--admin-max-connections N` | no | 16 | da 1 a 65.536. |
| `--admin-max-per-source N` | no | 4 | da 1 a 65.536, al massimo `--admin-max-connections`. |
| `--late-retention-days JOURS` | no | 30 | da 8 a 365, in cifre (da 1 a 3). |

!!! info "Prossima versione"

    `--audit-file-max-mib N`: dimensione oltre la quale il registro di audit cambia file, in MiB.
    Da 1 a 1.024, 64 per impostazione predefinita ([Registro di audit](audit.md)).

I limiti vengono controllati prima di qualsiasi lettura di chiavi e apertura di porte.
All'avvio, `hirzlad` mostra gli indirizzi di ascolto, lo stato sigillato, la conservazione
delle operazioni tardive e i limiti applicati. Il processo resta in esecuzione fino a
`hirzlad admin arreter` o a un segnale.

## `hirzlad admin` { #hirzlad-admin }

```text
hirzlad admin COMMANDE OPTIONS [options propres]
hirzlad admin aide
```

Client della porta di amministrazione (ADR 0053). I comandi e le opzioni restano in francese; i
messaggi seguono `HIRZLA_LANG`, poi le variabili di lingua del sistema, in francese, inglese,
spagnolo, italiano o tedesco (ADR 0096). I file locali vengono letti e controllati **prima** della
connessione: un input non valido non invia nulla. Output sullo standard error; codice 0 in caso di
successo, 1 in caso di rifiuto (`errore: …` in italiano).
`aide`, `--help`, `-h` o nessun comando mostrano l'utilizzo.

### Opzioni comuni, tutte obbligatorie { #options-communes-toutes-obligatoires }

| Opzione | Valore |
| --- | --- |
| `--serveur IP:PORT` | Indirizzo della porta di amministrazione, mai un nome. |
| `--nom NOM` | Nome iscritto nel certificato della porta di amministrazione (mai risolto). |
| `--ac PEM` | Autorità che ha emesso il certificato della porta di amministrazione. |
| `--certificat PEM` | Il Suo certificato di amministratore, emesso da `--admin-client-ca`. |
| `--cle PEM` | Chiave privata di questo certificato. |

### Comandi { #commandes }

| Comando | Opzioni specifiche | Server dissigillato richiesto | Effetto |
| --- | --- | --- | --- |
| `etat` | nessuna | no | Mostra lo stato (sigillato o dissigillato), le parti ricevute («k sur T» dopo la prima), l'identificativo del server e l'impronta SHA-384 della sua chiave. |
| `desceller` | `--part FICHIER` (al massimo 64 KiB) | no | Consegna la parte di un depositario. Mostra lo stato dopo la parte. |
| `creer-compte` | `--membre FICHIER` (al massimo 64 KiB), `--empreinte E` (facoltativa, consigliata) | sì | Iscrive la chiave di membro esportata da `hirzla serveur identite --sortie`. Con `--empreinte`, confronta prima l'impronta (20 caratteri base32, spazi e trattini ignorati) e rifiuta senza creare nulla se non coincide. |
| `point-de-controle` | `--sortie FICHIER` (mai sovrascritto) | sì | Fa firmare un punto di controllo del registro di audit, lo iscrive nel registro e lo scrive nel file. |
| `arreter` | nessuna | no | Arresto ordinato: gli ascolti cessano, le connessioni terminano, il processo esce. |
| `casier-de-politique` | `--casier ID` (32 caratteri esadecimali), `--empreinte E` | sì | Dalla versione 2.3.0. Registra una sola volta l'armadietto dei criteri dell'organizzazione. |

### Messaggi di rifiuto { #messages-de-refus }

| Messaggio | Causa |
| --- | --- |
| `option manquante : --…` | Opzione obbligatoria assente. |
| `option inconnue pour COMMANDE : --…` | Opzione non prevista per questo comando. |
| `--serveur attend une adresse IP:PORT, jamais un nom.` | Nome host passato a `--serveur`. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Rete, `--nom`, `--ac` o certificato client. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Comando che richiede un server dissigillato. |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Parte non valida o già ricevuta. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum raggiunto ma directory dei dati illeggibile; le parti vanno consegnate di nuovo. |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | `--empreinte` non corrisponde al file. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Account già esistente o chiave non valida. |
| `écriture impossible (le fichier existe-t-il déjà ?) : …` | `--sortie` indica un file esistente o una cartella non accessibile. |

## `hirzla-audit-verify` { #hirzla-audit-verify }

```text
hirzla-audit-verify --key FICHIER [options] JOURNAL
```

Verifica offline un registro di audit Hirzla: catena SHA3-256 completa, punti di controllo
firmati (ECDSA P-384 e ML-DSA-87) dalla chiave fornita, ultimo evento coperto da un punto di
controllo. Non apre alcuna connessione e scrive solo sui propri output standard.

| Opzione | Obbligatoria | Valore |
| --- | --- | --- |
| `--key FICHIER` | sì | Chiave di verifica del custode: 2.691 byte grezzi o in esadecimale. Il suo SHA-384 viene mostrato nel riepilogo ([ottenere la chiave del server](audit.md)). |
| `--keeper GARDIEN` | no | Custode atteso: `server` (predefinito) o `device`. |
| `--known-checkpoint FICHIER` | no, ripetibile | Punto di controllo conservato fuori dal registro (CBOR grezzo o esadecimale, o campo `cbor` dell'esportazione JSON). Accetta anche così com'è il file scritto da `hirzlad admin point-de-controle` (dalla versione 2.3.0; vedere [Registro di audit](audit.md)). |
| `--known-head SEQ:HEX` | no, ripetibile | Testa nota proveniente da una fonte di fiducia (SIEM): numero di sequenza e hash di 32 byte in esadecimale. |
| `--scope-locker HEX` | no, ripetibile | Conserva solo gli eventi di questo armadietto (16 byte in esadecimale); gli altri sono mascherati, la catena resta verificabile. |
| `--export FORMAT` | no | `json`, `cef`, `syslog` o `native`. Dopo la verifica, scrive il registro sullo standard output in questo formato; il riepilogo passa sullo standard error. |
| `--syslog-host NOM` | no | Campo HOSTNAME dei messaggi syslog, `-` per impostazione predefinita. |
| `-h`, `--help` | no | Mostra l'aiuto. |

!!! info "Prossima versione"

    Si possono indicare più registri di seguito, dal più vecchio al più recente:
    `hirzla-audit-verify --key FICHIER [options] JOURNAL...`. `--known-checkpoint` si applica al
    registro nominato dal punto di controllo, che deve essere tra i file indicati. `--known-head`
    e `--export native` ammettono un solo registro.

| Codice di uscita | Significato |
| --- | --- |
| 0 | Registro valido (o aiuto mostrato). |
| 1 | Registro non valido: `Journal invalide : …` sullo standard error, con la sequenza in causa. |
| 2 | Errore di utilizzo o di lettura: `Erreur : …` seguito dall'aiuto. |

Principali motivi di rifiuto: `chaîne rompue à la séquence N`, `point de contrôle non signé par
la clé épinglée`, `événements non couverts par un point de contrôle à partir de la séquence N`,
`la tête connue de la séquence N est absente : journal tronqué ou réécrit`, `fichier tronqué`,
`version ou type d'événement inconnu` (strumento più vecchio del server).

## Directory dei dati { #repertoire-de-donnees }

| File | Ruolo |
| --- | --- |
| `hirzlad.seal` | Intestazione in chiaro (identificativo, sigillo, chiave pubblica di verifica, chiavi sigillate, versione della directory). |
| `records.log` | Record sigillati. |
| `records.log.tmp` | Riscrittura in corso, eliminata all'avvio se rimane. |
| `audit/server.log` | Registro di audit, in chiaro. |
| `audit/server-*.log` | Registri di audit chiusi dalla rotazione, in chiaro (prossima versione). |
| `hirzlad.lock` | Lock esclusivo; non eliminarlo mentre il servizio è attivo. |

Versione della directory: 5 fino alla versione 2.2.0; 6 dalla 2.3.0, dalla registrazione
dell'armadietto dei criteri (da `init` per un nuovo server), in modo irreversibile
([Aggiornare](mise-a-jour.md)).
