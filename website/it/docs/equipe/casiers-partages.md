---
title: Armadietti condivisi e ruoli
description: "Condividere password in team con Hirzla: creare un armadietto condiviso cifrato, aggiungere membri, sceglierne il ruolo e confrontarne l'impronta."
---

# Armadietti condivisi e ruoli

Un armadietto condiviso è un insieme di segreti che più membri di uno stesso server leggono o
modificano, ciascuno secondo il proprio ruolo. È sigillato sulle postazioni dei membri; il server
`hirzlad` lo trasporta senza poterlo leggere. Gli armadietti condivisi esistono solo in modalità
Server (vedere [Unirsi a un server](index.md)). Disponibile dalla versione 1.0.0.

## Creare un armadietto condiviso { #creer-un-casier-partage }

1. Faccia clic su **Nouveau casier partagé…** (*Nuovo armadietto condiviso…*), nella barra
   laterale (sezione **Casiers**, *Armadietti*) oppure in **Serveur › Casiers partagés** (*Server
   › Armadietti condivisi*).
2. Inserisca il **Nom du casier** (*Nome dell'armadietto*) e faccia clic su **Créer le casier**
   (*Crea l'armadietto*).
3. L'applicazione annuncia «Casier partagé « … » créé. Vous en êtes le propriétaire.» (*Armadietto
   condiviso «…» creato. Lei ne è il proprietario.*).

L'armadietto viene creato su questa postazione, sigillato per i soli Suoi dispositivi, poi
inviato al server. Per collocarvi un segreto, lo scelga nel campo **Casier** (*Armadietto*) del
modulo **Nouveau secret** (*Nuovo segreto*).

**Serveur › Casiers partagés** elenca i Suoi armadietti, il Suo ruolo in ciascuno e il loro stato,
con i pulsanti **Membres** (*Membri*) e, se necessario, **Quarantaine** (*Quarantena*).

![Vista Server: tabella degli armadietti condivisi con ruolo e stato](/assets/captures/casiers-partages-clair.webp){ .capture .clair width="1600" height="1030" loading="lazy" }
![Vista Server: tabella degli armadietti condivisi con ruolo e stato](/assets/captures/casiers-partages-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

## Il Suo nome visualizzato { #votre-nom-affiche }

Gli altri membri La trovano tramite il Suo **nome visualizzato**. Finché non ne ha uno, non
compare nelle loro ricerche.

1. Apra **Serveur › Votre identité** (*Server › La Sua identità*).
2. Inserisca il Suo **Nom affiché** (*Nome visualizzato*) («Nome Cognome», al massimo 64 byte) e
   faccia clic su **Enregistrer le nom** (*Salva il nome*). Lasci il campo vuoto per rimuoverlo.

Il nome è firmato dalla Sua chiave e iscritto nel registro delle chiavi; il server può leggerlo.
Un nome da solo non prova nulla: fa fede l'impronta della chiave.

![Scheda Votre identité: membro, impronta della chiave e nome visualizzato](/assets/captures/nom-affiche-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Votre identité: membro, impronta della chiave e nome visualizzato](/assets/captures/nom-affiche-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Aggiungere un membro { #ajouter-un-membre }

Proprietari e gestori aggiungono membri.

1. Apra l'armadietto e faccia clic su **Membres et rôles** (*Membri e ruoli*) (oppure su
   **Membres** nella sua riga della vista Server). Il pannello **Membres de « … »** (*Membri di
   «…»*) elenca ogni membro, il suo ruolo e l'**Empreinte de sa clé** (*Impronta della sua
   chiave*).
2. Sotto **Ajouter un membre** (*Aggiungi un membro*), digiti almeno due caratteri del suo nome
   in **Nom d'un membre du serveur** (*Nome di un membro del server*) e faccia clic su
   **Rechercher** (*Cerca*). Scelga la persona tra i risultati.
3. Scelga il **Rôle** (*Ruolo*), poi faccia clic su **Ajouter** (*Aggiungi*). L'applicazione
   annuncia il ruolo assegnato e l'impronta della chiave del membro.

Senza nome visualizzato, un membro non compare nella ricerca: espanda **Ajouter par identifiant
de membre** (*Aggiungi tramite identificativo del membro*), inserisca il suo **Identifiant du
membre** (*Identificativo del membro*) (32 caratteri esadecimali, letto nella sua scheda Votre
identité) e l'**Empreinte de sa clé (recommandée)** (*Impronta della sua chiave
(consigliata)*).

![Pannello Membri di un armadietto visto da un proprietario](/assets/captures/membres-proprietaire-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Pannello Membri di un armadietto visto da un proprietario](/assets/captures/membres-proprietaire-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Confrontare l'impronta di un membro { #comparer-lempreinte-dun-membre }

Prima di condividere, verifichi che la chiave appartenga davvero alla persona. Una chiave non
confrontata è contrassegnata con «Clé à vérifier» (*Chiave da verificare*).

1. Faccia clic su **Comparer l'empreinte…** (*Confronta l'impronta…*) accanto al membro.
2. Chiami la persona o la incontri, e le chieda di leggere l'impronta della sua chiave, mostrata
   sul suo dispositivo in **Serveur › Votre identité**.
3. Se sono identiche carattere per carattere, faccia clic su **Elles sont identiques** (*Sono
   identiche*). Altrimenti, su **Elles diffèrent, ou je n'ai pas pu comparer** (*Sono diverse,
   oppure non ho potuto confrontarle*), e non condivida nulla con questa chiave.

