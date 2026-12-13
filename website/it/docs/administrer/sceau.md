---
title: Sigillo, depositari e dissigillo
description: "Come il sigillo a quorum protegge la chiave radice di hirzlad, server di Hirzla: scegliere i depositari, custodire le parti, dissigillare all'avvio."
---

# Sigillo, depositari e dissigillo

Questa pagina spiega il sigillo di `hirzlad` e la procedura di dissigillo che i depositari
seguono a ogni avvio del server.

Il **sigillo** protegge la chiave radice del server. Questa chiave è suddivisa con lo schema di
Shamir tra `N` **depositari**: `T` parti su `N` bastano a ricostituirla. Ogni parte è firmata,
e il server verifica la firma rispetto a una chiave fissata all'inizializzazione. Il sigillo è
presente dalla versione 1.0.0.

## Cosa il sigillo protegge, e cosa non protegge { #ce-que-le-sceau-protege-et-ce-quil-ne-protege-pas }

| La chiave radice del server apre | Non apre |
| --- | --- |
| La chiave di archiviazione, che sigilla una seconda volta ogni record di `records.log` | I segreti dei membri: sono cifrati end-to-end con chiavi di armadietto che il server non detiene mai |
| La chiave di firma del server (teste del registro di trasparenza, punti di controllo del registro di audit) | Le chiavi dei membri e dei loro dispositivi |

Senza quorum, una copia della directory dei dati mostra solo l'intestazione `hirzlad.seal` e il
registro di audit, entrambi in chiaro, e dei record sigillati.

## Scegliere i depositari e la soglia { #choisir-les-depositaires-et-le-seuil }

- La soglia `T` vale almeno 2; il numero di parti `N` va da `T` a 255.
- Scelga `N` maggiore di `T` per tollerare l'assenza o la perdita di depositari: con 3 su 5,
  possono mancare due parti.
- Scelga persone raggiungibili rapidamente: ne servono `T` a **ogni** riavvio, anche dopo un
  guasto o un aggiornamento.
- Un depositario non deve per forza essere amministratore, ma deve poter consegnare la propria
  parte tramite la porta di amministrazione, il che richiede un certificato di amministratore
  (veda più sotto).

La soglia e il numero di parti sono fissati all'inizializzazione. Nessun comando permette di
rigenerare le parti di un server esistente.

!!! warning "Limitazione"
    Una parte persa non può essere sostituita, e una parte compromessa non può essere
    revocata. Se restano disponibili meno di `T` parti, il server non può più essere
    dissigillato: occorre installarne uno nuovo, e ogni membro dovrà unirsi a esso.

## Custodire le parti { #garder-les-parts }

- Un file `share-N.bin` è una parte **in chiaro**, senza password. Lo conservi offline, sotto
  la responsabilità del suo depositario (cassaforte fisica, supporto cifrato).
- Non riunisca mai `T` parti nello stesso luogo al di fuori di un dissigillo.
- Non conservi le parti insieme ai backup della directory dei dati.
- Dopo l'inizializzazione, cancelli la cartella `--shares-out` dal server.

## Dissigillare il server { #desceller-le-serveur }

`hirzlad serve` si avvia sempre **sigillato**. Finché lo è:

- la porta dei dispositivi risponde «non disponibile» a ogni richiesta;
- la porta di amministrazione accetta in modo utile solo `etat`, `desceller` e `arreter`.

Ogni depositario consegna la propria parte da una postazione che detiene un certificato di
amministratore emesso dall'autorità `--admin-client-ca`. Prepari le opzioni comuni una volta:

```sh
ADM="--serveur 10.0.0.10:7444 --nom hirzlad-admin.exemple.fr --ac ac-admin.pem \
     --certificat administrateur.pem --cle administrateur.key"
```

- `--serveur`: indirizzo IP e porta di amministrazione, mai un nome.
- `--nom`: nome iscritto nel certificato della porta di amministrazione (non viene mai
  risolto).
- `--ac`: autorità che ha emesso il certificato della porta di amministrazione.

