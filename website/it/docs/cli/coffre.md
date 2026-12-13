---
title: Casseforti, sblocco e recupero da riga di comando
description: "Creare, sbloccare e bloccare una cassaforte per password con hirzla: più casseforti, Windows Hello, Touch ID, FIDO2, kit di recupero."
---

# Casseforti, sblocco e recupero

Questa pagina descrive i comandi `hirzla` che creano, sbloccano e bloccano una cassaforte,
gestiscono più casseforti su una postazione, aggiungono metodi di sblocco hardware, creano un kit
di recupero, cambiano la password principale ed eliminano una cassaforte. Per la posizione della
CLI e la scelta della cassaforte (`--coffre`), vedere [Primi passi](index.md).

## Creare e sbloccare una cassaforte { #creer-et-ouvrir-un-coffre }

### `init` { #init }

Crea la cassaforte e la sblocca. La nuova password principale viene richiesta due volte.

```text
hirzla init [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--kdf-memory` | KiB | calibrato dal nucleo | Memoria di Argon2id (da 65 536 a 4 194 304 KiB). Va con `--kdf-passes`. |
| `--kdf-passes` | numero | calibrato dal nucleo | Passaggi di Argon2id (da 3 a 64). Va con `--kdf-memory`. |
| `--kdf-lanes` | numero | 1 | Parallelismo di Argon2id (da 1 a 16). Assente dall'aiuto della CLI. |

`init` crea la cassaforte nella posizione predefinita, oppure in quella indicata da `--vault`. Se
la cassaforte indicata è già registrata nell'elenco delle casseforti, `init` rimanda a
`hirzla coffres creer`.

```sh
hirzla init
```

`init` non impone una lunghezza minima alla password principale: la scelga con cura
([Scegliere una password principale](../guides/mot-de-passe-maitre.md)).

### `unlock` { #unlock }

Sblocca la cassaforte con la password principale. Avvia il nucleo se necessario.

```text
hirzla unlock
hirzla unlock --materiel [RANG]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--materiel` | `RANG` facoltativo | primo metodo utilizzabile | Sblocca con Windows Hello, Touch ID o una chiave di sicurezza FIDO2 invece della password. Dalla 1.1.0. |

Con `--materiel`, viene richiesto il PIN della chiave FIDO2 se ne prevede uno, poi la CLI mostra
l'istruzione per il gesto («Touchez votre clé…», *Tocchi la Sua chiave…*). In caso di errore, la
password principale sblocca sempre la cassaforte.

Risposta: «Coffre ouvert. Verrouillage automatique après N s d'inactivité.» (*Cassaforte
sbloccata. Blocco automatico dopo N s di inattività.*)

```sh
hirzla unlock --materiel
```

