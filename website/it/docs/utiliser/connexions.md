---
title: Connessioni SSH e RDP, chiavi SSH
description: "Archiviare gli accessi SSH e RDP in Hirzla: host, porta, nome utente, password, chiave SSH, host di salto e impronta dell'host, sigillati nella cassaforte."
---

# Connessioni SSH e RDP, chiavi SSH

Una **connessione** archivia tutto ciò che serve per raggiungere una macchina: host, porta, nome
utente, password, chiave SSH, host di salto (bastione) e impronta dell'host. Una **chiave SSH**
archivia una chiave privata OpenSSH sigillata. Hirzla le conserva, le mostra e ne copia i valori;
**non apre sessioni** da sé. Presente nei file pubblicati dalla versione 1.0.0 (le note di
rilascio la annunciano con la 1.1.0).

## Archiviare una chiave SSH { #ranger-une-cle-ssh }

1. Fare clic su **Nouveau secret** (*Nuovo segreto*), tipo **Clé SSH** (*Chiave SSH*).
2. Indicare un **Titre** (*Titolo*).
3. «Fichier de la clé privée» (*File della chiave privata*): fare clic su **Choisir…**
   (*Scegli…*) e selezionare la chiave (formato OpenSSH, che inizia con
   `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. Se la chiave è protetta, inserire la sua «Phrase de passe de la clé (si elle en a une)»
   (*Passphrase della chiave, se ne ha una*).
5. Aggiungere se necessario un **Identifiant** (*Nome utente*) e delle etichette, poi
   **Enregistrer** (*Salva*).

Se accanto alla chiave si trova un file `.pub`, la chiave pubblica viene archiviata insieme a
essa. Il file originale non viene modificato.

![Modulo Nouveau secret di tipo Clé SSH: file della chiave privata, passphrase, nome utente](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo Nouveau secret di tipo Clé SSH: file della chiave privata, passphrase, nome utente](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La scheda di una chiave SSH mostra la «Clé publique» (*Chiave pubblica*, pulsante **Copier la clé
publique**, *Copia la chiave pubblica*) e la «Phrase de passe» (*Passphrase*), sigillata.

!!! warning "Limitazione"
    La chiave privata resta sigillata nella cassaforte e **nessun comando la restituisce**: né
    l'applicazione, né la riga di comando. Hirzla non funge da agente SSH e non genera chiavi.
    Conservi il Suo file di chiave: la cassaforte non ne è un backup utilizzabile. Una chiave SSH
    non si può modificare dopo la creazione.

## Creare una connessione SSH { #creer-une-connexion-ssh }

1. Fare clic su **Nouveau secret**, tipo **Connexion SSH** (*Connessione SSH*).
2. Compilare:

    | Campo | Contenuto |
    | --- | --- |
    | Titre (*Titolo*) | Obbligatorio |
    | Hôte (nom ou adresse) (*Host, nome o indirizzo*) | Obbligatorio: nome della macchina o indirizzo IP |
    | Port (*Porta*) | Facoltativo, da 1 a 65535; 22 per impostazione predefinita |
    | Identifiant (*Nome utente*) | L'account sulla macchina |
    | Mot de passe (*Password*) | Facoltativo; **Générer** (*Genera*) ne estrae una |
    | Clé SSH du coffre (*Chiave SSH della cassaforte*) | Una chiave SSH già archiviata nella cassaforte |
    | Rebond (connexion SSH par laquelle passer) (*Host di salto, connessione SSH attraverso cui passare*) | Un'altra connessione SSH che funge da bastione |
    | Empreinte de la clé de l'hôte (*Impronta della chiave dell'host*) | Facoltativa: `SHA256:` seguito da 43 caratteri |

3. Aggiungere se necessario etichette, note, spuntare **Favori** (*Preferito*), poi
   **Enregistrer**.

![Modulo di una connessione SSH: host, porta, nome utente, chiave SSH della cassaforte e host di salto](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo di una connessione SSH: host, porta, nome utente, chiave SSH della cassaforte e host di salto](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Creare una connessione RDP { #creer-une-connexion-rdp }

Stesso modulo con il tipo **Connexion RDP** (*Connessione RDP*): «Hôte», «Port» (3389 per
impostazione predefinita), «Identifiant», **Domaine** (*Dominio*), «Mot de passe», un host di salto
SSH se la macchina è raggiungibile solo tramite un bastione, e l'impronta del certificato del
server. Una connessione RDP non accetta una chiave SSH.

## La scheda di una connessione { #la-fiche-dune-connexion }

La scheda mostra l'host e la porta («port 22 (par défaut)», *porta 22, predefinita*), il nome
utente, il dominio (RDP), la password sigillata, la chiave SSH collegata, la catena completa degli
host di salto con l'indirizzo di ciascuno, e l'impronta dell'host. Le azioni **Copier le mot de
passe** (*Copia la password*), **Copier l'identifiant** (*Copia il nome utente*) e **Saisir dans
une application…** (*Digita in un'applicazione…*, vedere
[Digitazione automatica](saisie-automatique.md)) sono in testa.

Fare clic sul nome della chiave SSH o di un host di salto per aprirne la scheda.

![Scheda di una connessione SSH: host, nome utente, password sigillata, chiave SSH, host di salto e impronta](/assets/captures/connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda di una connessione SSH: host, nome utente, password sigillata, chiave SSH, host di salto e impronta](/assets/captures/connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Scheda di una connessione RDP: host, porta 3389, nome utente, dominio e host di salto](/assets/captures/connexion-rdp-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda di una connessione RDP: host, porta 3389, nome utente, dominio e host di salto](/assets/captures/connexion-rdp-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Collegamenti interrotti { #liens-rompus }

La chiave e l'host di salto sono **collegamenti** ad altri segreti: non conferiscono alcun diritto.
Se la destinazione manca, la scheda lo segnala:

| Messaggio | Causa |
| --- | --- |
| «Lien rompu : la cible est absente de ce poste» (*Collegamento interrotto: la destinazione è assente da questa postazione*) | Segreto eliminato, o in un armadietto che non si può leggere |
| «Cible à la corbeille» (*Destinazione nel cestino*) | Ripristinare la destinazione, o sceglierne un'altra |
| «Lien refusé : la cible n'est pas du type attendu» (*Collegamento rifiutato: la destinazione non è del tipo previsto*) | Il collegamento non punta a una chiave SSH o a una connessione SSH |
| «Chaîne de rebonds trop longue ou qui boucle» (*Catena di host di salto troppo lunga o circolare*) | Più di 8 host di salto, oppure A passa per B che passa per A |

In un armadietto condiviso, un collegamento verso il proprio armadietto personale è consentito, ma
gli altri membri lo vedono interrotto.

## Ritrovare le connessioni { #retrouver-vos-connexions }

Il filtro **Connexions** (*Connessioni*), sopra l'elenco, riunisce le connessioni SSH e RDP; il
filtro **Clés SSH** (*Chiavi SSH*) riunisce le chiavi.

## Modificare una connessione { #modifier-une-connexion }

Fare clic su **Modifier** (*Modifica*). Lasciare vuota la password per mantenerla, o spuntare
**Effacer le mot de passe actuel** (*Cancella la password attuale*). Gli altri campi si modificano
direttamente.

## La cassaforte non apre sessioni { #le-coffre-nouvre-pas-de-session }

Hirzla non avvia né un client SSH né un client Desktop remoto, non gestisce un agente SSH e non
passa la password al client RDP. Per connettersi:

1. copiare il nome utente e la password dalla scheda, o usare **Saisir dans une application…**
   nella finestra del client;
2. confrontare l'impronta mostrata dal client con quella della scheda;
3. per una connessione con chiave, usare il proprio file di chiave.

Da riga di comando, `hirzla connexion voir NOM` mostra il comando `ssh` corrispondente
(`ssh -p PORT -J REBOND identifiant@hôte`), da ricopiare.

!!! warning "Limitazione"
    L'apertura di una sessione dalla cassaforte (client del sistema, agente SSH gestito dal
    nucleo, passaggio della password al client RDP) non è né implementata né ancora
    specificata: l'ADR 0067 la rimanda a una decisione successiva.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla cle-ssh ajouter "Clé d'administration" ~/.ssh/id_ed25519 --phrase
hirzla connexion ssh "Serveur de sauvegarde" --hote 10.20.0.14 --identifiant sauvegarde \
  --cle "Clé d'administration" --rebond "Bastion de l'atelier" --mot-de-passe
hirzla connexion rdp "Poste de comptabilité" --hote compta-01.atelier.lan --domaine ATELIER
hirzla connexion voir "Serveur de sauvegarde"
hirzla connexion modifier "Serveur de sauvegarde" --port 2222
```

Vedere [Segreti, TOTP, connessioni, generatore](../cli/secrets.md) e
l'[ADR 0067](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0067-connexions-ssh-et-rdp.md)
(in francese).