1. Verifichi lo stato:

    ```sh
    hirzlad admin etat $ADM
    ```

    ```text
    État : scellé
    Parts reçues : 0
    Serveur : c5ef0db49dc1d6c92d0c09314c1c3577
    Empreinte de la clé du serveur : 82d19af0…8410e9c
    ```

    L'impronta mostrata è lo SHA-384 completo in esadecimale (`server_key_fingerprint`
    all'inizializzazione). La confronti con quella che ha annotato.

2. Ogni depositario consegna la propria parte:

    ```sh
    hirzlad admin desceller $ADM --part share-2.bin
    ```

    ```text
    Part acceptée.
    État : scellé
    Parts reçues : 1 sur 3
    ```

    La soglia compare dopo la prima parte accettata.

3. Alla `T`-esima parte, il server si dissigilla:

    ```text
    Part acceptée.
    État : descellé
    Parts reçues : 0
    ```

    Rilegge allora tutto il proprio stato in memoria, apre il registro di audit (lo crea al
    primo dissigillo), vi iscrive le connessioni di amministrazione viste durante lo stato
    sigillato, poi serve le postazioni. Il tempo di rilettura dipende dal volume conservato.

4. Il depositario cancella la propria parte dalla postazione di amministrazione se non si
   trovava su un supporto rimovibile.

### Rifiuti possibili { #refus-possibles }

| Messaggio | Causa |
| --- | --- |
| `part refusée : elle n'appartient pas à ce serveur, est altérée ou a déjà été remise.` | Parte di un altro server, file modificato, o parte già ricevuta dall'avvio. |
| `le serveur n'a pas pu se desceller (stockage indisponible).` | Quorum raggiunto, ma la directory dei dati non è stata aperta. Le parti ricevute vengono dimenticate: occorre consegnarle di nuovo. |
| `connexion impossible : serveur injoignable, certificat du serveur non reconnu ou certificat d'administrateur refusé.` | Indirizzo, `--nom`, `--ac` o certificato client errati, oppure filtraggio di rete. |
| `le serveur est scellé ou indisponible : descellez-le d'abord.` | Comando che richiede un server dissigillato (`creer-compte`, `point-de-controle`…). |

Una parte consegnata durante un avvio vale solo per quell'avvio. Dopo un arresto, il conteggio
riparte da zero.

## Connessioni di amministrazione durante lo stato sigillato { #connexions-dadministration-pendant-le-scellement }

Il registro di audit viene aperto solo al dissigillo. Le connessioni alla porta di
amministrazione viste prima (riuscite e fallite) vengono tenute in coda, al massimo 256
fallimenti e 256 successi, poi iscritte al dissigillo. Oltre questo limite, il registro riceve
l'evento `admin_events_dropped` con il numero di eventi persi (versione 2.2.0). Lo annoti: è il
segno di tentativi ripetuti sulla porta di amministrazione.

## Arrestare il server { #arreter-le-serveur }

| Mezzo | Effetto |
| --- | --- |
| `hirzlad admin arreter $ADM` | Arresto ordinato: gli ascolti cessano, le connessioni terminano la loro richiesta, il processo esce. Funziona anche con il server sigillato. |
| `SIGTERM` o `SIGINT` (`systemctl stop`, ++ctrl+c++) | Arresto immediato. Ogni scrittura confermata è già su disco; un record incompleto viene troncato all'avvio successivo. |

Nessun evento di arresto viene iscritto nel registro di audit; l'avvio successivo iscrive
`log_resumed`. In entrambi i casi, il server si riavvia sigillato.

!!! warning "Non ancora disponibile"
    Specificato (ADR 0028) ma non ancora implementato: sigillo tramite modulo hardware
    (HSM PKCS#11) o tramite TPM. Esiste solo il sigillo a quorum; `init` lo sceglie sempre.

## Vedere anche { #voir-aussi }

- [Installare e inizializzare `hirzlad`](installer.md)
- [Riferimento di `hirzlad admin`](reference.md)
- [ADR 0028, server `hirzlad`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0028-serveur-hirzlad.md) (in francese)
