---
title: Server, dispositivi e approvazioni da riga di comando
description: "Collegare una cassaforte a un server hirzlad con la CLI: invito, sincronizzazione, armadietti condivisi e ruoli, approvazioni, quarantena, dispositivi."
---

# Server, dispositivi, approvazioni e organizzazione

Questa pagina descrive i comandi `hirzla` della modalità Server: collegare la cassaforte a un
server `hirzlad`, sincronizzare, condividere armadietti, raccogliere l'approvazione di altri
proprietari, gestire la quarantena e i Suoi dispositivi. Il server è cieco: trasporta operazioni
cifrate e non vede alcun segreto. Per i concetti, vedere
[Unirsi a un server](../equipe/index.md) e
[Armadietti condivisi e ruoli](../equipe/casiers-partages.md).

Questi comandi si rivolgono alla cassaforte scelta (`--coffre`, vedere [Primi passi](index.md)),
che deve essere sbloccata.

## Notazioni { #notations }

| Notazione | Significato |
| --- | --- |
| `CASIER` | Nome di un armadietto condiviso, o inizio del suo identificativo (almeno 4 cifre esadecimali). |
| `MEMBRE` | Identificativo di un membro del server (32 cifre esadecimali), mostrato da `serveur identite` o `serveur chercher`. |
| `ROLE` | `proprietaire`, `gestionnaire`, `editeur`, `lecteur`, `sans-divulgation`, `auditeur` (sono accettate le forme accentate `propriétaire` ed `éditeur`). |
| `DEMANDE`, `ACCORD`, `LIEN` | Il testo stesso (`hirzla-demande:…`, `hirzla-accord:…`, `hirzla-invitation:…`), oppure `@FICHIER` per leggerlo da un file. |
| `ID` | Inizio dell'identificativo di una richiesta di approvazione (almeno 4 cifre esadecimali). |
| `OP` | Inizio dell'identificativo di un'operazione in quarantena (almeno 8 cifre esadecimali). |
| `APPAREIL` | Identificativo di un dispositivo (32 cifre esadecimali), mostrato da `appareil liste`. |

## Collegare la cassaforte a un server { #rattacher-le-coffre-a-un-serveur }

### `serveur identite` { #serveur-identite }

Mostra il Suo identificativo di membro, il Suo nome visualizzato, l'impronta della Sua chiave di
membro (gruppi di 5 caratteri), la postazione e il suo codice di controllo.

```text
hirzla serveur identite [--sortie FICHIER]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--sortie` | file | nessuno | Scrive la Sua chiave pubblica di membro in FICHIER, da consegnare all'amministratore del server. |

```sh
hirzla serveur identite --sortie ma-cle.pub
```

Trasmetta all'amministratore anche l'impronta mostrata, attraverso un altro canale (a voce, per
esempio): la confronterà prima di creare il Suo account.

### `serveur rejoindre` { #serveur-rejoindre }

Collega la cassaforte al server. Forma abituale, con il link di invito fornito dall'amministratore
(indirizzo, autorità del sito e impronta del server in un unico testo):

```text
hirzla serveur rejoindre LIEN
hirzla serveur rejoindre ADRESSE --ac PEM [--empreinte E]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `LIEN` | `hirzla-invitation:…` o `@FICHIER` | nessuno | Link di invito. L'impronta che contiene viene confrontata con la chiave presentata dal server prima di qualsiasi invio. |
| `ADRESSE` | `hirzla://hôte[:port]` | nessuno | Indirizzo del server, senza link di invito. |
| `--ac` | file PEM | obbligatorio con ADRESSE | Certificato dell'autorità del sito. |
| `--empreinte` | 20 caratteri | nessuna | Impronta del server. Senza di essa, il server viene registrato come non verificato e nulla gli viene inviato prima di `serveur confirmer`. |

```sh
hirzla serveur rejoindre @invitation.txt
```

