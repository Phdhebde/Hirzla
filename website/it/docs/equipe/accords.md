---
title: Approvazioni e quorum
description: "Far approvare da più proprietari la rimozione di un proprietario o un cambio di quorum in un armadietto condiviso Hirzla: preparare, firmare, applicare."
---

# Approvazioni e quorum

In un armadietto condiviso, le azioni che potrebbero privare un proprietario del suo armadietto
richiedono l'approvazione firmata di più proprietari: è il **quorum**. Una sola postazione
compromessa non può quindi estromettere gli altri proprietari. Le richieste e le approvazioni
viaggiano sigillate attraverso il server, che non può né leggerle né firmarle; ogni postazione
verifica ogni firma. Disponibile dalla versione 1.0.0 (ADR 0044 e 0070).

## Le azioni che richiedono un'approvazione { #les-actions-qui-exigent-un-accord }

| Azione | Approvazione richiesta |
| --- | --- |
| Rimuovere un proprietario con **maggiore anzianità** della Sua nell'armadietto | Sì |
| Cambiare il ruolo di un proprietario con maggiore anzianità della Sua | Sì |
| Cambiare il quorum dell'armadietto | Sì, secondo il quorum in vigore |
| Rimuovere un proprietario più recente, o cambiarne il ruolo | No: il più anziano agisce da solo |
| Qualsiasi altra azione (aggiungere un membro, cambiare il ruolo di un non proprietario…) | No |

## Il quorum { #le-quorum }

- Il quorum è il numero di proprietari che devono approvare l'azione, **Lei compreso**. Vale
  **2** per impostazione predefinita e si imposta da 2 a 16, armadietto per armadietto.
- Un'approvazione può venire solo da un **altro proprietario** dell'armadietto, che non sia né il
  richiedente né il membro interessato.
- Con due soli proprietari, il più recente non può quindi rimuovere il più anziano: serve un
  terzo proprietario per firmare.
- Il pannello dei membri ricorda il quorum in vigore: «Quorum : N propriétaires doivent agréer le
  retrait d'un propriétaire plus ancien, un changement de son rôle ou du quorum.» (*Quorum: N
  proprietari devono approvare la rimozione di un proprietario più anziano, un cambio del suo
  ruolo o del quorum.*).

## Preparare una richiesta { #preparer-une-demande }

1. Apra l'armadietto, poi **Membres et rôles** (*Membri e ruoli*).
2. Sulla riga del proprietario interessato, faccia clic su **Demander l'accord pour le retirer…**
   (*Chiedi l'approvazione per rimuoverlo…*) o **Demander l'accord pour changer son rôle…**
   (*Chiedi l'approvazione per cambiarne il ruolo…*) (compaiono quando l'azione richiede
   un'approvazione; **Retirer** (*Rimuovi*) è allora disattivato, con il motivo). Per il quorum,
   faccia clic su **Changer le quorum…** (*Cambia il quorum…*) e inserisca il **Nouveau quorum
   (propriétaires qui doivent agréer)** (*Nuovo quorum (proprietari che devono approvare)*).
3. In **Demander l'accord des propriétaires** (*Chiedi l'approvazione dei proprietari*), faccia
   clic su **Préparer la demande** (*Prepara la richiesta*).

![Pannello Membri: la rimozione di un proprietario più anziano richiede un'approvazione](/assets/captures/membres-accord-requis-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pannello Membri: la rimozione di un proprietario più anziano richiede un'approvazione](/assets/captures/membres-accord-requis-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

L'applicazione mostra «Demande préparée : 1 accord sur N (le vôtre).» (*Richiesta preparata: 1
approvazione su N (la Sua).*), poi come viene inoltrata:

- «Elle est envoyée aux autres propriétaires par le serveur.» (*Viene inviata agli altri
  proprietari tramite il server.*);
- oppure, con il server non raggiungibile, «elle partira à la prochaine synchronisation»
  (*partirà alla prossima sincronizzazione*);
- oppure, in caso di errore, un invito a trasmetterla tramite copia (pulsante **Copier la
  demande**, *Copia la richiesta*).

![Richiesta preparata e inviata agli altri proprietari tramite il server](/assets/captures/demande-preparee-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Richiesta preparata e inviata agli altri proprietari tramite il server](/assets/captures/demande-preparee-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Il membro interessato non viene avvisato dal server.

## Esaminare e firmare una richiesta ricevuta { #examiner-et-signer-une-demande-recue }

Le richieste arrivano con la sincronizzazione, in **Serveur › Accords entre propriétaires ›
Demandes à examiner** (*Server › Approvazioni tra proprietari › Richieste da esaminare*).
Ciascuna indica l'armadietto, l'azione, «Demandée par …» (*Richiesta da …*) con l'impronta del
richiedente, e il «Membre visé» (*Membro interessato*).

![Richieste da esaminare nella vista Server](/assets/captures/demandes-a-examiner-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Richieste da esaminare nella vista Server](/assets/captures/demandes-a-examiner-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

1. **Verifichi a voce** con il richiedente che la richiesta provenga davvero da lui: lo chiami o
   lo incontri.
2. Faccia clic su **Examiner et signer** (*Esamina e firma*), rilegga l'azione, poi confermi.
   L'applicazione annuncia «Accord signé et renvoyé à … par le serveur.» (*Approvazione firmata e
   rinviata a … tramite il server.*).
3. Per rifiutare, faccia clic su **Refuser** (*Rifiuta*): il richiedente viene avvisato del Suo
   rifiuto tramite il server.

![Esame di una richiesta prima della firma](/assets/captures/examiner-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Esame di una richiesta prima della firma](/assets/captures/examiner-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La Sua approvazione è firmata dalla chiave della Sua postazione e vale solo per questa richiesta.
Se Lei è il membro interessato, o se non è più proprietario dell'armadietto, la richiesta viene
mostrata senza pulsante di firma.

## Seguire e applicare la Sua richiesta { #suivre-et-appliquer-votre-demande }

**Serveur › Accords entre propriétaires › Vos demandes** (*… › Le Sue richieste*) elenca le Sue
richieste in corso:

- «Il manque N accord(s)» (*Mancano N approvazioni*) finché il quorum non è raggiunto, poi
  «Quorum atteint» (*Quorum raggiunto*);
- «Refusée par …» (*Rifiutata da …*) se un proprietario ha rifiutato;
- lo stato dell'invio («Envoyée …» (*Inviata …*), «Pas encore envoyée par le serveur» (*Non
  ancora inviata dal server*), «En attente d'envoi : le serveur n'est pas joignable» (*In attesa
  di invio: il server non è raggiungibile*));
- i pulsanti **Copier la demande**, **Envoyer** (*Invia*) o **Renvoyer** (*Invia di nuovo*),
  **Appliquer** (*Applica*) e **Abandonner** (*Abbandona*).

Quando il quorum è raggiunto:

1. Faccia clic su **Appliquer**, poi confermi. L'operazione viene firmata dalla Sua postazione
   con le approvazioni raccolte e inviata subito al server.
2. L'applicazione annuncia «Demande appliquée avec les accords des propriétaires.» (*Richiesta
   applicata con le approvazioni dei proprietari.*).

