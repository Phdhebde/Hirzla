---
title: Kit di recupero e password principale
description: Prevedere la perdita della password principale con un kit di recupero in più frammenti, riaprire la cassaforte con il kit e cambiare la password.
---

# Kit di recupero e password principale

Senza password principale né kit di recupero, una cassaforte Hirzla non può essere riaperta:
nessuno, nemmeno l'editore, possiede una chiave di emergenza. Il kit di recupero suddivide una
chiave di emergenza in più frammenti; un numero scelto di questi frammenti, riuniti, riapre la cassaforte
e impone una nuova password principale. Disponibile dalla versione 1.0.0 (ADR 0034).

## Come funziona il kit { #comment-fonctionne-le-kit }

- Si scelgono **n** frammenti da creare e **t** frammenti necessari, da 2 a 16 (per impostazione
  predefinita 3 frammenti, di cui 2 necessari). Qualsiasi combinazione di t frammenti riapre la
  cassaforte; t − 1 frammenti non rivelano nulla.
- Ogni frammento è un file `.hirzla-part`, specifico di questa cassaforte e di questo kit. La
  cassaforte non conserva la chiave di emergenza stessa.
- Una cassaforte ha **al massimo un kit**. Crearne uno nuovo sostituisce il precedente: le
  vecchi frammenti non sbloccano più la cassaforte.
- Il kit resta valido dopo l'uso, e un cambio di password principale non lo modifica.
- L'esistenza di un kit e i suoi numeri t e n sono leggibili nell'intestazione della cassaforte,
  senza sbloccarla: è ciò che permette di mostrare «Ouvrir avec le kit» (*Sblocca con il kit*) su
  una cassaforte bloccata.

!!! warning "t frammenti valgono quanto la password principale"
    Riuniti, t frammenti sbloccano la cassaforte come la password. Consegnare ogni frammento a una
    persona di fiducia diversa, o conservarli in luoghi distinti (chiavetta USB in una
    cassaforte, busta sigillata). Non tenere t frammenti nello stesso posto, né sulla postazione.

## Creare il kit { #creer-le-kit }

Il percorso di creazione della cassaforte lo propone al passaggio «Prévoyez l'oubli du mot de
passe maître» (*Preveda la perdita della password principale*), con **Créer le kit de
recouvrement…** (*Crea il kit di recupero…*): 3 frammenti, di cui 2 necessari.

![Passaggio Prévoyez l'oubli du mot de passe maître del primo avvio](/assets/captures/parcours-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Passaggio Prévoyez l'oubli du mot de passe maître del primo avvio](/assets/captures/parcours-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Per scegliere i numeri, o se si è fatto clic su «Plus tard, depuis les réglages» (*Più tardi,
dalle impostazioni*):

1. Aprire **Réglages › Sécurité › Kit de recouvrement** (*Impostazioni › Sicurezza › Kit di
   recupero*).
2. Impostare **Parts à créer** (*Frammenti da creare*, n) e **Parts nécessaires** (*Frammenti
   necessari*, t).
3. Fare clic su **Créer le kit…** (*Crea il kit…*) (o **Remplacer le kit…**, *Sostituisci il
   kit…*, se esiste già un kit, dopo conferma) e scegliere una cartella.
4. L'applicazione mostra «Kit N créé : t parts sur n rouvrent le coffre.» (*Kit N creato: t frammenti
   su n riaprono la cassaforte.*) e l'elenco dei file scritti, leggibili solo dal Suo account.
5. Consegnare ogni frammento a una persona diversa, poi cancellare i file da questa cartella.

