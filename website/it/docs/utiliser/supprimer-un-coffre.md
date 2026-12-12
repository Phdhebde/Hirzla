---
title: Eliminare una cassaforte
description: Cancellare una cassaforte per password Hirzla da una postazione, dall'applicazione o da riga di comando, e sapere che cosa resta sul disco e sul server.
---

# Eliminare una cassaforte

Dalla versione 2.2.0 (ADR 0091), Hirzla cancella da sé una cassaforte dalla Sua postazione: il suo
file, tutti i suoi segreti e le chiavi dei suoi metodi di sblocco. Senza backup né altri
dispositivi, ciò che viene eliminato non può essere recuperato.

!!! warning "Prima di eliminare"
    Esegua un'[esportazione cifrata](exporter-un-casier.md) degli armadietti da conservare, o una
    copia del file della cassaforte, se potrebbe averne bisogno. L'eliminazione è irreversibile.

## Dall'applicazione { #depuis-lapplication }

1. Visualizzare la cassaforte da eliminare (la sua scheda, se ce ne sono più di una) e
   sbloccarla.
2. Aprire **Réglages › Données › Supprimer ce coffre** (*Impostazioni › Dati › Elimina questa
   cassaforte*) e fare clic su **Supprimer ce coffre…** (*Elimina questa cassaforte…*).
3. La finestra **Supprimer « alias »** (*Elimina «alias»*) ricorda ciò che andrà perso. Il
   pulsante mostra **Supprimer (5)** e resta disattivato per 5 secondi, poi diventa **Supprimer**
   (*Elimina*). Farvi clic.
4. Seconda conferma: inserire la **Mot de passe maître** (*Password principale*) e fare clic su
   **Supprimer avec le mot de passe** (*Elimina con la password*), oppure usare un metodo
   registrato (**Supprimer avec Windows Hello**, *Elimina con Windows Hello*, **Supprimer avec
   Touch ID**, *Elimina con Touch ID*, **Supprimer avec Clé de sécurité FIDO2**, *Elimina con
   chiave di sicurezza FIDO2*).
5. L'applicazione annuncia «Coffre supprimé de ce poste.» (*Cassaforte eliminata da questa
   postazione.*), poi mostra la cassaforte predefinita, o la schermata di creazione se non ne
   resta nessuna.

In caso di errore (password errata, gesto annullato), il messaggio termina con «Rien n'a été
supprimé.» (*Non è stato eliminato nulla.*) ed è possibile riprovare.

### La prova dei 60 secondi { #la-preuve-de-60-secondes }

La seconda conferma è un vero sblocco: l'applicazione blocca la cassaforte, poi la fa sbloccare di
nuovo con la Sua password o con il Suo metodo. Il nucleo cancella solo se la cassaforte è stata
sbloccata **meno di 60 secondi** prima della richiesta; altrimenti la blocca e rifiuta. Un client
rimasto aperto non può quindi eliminare la cassaforte per errore, e si applica il consueto freno
ai tentativi di sblocco falliti.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla coffres supprimer ALIAS
```

Il comando mostra l'avviso, attende 5 secondi, chiede di **digitare di nuovo l'alias**, poi chiede
la password principale. Richiede un terminale: nessuna opzione permette di lanciarlo in uno
script. Risponde «Coffre « ALIAS » supprimé de cet appareil.» (*Cassaforte «ALIAS» eliminata da
questo dispositivo.*).

Non confonderlo con `hirzla coffres retirer ALIAS`, che rimuove soltanto la cassaforte
dall'elenco e ne **conserva** il file. Vedere [Più casseforti](plusieurs-coffres.md).

## Che cosa viene cancellato, e che cosa no { #ce-qui-est-efface-et-ce-qui-ne-lest-pas }

| Cancellato da Hirzla | Non cancellato |
| --- | --- |
| Il file della cassaforte | Le copie fatte altrove: backup, esportazioni, sincronizzazione di file (OneDrive, Dropbox, Nextcloud…) |
| Le chiavi hardware dei suoi metodi (Windows Hello, Touch ID, chiave FIDO2, legame alla postazione) | I frammenti del kit di recupero consegnati a terzi (senza il file non sbloccano più nulla) |
| L'allegato della modalità Server e la copia locale degli armadietti condivisi | La registrazione del dispositivo sul server (vedere più avanti) |
| La voce della cassaforte nell'elenco delle casseforti | |

!!! warning "Limitazione"
    Hirzla elimina il file senza sovrascriverlo. Su un disco SSD o su un file system con
    journaling, sovrascrivere con zeri non garantisce nulla: blocchi del vecchio file possono
    restare leggibili sul supporto. Restano cifrati e si sbloccano solo con la password
    principale o con t frammenti del kit. Per un supporto da distruggere, cifrare l'intero disco
    (BitLocker, FileVault, LUKS) e cancellarlo con gli strumenti del sistema.

## Cassaforte collegata a un server { #coffre-relie-a-un-serveur }

In modalità Server, l'eliminazione cancella anche la copia locale degli armadietti condivisi e il
collegamento al server. Ma il dispositivo **resta registrato** sul server e negli armadietti
condivisi. La finestra lo dice: «Ce poste reste inscrit au serveur. Révoquez-le depuis un autre
appareil de certification (Serveur › Vos appareils) pour que les casiers partagés changent de
clé.» (*Questa postazione resta registrata sul server. La revochi da un altro dispositivo di
certificazione, Server › I propri dispositivi, affinché gli armadietti condivisi cambino chiave.*)

1. Su un altro dei propri dispositivi di certificazione, aprire **Serveur › Vos appareils**
   (*Server › I propri dispositivi*).
2. Fare clic su **Révoquer** (*Revoca*) sulla riga del dispositivo eliminato. Gli armadietti
   condivisi cambiano chiave.

Vedere [I propri dispositivi](../equipe/appareils.md). Se la postazione eliminata era il Suo unico
dispositivo di certificazione, non può più revocarla da sé: chieda ai proprietari dei Suoi
armadietti condivisi di rimuoverLa e avvisi l'amministratore del server.

!!! warning "Non ancora disponibile"
    Proposta (ADR 0091, parte B) ma non ancora implementata: l'uscita del dispositivo dal server
    al momento dell'eliminazione, senza passare per un altro dispositivo.