![Le Sue richieste: quorum raggiunto, la richiesta può essere applicata](/assets/captures/accords-quorum-atteint-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Le Sue richieste: quorum raggiunto, la richiesta può essere applicata](/assets/captures/accords-quorum-atteint-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

**Abandonner** dimentica la richiesta e le approvazioni già raccolte. Una richiesta non scade; il
server conserva la posta delle approvazioni al massimo 30 giorni.

## Scambiare tramite copia, senza passare dal server { #echanger-par-copie-sans-passer-par-le-serveur }

Le richieste e le approvazioni sono anche testi che può trasmettere con un altro mezzo
(messaggistica, chiavetta USB). Espanda **Échanger par copie, sans passer par le serveur**
(*Scambia tramite copia, senza passare dal server*):

| Passaggio | Chi | Dove |
| --- | --- | --- |
| Copiare la richiesta | Richiedente | **Copier la demande**: un testo che inizia con `hirzla-demande:` |
| Firmare | Altro proprietario | **Signer une demande reçue…** (*Firma una richiesta ricevuta…*) › incollare la **Demande reçue** (*Richiesta ricevuta*) › **Examiner** (*Esamina*) (armadietto, azione, richiedente, membro interessato) › **Signer** (*Firma*) › **Copier l'accord** (*Copia l'approvazione*) |
| Restituire l'approvazione | Altro proprietario | Un testo che inizia con `hirzla-accord:`, rinviato al richiedente |
| Aggiungere l'approvazione | Richiedente | Incollare in **Ajouter un accord reçu** (*Aggiungi un'approvazione ricevuta*) › **Ajouter l'accord** (*Aggiungi l'approvazione*), poi **Appliquer** |

![Finestra Firma una richiesta di approvazione, dopo l'esame](/assets/captures/signer-une-demande-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra Firma una richiesta di approvazione, dopo l'esame](/assets/captures/signer-une-demande-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Approvazione firmata, da restituire al richiedente](/assets/captures/accord-signe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Approvazione firmata, da restituire al richiedente](/assets/captures/accord-signe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Un'approvazione alterata, firmata da qualcuno che non è proprietario, già conteggiata o destinata
a un'altra richiesta viene rifiutata: «Accord refusé : …» (*Approvazione rifiutata: …*).

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla accord preparer Atelier retrait MEMBRE      # oppure: role MEMBRE ROLE, quorum 3
hirzla accord envoyer ID
hirzla accord recues                               # richieste da esaminare
hirzla accord repondre ID accepter                 # oppure refuser
hirzla accord liste Atelier
hirzla accord appliquer ID
hirzla accord voir 'hirzla-demande:…'              # tramite copia
hirzla accord signer 'hirzla-demande:…'
hirzla accord ajouter 'hirzla-accord:…'
hirzla accord annuler ID
```

`accord signer` firma senza chiedere conferma: esamini prima con `accord voir`.
Vedere [Server, dispositivi, approvazioni](../cli/serveur.md).

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

Sul ramo di sviluppo, anche un criterio dell'organizzazione si fa approvare tramite approvazioni
dei proprietari. Vedere [Tipi di account e criterio dell'organizzazione](organisation.md).