![Scheda Kit de recouvrement delle impostazioni, con un kit attivo](/assets/captures/kit-de-recouvrement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Kit de recouvrement delle impostazioni, con un kit attivo](/assets/captures/kit-de-recouvrement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La scheda indica «Kit N en place : t parts sur n rouvrent le coffre.» (*Kit N attivo: t frammenti su
n riaprono la cassaforte.*) o, senza kit, «Aucun kit de recouvrement : sans le mot de passe
maître, le coffre ne peut pas être rouvert.» (*Nessun kit di recupero: senza la password
principale, la cassaforte non può essere riaperta.*). **Retirer le kit** (*Rimuovi il kit*) lo
elimina: i suoi frammenti non sbloccano più la cassaforte.

## Sbloccare la cassaforte con il kit { #ouvrir-le-coffre-avec-le-kit }

1. Riunire almeno t frammenti e copiarli sulla postazione.
2. Sulla schermata «Ouvrir le coffre» (*Sblocca la cassaforte*), fare clic su **Mot de passe
   perdu ? Ouvrir avec le kit de recouvrement** (*Password persa? Sblocca con il kit di
   recupero*; il link compare solo se esiste un kit).
3. Fare clic su **Choisir les parts…** (*Scegli i frammenti…*) e selezionare i file `.hirzla-part`.
4. Inserire una **Nouveau mot de passe maître** (*Nuova password principale*, almeno 12
   caratteri) e la sua **Confirmation** (*Conferma*).
5. Fare clic su **Ouvrir le coffre** (*Sblocca la cassaforte*). L'applicazione annuncia «Coffre
   ouvert avec le kit de recouvrement. Votre nouveau mot de passe maître est en place.»
   (*Cassaforte sbloccata con il kit di recupero. La Sua nuova password principale è attiva.*).

![Finestra Ouvrir avec le kit de recouvrement: frammenti scelti e nuova password](/assets/captures/ouvrir-avec-le-kit-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra Ouvrir avec le kit de recouvrement: frammenti scelti e nuova password](/assets/captures/ouvrir-avec-le-kit-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Il nucleo verifica ogni frammento prima di usarlo: un frammento di un'altra cassaforte, di un vecchio kit
o modificato viene rifiutato. Un fallimento conta come un tentativo di sblocco fallito, con la
stessa attesa imposta dopo diversi tentativi. Cancellare poi i frammenti dalla postazione.

## Cambiare la password principale { #changer-le-mot-de-passe-maitre }

1. Aprire **Réglages › Sécurité › Mot de passe maître** (*Impostazioni › Sicurezza › Password
   principale*).
2. Inserire la **Mot de passe actuel** (*Password attuale*), la **Nouveau mot de passe** (*Nuova
   password*, almeno 12 caratteri) e la sua **Confirmation**.
3. Fare clic su **Changer le mot de passe** (*Cambia la password*). L'applicazione annuncia «Mot
   de passe maître changé.» (*Password principale cambiata.*).

Il nucleo sigilla di nuovo la chiave della cassaforte con la nuova password; i segreti non vengono
cifrati di nuovo. La vecchia password non sblocca più la cassaforte. Il kit di recupero resta
valido: se si cambia password perché un frammento potrebbe essere stato compromesso, creare anche un
nuovo kit. Per scegliere una buona password, vedere la guida
[Scegliere una password principale](../guides/mot-de-passe-maitre.md).

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla recovery status                         # kit attivo, t e n
hirzla recovery create 2 3 ~/parts-hirzla      # t = 2, n = 3, cartella di destinazione
hirzla recovery unlock part1.hirzla-part part2.hirzla-part
hirzla recovery remove
hirzla passwd                                  # cambiare la password principale
```

Vedere [Casseforti, sblocco, recupero](../cli/coffre.md).

## Modalità Server e cassaforte legata alla postazione { #mode-serveur-et-coffre-lie-au-poste }

- Il kit riapre la **cassaforte locale** di questa postazione. Gli armadietti condivisi di un
  server seguono regole proprie (ruoli, quorum): il kit non conferisce alcun diritto in più su di
  essi.
- Una cassaforte legata a una postazione (`hirzla methods bind`, macOS) si sblocca su un altro
  dispositivo solo con il kit. Vedere [Bloccare e sbloccare](deverrouillage.md).