Per creare direttamente una nuova cassaforte collegata, oppure aggiungere questo dispositivo al
Suo account, vedere [`coffres rejoindre` e `coffres enroler`](coffre.md#coffres-rejoindre).

### `serveur confirmer` { #serveur-confirmer }

Conferma l'impronta del server, verificata fuori banda con l'amministratore. Necessario solo dopo
`serveur rejoindre ADRESSE` senza `--empreinte`.

```text
hirzla serveur confirmer EMPREINTE
```

EMPREINTE: 20 caratteri (lettere dalla A alla Z e cifre da 2 a 7).

```sh
hirzla serveur confirmer ABCDEFGHIJKLMNOPQRST
```

Se l'impronta mostrata è diversa da quella che l'amministratore Le ha trasmesso, non confermi e
lo avvisi.

### `serveur invitation` { #serveur-invitation }

Dalla 2.1.0. Mostra il link di invito del server collegato. In un terminale, ne mostra anche il
codice QR, da scansionare con il dispositivo da aggiungere.

```text
hirzla serveur invitation
```

```sh
hirzla serveur invitation
```

## Sincronizzare { #synchroniser }

### `serveur etat` e `serveur sync` { #serveur-etat-et-serveur-sync }

```text
hirzla serveur etat
hirzla serveur sync
```

| Comando | Effetto |
| --- | --- |
| `serveur etat` | Indirizzo del server, impronta (verificata o meno), stato del registro delle chiavi e, per ogni armadietto condiviso: identificativo, nome, il Suo ruolo, modifiche da inviare, in attesa, in quarantena, accesso revocato, scritture congelate. In modalità Self: «Aucun serveur rattaché (mode Self).» (*Nessun server collegato (modalità Self).*) |
| `serveur sync` | Sincronizza gli armadietti condivisi e mostra, per ogni armadietto, le operazioni ricevute, inviate, rifiutate e un eventuale accesso revocato. |

```sh
hirzla serveur sync
```

Solo gli armadietti condivisi vanno sul server; l'armadietto personale non viene mai
sincronizzato. Vedere [Quarantena, congelamento, registro sospetto](../equipe/alertes.md) per gli
stati segnalati.

## Identificare gli altri membri { #identifier-les-autres-membres }

### `serveur nom` { #serveur-nom }

Assegna alla Sua chiave di membro il nome visualizzato dagli altri membri (al massimo 64 byte),
firmato dalla Sua chiave e iscritto nel registro. Un membro compare nella ricerca solo dopo aver
iscritto il proprio nome.

```text
hirzla serveur nom NOM
```

`""` rimuove il nome.

```sh
hirzla serveur nom "Camille Martin"
```

### `serveur chercher` { #serveur-chercher }

Cerca membri in base al loro nome visualizzato. Ogni riga riporta l'identificativo del membro, la
sua impronta, se è stata confrontata, e il suo nome.

```text
hirzla serveur chercher TEXTE
```

```sh
hirzla serveur chercher camille
```

Un nome non prova nulla: confronti l'impronta con la persona prima di condividere.

### `serveur verifier` { #serveur-verifier }

Registra che ha confrontato fuori banda l'impronta di un membro.

```text
hirzla serveur verifier MEMBRE EMPREINTE
```

```sh
hirzla serveur verifier 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e ABCDE-FGHIJ-KLMNO-PQRST
```

## Armadietti condivisi { #casiers-partages }

### `casier creer`, `casier membres`, `casier ajouter`, `casier retirer` { #casier-creer-casier-membres-casier-ajouter-casier-retirer }

```text
hirzla casier creer NOM
hirzla casier membres CASIER
hirzla casier ajouter CASIER MEMBRE ROLE [--empreinte E]
hirzla casier retirer CASIER MEMBRE
```

| Comando | Effetto |
| --- | --- |
| `casier creer` | Crea un armadietto condiviso. |
| `casier membres` | Elenca i membri dell'armadietto, il loro ruolo e le loro postazioni. |
| `casier ajouter` | Assegna un ruolo a un membro, o ne cambia il ruolo. |
| `casier retirer` | Rimuove un membro dall'armadietto. |

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--empreinte` | impronta | nessuna | Solo `casier ajouter`: impronta attesa della chiave del membro. |

```sh
hirzla casier creer "Exploitation"
hirzla casier ajouter Exploitation 0f3c5a7e9b1d2c4f6a8e0b3d5f7a9c1e editeur
```

Ruoli e diritti: [Armadietti condivisi e ruoli](../equipe/casiers-partages.md). Un armadietto
condiviso non si esporta: si esportano solo l'armadietto personale e gli armadietti locali
(importati) ([`casier exporter`](secrets.md#casier-exporter)).

### `quarantaine` { #quarantaine }

Elenca le operazioni in quarantena di un armadietto (scritte mentre il loro autore veniva
rimosso, o ramo divergente), oppure le accetta o le rifiuta. Riservato ai proprietari.

```text
hirzla quarantaine CASIER
hirzla quarantaine CASIER accepter OP…
hirzla quarantaine CASIER rejeter OP…
```

```sh
hirzla quarantaine Exploitation rejeter 9a1b2c3d
```

## Approvazioni tra proprietari { #accords-entre-proprietaires }

Alcune azioni su un armadietto condiviso richiedono l'approvazione di altri proprietari (quorum):
rimuovere un proprietario con maggiore anzianità, cambiarne il ruolo, cambiare il quorum. Vedere
[Approvazioni e quorum](../equipe/accords.md).

### `accord preparer` { #accord-preparer }

Prepara la richiesta e la scrive sullo standard output (`hirzla-demande:…`).

```text
hirzla accord preparer CASIER retrait MEMBRE
hirzla accord preparer CASIER role MEMBRE ROLE
hirzla accord preparer CASIER quorum N
```

```sh
hirzla accord preparer Exploitation quorum 3 > demande.txt
```

### `accord envoyer`, `accord recues`, `accord repondre` { #accord-envoyer-accord-recues-accord-repondre }

Scambio delle richieste tramite il server, che le trasporta sigillate e non può né leggerle né
firmarle.

```text
hirzla accord envoyer ID
hirzla accord recues
hirzla accord repondre ID accepter|refuser
```

| Comando | Effetto |
| --- | --- |
| `accord envoyer` | Invia la richiesta agli altri proprietari. |
| `accord recues` | Elenca le richieste ricevute, da esaminare. |
| `accord repondre` | Firma (`accepter`, dopo aver digitato `oui`) o rifiuta una richiesta ricevuta, e rinvia la risposta. |

Sono accettate le forme accentate `reçues` e `répondre`.

```sh
hirzla accord recues
hirzla accord repondre 7c41 accepter
```

Prima di accettare, verifichi a voce che la richiesta provenga davvero dal suo autore. Dopo
`accord envoyer`, la CLI 2.2.0 suggerisce «hirzla sync»: il comando esatto è `hirzla serveur sync`
(corretto nella prossima versione).

### `accord voir`, `accord signer`, `accord ajouter` { #accord-voir-accord-signer-accord-ajouter }

Scambio tramite copia, senza passare dal server.

```text
hirzla accord voir DEMANDE
hirzla accord signer DEMANDE
hirzla accord ajouter ACCORD
```

| Comando | Effetto |
| --- | --- |
| `accord voir` | Mostra che cosa farebbe la richiesta (armadietto, azione, richiedente) e se può firmarla, senza firmarla. |
| `accord signer` | Firma la richiesta e scrive l'approvazione (`hirzla-accord:…`) da restituire al richiedente. Non chiede **alcuna conferma**: esegua prima `accord voir`. |
| `accord ajouter` | Allega un'approvazione ricevuta alla Sua richiesta. |

```sh
hirzla accord voir @demande.txt
hirzla accord signer @demande.txt > accord.txt
```

### `accord liste`, `accord appliquer`, `accord annuler` { #accord-liste-accord-appliquer-accord-annuler }

```text
hirzla accord liste [CASIER]
hirzla accord appliquer ID
hirzla accord annuler ID
```

| Comando | Effetto |
| --- | --- |
| `accord liste` | Richieste in corso e approvazioni raccolte, per tutti gli armadietti o per uno solo. |
| `accord appliquer` | Pubblica l'azione quando il quorum è raggiunto. |
| `accord annuler` | Abbandona una richiesta. |

```sh
hirzla accord appliquer 7c41
```

## I Suoi dispositivi { #vos-appareils }

Vedere [I Suoi dispositivi](../equipe/appareils.md).

### `appareil liste` { #appareil-liste }

Dalla 2.1.0. Elenca i Suoi dispositivi: identificativo, stato (revocato o meno), codice mostrato
al momento dell'adesione all'account, data di registrazione e numero di armadietti. Utile per
ritrovare un telefono perso o rubato.

```text
hirzla appareil liste
```

```sh
hirzla appareil liste
```

### `appareil ajouter` { #appareil-ajouter }

Dalla 2.1.0. Certifica un nuovo dispositivo nel Suo account, da un dispositivo di certificazione
collegato al server. Richiede un terminale.

```text
hirzla appareil ajouter CODE
```

CODE: codice di 20 caratteri mostrato dal nuovo dispositivo (`hirzla coffres enroler`). Confronti
l'impronta della Sua chiave di membro mostrata sui due dispositivi, digiti `oui`, poi la CLI
attende al massimo 10 minuti che il nuovo dispositivo termini. La Sua postazione deve avere almeno
un armadietto condiviso; il nuovo dispositivo riceve gli armadietti condivisi, non il Suo armadietto
personale.

```sh
hirzla appareil ajouter ABCD2EFGH3IJKL4MNOP5
```

### `appareil revoquer` { #appareil-revoquer }

Revoca un altro dispositivo registrato a Suo nome (perso, rubato o sconosciuto), da un
dispositivo di certificazione. Le chiavi degli armadietti interessati vengono rinnovate. La revoca
è definitiva.

```text
hirzla appareil revoquer APPAREIL [--oui]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--oui` | nessuno | assente | Senza richiesta di conferma. Obbligatoria fuori da un terminale. |

```sh
hirzla appareil revoquer 5e0d1f2a3b4c5d6e7f8091a2b3c4d5e6
```

## Organizzazione { #organisation }

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

I comandi `organisation` gestiscono i tipi di account (interno, fornitore esterno, macchina) e il
criterio dell'organizzazione di un server. Non sono presenti in alcuna versione pubblicata; la
loro forma può ancora cambiare. Vedere
[Tipi di account e criterio dell'organizzazione](../equipe/organisation.md).

```text
hirzla organisation politique
hirzla organisation creer-politique
hirzla organisation confirmer EMPREINTE
hirzla organisation comptes
hirzla organisation type MEMBRE interne|prestataire|machine [--echeance DATE]
hirzla organisation proposer FICHIER
```

| Comando | Effetto previsto |
| --- | --- |
| `organisation politique` | Criterio applicato alla cassaforte: tipo di account, scadenza, armadietto del criterio, regole e impostazioni applicate. |
| `organisation creer-politique` | Crea l'armadietto del criterio (una sola volta) e scrive il suo identificativo e la sua impronta, da trasmettere all'amministratore del server. |
| `organisation confirmer` | Conferma l'impronta dell'armadietto del criterio, confrontata fuori banda. |
| `organisation comptes` | Account e tipi (proprietari dell'armadietto del criterio). |
| `organisation type` | Assegna il tipo a un account. `--echeance`: `AAAA-MM-JJ` (fine del giorno, UTC) o `AAAA-MM-JJTHH:MMZ`, solo per `prestataire` o `machine`. |
| `organisation proposer` | Legge un file di regole (sezioni `[interne]`, `[prestataire]`, `[machine]`, righe `clé = valeur`) e prepara una richiesta di approvazione da far firmare ad altri proprietari. |