Una cassaforte vincolata a un'altra postazione (vedere
[`methods bind`](#methods-bind-et-methods-unbind)) non si sblocca qui con la sola password: la CLI
rimanda a `hirzla recovery unlock`.

### `lock`, `stop`, `status` { #lock-stop-status }

```text
hirzla lock
hirzla stop
hirzla status
```

| Comando | Effetto |
| --- | --- |
| `lock` | Blocca la cassaforte. Risposta: «Coffre verrouillé.» (*Cassaforte bloccata.*) |
| `stop` | Blocca la cassaforte e arresta il nucleo. |
| `status` | Mostra la cassaforte indicata (alias e percorso se è registrata), la versione del nucleo, lo stato, il blocco automatico, la cancellazione degli appunti e le protezioni della memoria (bloccata, dump vietati, tracciamento vietato). |

Questi tre comandi non accettano opzioni e rispondono senza errore se il nucleo è fermo.

Su Linux, `status` avvisa se la memoria del nucleo non è stata bloccata (limite `LimitMEMLOCK`
del sistema).

### `settings` { #settings }

Mostra le impostazioni della cassaforte; con un'opzione, le modifica e poi le mostra.

```text
hirzla settings [--verrouillage S] [--presse-papiers S] [--veille oui|non] [--session oui|non]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--verrouillage` | secondi, da 30 a 86 400 | 300 | Tempo del blocco automatico dopo inattività. `0` ripristina il tempo predefinito. |
| `--presse-papiers` | secondi, da 5 a 600 | 30 | Tempo prima della cancellazione degli appunti. |
| `--veille` | `oui` o `non` | `oui` | Blocca quando il sistema entra in sospensione. |
| `--session` | `oui` o `non` | `oui` | Blocca quando la sessione viene bloccata. |

Sono accettati anche `yes`, `no`, `1` e `0`.

```sh
hirzla settings --verrouillage 600 --presse-papiers 15
```

## Password principale { #mot-de-passe-maitre }

### `passwd` { #passwd }

Cambia la password principale. Viene richiesta la password attuale, poi la nuova due volte
(almeno 12 caratteri quando viene digitata al terminale).

```text
hirzla passwd
```

Nessuna opzione. Risposta: «Mot de passe maître changé.» (*Password principale cambiata.*)

```sh
hirzla passwd
```

Vedere anche [Kit di recupero e password principale](../utiliser/recouvrement.md).

## Metodi di sblocco { #methodes-de-deverrouillage }

Dalla versione 1.1.0, una cassaforte può essere sbloccata anche con Windows Hello, Touch ID o una
chiave di sicurezza FIDO2 (che deve supportare l'estensione `hmac-secret`). La password principale
resta sempre valida. Una cassaforte accetta al massimo 8 metodi. Vedere
[Bloccare e sbloccare](../utiliser/deverrouillage.md).

### `methods` { #methods }

Elenca i metodi della cassaforte, con il loro rango, e quelli che si possono aggiungere su questa
postazione.

```text
hirzla methods
```

```sh
hirzla methods
```

### `methods add` { #methods-add }

Aggiunge un metodo hardware. La cassaforte deve essere sbloccata; viene richiesta di nuovo la
password principale, poi il gesto (e il PIN di una chiave FIDO2 se ne richiede uno).

```text
hirzla methods add hello|touchid|fido2 [--accepter-risque-classique]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--accepter-risque-classique` | nessuno | assente | Obbligatoria per `hello` e `touchid`. Senza di essa, la CLI mostra l'avvertenza e rifiuta. |

Windows Hello e Touch ID si basano su una crittografia classica: chi avesse letto la chiave
pubblica del metodo nella Sua sessione e disponesse in futuro di un computer quantistico potrebbe
ricavare il segreto di quel metodo e sbloccare una copia della cassaforte presa quel giorno senza
la password principale. Le chiavi FIDO2 non presentano questo rischio.

Risposta: «X ajouté au rang N. Le mot de passe maître reste valable.» (*X aggiunto al rango N.
La password principale resta valida.*)

```sh
hirzla methods add fido2
```

La CLI non aggiunge un metodo TPM: non è distribuito.

### `methods remove` { #methods-remove }

Rimuove un metodo hardware. Si può rimuovere solo l'ultimo metodo aggiunto.

```text
hirzla methods remove RANG
```

```sh
hirzla methods remove 2
```

### `methods bind` e `methods unbind` { #methods-bind-et-methods-unbind }

Dalla 2.1.0. Vincola la cassaforte a questa postazione: la sola password principale non la
sblocca più su un altro dispositivo. Su questa postazione, lo sblocco non cambia. Tra i computer,
solo il Mac (Secure Enclave) lo consente. Questi comandi esistono solo da riga di comando.

```text
hirzla methods bind [--sans-kit]
hirzla methods unbind
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--sans-kit` | nessuno | assente | Accetta di vincolare una cassaforte che non ha un kit di recupero. Senza kit, la cassaforte va persa insieme alla postazione (Mac inizializzato, scheda madre sostituita). |

In entrambi i casi viene richiesta la password principale. `unbind` restituisce alla password
principale la capacità di sbloccare la cassaforte su qualsiasi postazione.

```sh
hirzla recovery create 2 3 /Volumes/USB
hirzla methods bind
```

## Kit di recupero { #kit-de-recouvrement }

Un kit suddivide la possibilità di sbloccare la cassaforte in N frammenti, di cui T sono sufficienti
(condivisione di segreto a soglia). Serve se dimentica la password principale o perde la
postazione di una cassaforte vincolata. Vedere
[Kit di recupero e password principale](../utiliser/recouvrement.md).

```text
hirzla recovery status
hirzla recovery create T N DOSSIER
hirzla recovery unlock PART…
hirzla recovery remove
```

| Comando | Effetto |
| --- | --- |
| `recovery status` | «Kit id : T parts sur N rouvrent le coffre.» (*Kit id: T frammenti su N sbloccano di nuovo la cassaforte.*), oppure l'assenza di kit. |
| `recovery create T N DOSSIER` | Crea un kit di N frammenti (al massimo 16) di cui T sono sufficienti (almeno 2). Scrive i file `hirzla-part-<kit>-<i>.hirzla-part` in DOSSIER, leggibili solo da Lei, senza mai sovrascrivere un file. Un kit precedente smette di funzionare. |
| `recovery unlock PART…` | Sblocca la cassaforte con T frammenti, poi chiede due volte una nuova password principale (almeno 12 caratteri al terminale). Avvia il nucleo se necessario. |
| `recovery remove` | Rimuove il kit: i suoi frammenti non sbloccano più la cassaforte. |

```sh
hirzla recovery create 2 3 ./kit
hirzla recovery unlock /media/cle1/hirzla-part-1a2b-1.hirzla-part /media/cle2/hirzla-part-1a2b-2.hirzla-part
```

Affidi ogni frammento a una persona o a un luogo diverso, mai tutti nello stesso posto.

## Più casseforti { #plusieurs-coffres }

Dalla versione 2.1.0, una postazione può ospitare fino a 16 casseforti. Ciascuna ha il proprio
nucleo, la propria password principale e i propri metodi, e si sblocca separatamente. I comandi
`coffres` ignorano `--coffre` e non sbloccano alcuna cassaforte (tranne `coffres supprimer`).
Vedere [Più casseforti](../utiliser/plusieurs-coffres.md).

L'alias di una cassaforte (da 1 a 64 byte) è leggibile senza sbloccare la cassaforte: non vi
inserisca nulla di riservato.

### `coffres` { #coffres }

Elenca le casseforti registrate e il loro stato. Interroga ogni nucleo in esecuzione, senza
avviarne nessuno.

```text
hirzla coffres
```

Ogni riga riporta `*` per la cassaforte predefinita, l'alias, l'identificativo, lo stato
(sbloccata, bloccata, nucleo fermo, file assente, altra cassaforte in ascolto, nucleo non
raggiungibile), la modalità (Self o Server con il suo indirizzo) e il percorso del file.

```sh
hirzla coffres
```

### `coffres ajouter` { #coffres-ajouter }

Registra una cassaforte esistente con un alias.

```text
hirzla coffres ajouter ALIAS FICHIER [--defaut]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--defaut` | nessuno | assente | La rende la cassaforte predefinita. |

```sh
hirzla coffres ajouter perso ~/coffres/perso.hirzla --defaut
```

### `coffres creer` { #coffres-creer }

Crea un'ulteriore cassaforte e la registra. La nuova password principale viene richiesta due
volte. La cassaforte resta bloccata: la sblocchi con `hirzla --coffre ALIAS unlock`.

```text
hirzla coffres creer ALIAS [FICHIER] [--defaut] [--kdf-memory KIO --kdf-passes N [--kdf-lanes P]]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `FICHIER` | percorso | accanto alla cassaforte predefinita | Posizione della nuova cassaforte. |
| `--defaut` | nessuno | assente | La rende la cassaforte predefinita. |
| `--kdf-memory`, `--kdf-passes`, `--kdf-lanes` | vedere [`init`](#init) | calibrato dal nucleo | Costo di Argon2id. |

```sh
hirzla coffres creer travail
hirzla --coffre travail unlock
```

### `coffres rejoindre` { #coffres-rejoindre }

Crea una cassaforte e la collega al server `hirzlad` di un link di invito, con un nuovo account.
Se il collegamento non riesce, la cassaforte viene conservata e registrata.

```text
hirzla coffres rejoindre ALIAS LIEN [FICHIER] [--defaut]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `LIEN` | testo `hirzla-invitation:…` o `@FICHIER` | nessuno | Link fornito dall'amministratore del server. |
| `FICHIER` | percorso | accanto alla cassaforte predefinita | Posizione della nuova cassaforte. |
| `--defaut` | nessuno | assente | La rende la cassaforte predefinita. |

```sh
hirzla coffres rejoindre equipe @invitation.txt
```

Vedere [Unirsi a un server](../equipe/index.md).

### `coffres enroler` { #coffres-enroler }

Aggiunge questo dispositivo al **Suo account esistente** sul server del link. Richiede un
terminale.

```text
hirzla coffres enroler ALIAS LIEN [FICHIER] [--defaut]
```

Opzioni: come `coffres rejoindre`.

Procedura:

1. La CLI mostra un codice di controllo.
2. Da un dispositivo già registrato, certifichi questo dispositivo con
   `hirzla appareil ajouter CODE` (vedere [Server e dispositivi](serveur.md#appareil-ajouter)).
   La CLI attende al massimo 10 minuti.
3. Confronti l'impronta mostrata, digiti `oui`, poi scelga due volte la password principale di
   questa cassaforte.

```sh
hirzla coffres enroler portable "hirzla-invitation:…"
```

### `coffres renommer`, `coffres defaut`, `coffres retirer` { #coffres-renommer-coffres-defaut-coffres-retirer }

```text
hirzla coffres renommer ALIAS NOUVEL_ALIAS
hirzla coffres defaut ALIAS
hirzla coffres retirer ALIAS
```

| Comando | Effetto |
| --- | --- |
| `coffres renommer` | Cambia l'alias di una cassaforte registrata. |
| `coffres defaut` | Sceglie la cassaforte dei comandi lanciati senza `--coffre`. |
| `coffres retirer` | Arresta il nucleo della cassaforte e la rimuove dall'elenco. Il file non viene cancellato; ne viene ricordato il percorso. |

```sh
hirzla coffres defaut travail
```

## Eliminare una cassaforte { #supprimer-un-coffre }

### `coffres supprimer` { #coffres-supprimer }

Dalla 2.2.0. Cancella la cassaforte da questo dispositivo: il suo file, il suo file annesso della
modalità Server e le chiavi dei suoi metodi hardware. Richiede un terminale (input e standard
error).

```text
hirzla coffres supprimer ALIAS
```

Nessuna opzione. Procedura:

1. La CLI mostra un'avvertenza e impone un'attesa di 5 secondi.
2. Digiti di nuovo l'alias della cassaforte.
3. La cassaforte viene bloccata, poi viene richiesta la password principale.

Risposta: «Coffre « ALIAS » supprimé de cet appareil.» (*Cassaforte «ALIAS» eliminata da questo
dispositivo.*)

```sh
hirzla coffres supprimer ancien
```

!!! warning "Limitazione"
    L'eliminazione non garantisce la cancellazione fisica dei dati (dischi SSD, file system con
    journaling, backup). In modalità Server, il dispositivo resta registrato sul server: lo revochi
    da un altro dispositivo (`hirzla appareil revoquer`). Vedere
    [Eliminare una cassaforte](../utiliser/supprimer-un-coffre.md).