La chiave viene allora contrassegnata con «Clé vérifiée» (*Chiave verificata*) su questa
postazione. La dicitura «Sans preuve d'inscription au registre» (*Senza prova di iscrizione nel
registro*) segnala una chiave che il registro di trasparenza non prova ancora; il nucleo rifiuta
di condividere un armadietto con una chiave che non vi è iscritta.

## I ruoli { #les-roles }

| Ruolo | Leggere | Scrivere | Aggiungere membri | Cambiare o rimuovere ruoli | Quorum |
| --- | --- | --- | --- | --- | --- |
| **Propriétaire** (*Proprietario*) | Sì | Sì | Tutti i ruoli | Sì | Imposta il quorum |
| **Gestionnaire** (*Gestore*) | Sì | Sì | Editor, Lettore, Utente senza divulgazione, Revisore | No | No |
| **Éditeur** (*Editor*) | Sì | Sì | No | No | No |
| **Lecteur** (*Lettore*) | Sì | No | No | No | No |
| **Utilisateur sans divulgation** (*Utente senza divulgazione*) | No | No | No | No | No |
| **Auditeur** (*Revisore*) | No | No | No | No | No |

- Solo un proprietario nomina un proprietario o un gestore, cambia un ruolo o rimuove un altro
  membro. Un gestore non rimuove nessuno.
- Ogni membro può lasciare un armadietto, tranne l'ultimo proprietario. Nemmeno l'ultimo
  proprietario può essere retrocesso: nomini prima un altro proprietario.
- Rimuovere un proprietario con maggiore anzianità della Sua, cambiarne il ruolo o cambiare il
  quorum richiede l'approvazione di altri proprietari. Vedere
  [Approvazioni e quorum](accords.md).

!!! warning "Limitazione"
    - **Utilisateur sans divulgation**: previsto per usare i segreti tramite il bastione Hornn
      senza mai vederne il valore. Il ruolo si può assegnare, ma l'integrazione con Hornn non è
      distribuita: oggi non dà accesso a nulla.
    - **Auditeur**: previsto per vedere il registro dell'armadietto, senza alcun valore. Il ruolo
      si può assegnare, ma nessuna schermata mostra ancora questo registro.

!!! warning "Non ancora disponibile"
    Specificati (ADR 0020) ma non ancora implementati nell'applicazione né nella riga di comando:
    i gruppi di membri e i diritti per singolo segreto. Il motore di autorizzazione li conosce, ma
    nessun client consente di crearli.

## Cambiare un ruolo { #changer-un-role }

Nel pannello dei membri, scelga il nuovo ruolo nell'elenco della riga, poi confermi **Donner le
rôle … ?** (*Assegnare il ruolo …?*) con **Changer le rôle** (*Cambia il ruolo*). L'assegnazione
è firmata da questa postazione e inviata subito al server.

Un cambio di ruolo non revoca la lettura: per togliere la lettura a qualcuno, lo rimuova, poi lo
aggiunga di nuovo con un altro ruolo.

## Rimuovere un membro o lasciare un armadietto { #retirer-un-membre-ou-quitter-un-casier }

- Per un altro membro (solo proprietario): **Retirer** (*Rimuovi*) sulla sua riga, poi confermi.
  L'applicazione annuncia «Membre retiré. La clé du casier a tourné.» (*Membro rimosso. La chiave
  dell'armadietto è stata ruotata.*).
- Per Lei stesso: **Quitter le casier** (*Lascia l'armadietto*). Un proprietario dovrà
  aggiungerLa di nuovo.

Dopo una rimozione, la chiave dell'armadietto ruota: il membro rimosso non legge più le nuove
versioni.

!!! warning "Limitazione"
    Un membro rimosso **conserva la propria copia** dell'armadietto così come l'aveva letta: i
    suoi dispositivi non la cancellano (ADR 0089, punto aperto). Ciò che ha letto potrebbe averlo
    copiato: cambi le password sensibili sui rispettivi siti e macchine. Per l'uscita di una
    persona dall'organizzazione, la rimuova da ogni armadietto; `hirzlad` non ha un comando di
    eliminazione degli account.

## Offline e sincronizzazione { #hors-ligne-et-synchronisation }

- Offline, un armadietto condiviso resta leggibile e modificabile sulla Sua postazione; le
  modifiche partono alla sincronizzazione successiva.
- Due modifiche concorrenti dello stesso segreto vengono unite senza intervento: il valore
  scartato resta nella cronologia del segreto.
- Il Suo **armadietto personale** non viene mai inviato al server; vengono inviati solo gli
  armadietti condivisi.

## Altre limitazioni { #autres-limites }

!!! warning "Limitazione"
    - Un armadietto condiviso non si può ancora esportare come
      [esportazione cifrata](../utiliser/exporter-un-casier.md).
    - Quando il registro delle chiavi è sospetto, non è possibile creare nuovi armadietti
      condivisi né nuove assegnazioni. Vedere [Avvisi della modalità Server](alertes.md).

Dalla versione 2.2.0, l'estensione del browser propone anche le credenziali degli armadietti
condivisi che Lei legge. Vedere [Compilare e salvare nel browser](../utiliser/navigateur.md).

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla casier creer Atelier
hirzla serveur chercher "Durand"
hirzla serveur verifier MEMBRE EMPREINTE
hirzla casier ajouter Atelier MEMBRE editeur --empreinte EMPREINTE
hirzla casier membres Atelier
hirzla casier retirer Atelier MEMBRE
hirzla serveur nom "Camille Durand"
hirzla set "Routeur de l'atelier" --casier Atelier
```

Ruoli da riga di comando: `proprietaire`, `gestionnaire`, `editeur`, `lecteur`,
`sans-divulgation`, `auditeur`. Vedere [Server, dispositivi, approvazioni](../cli/serveur.md).
