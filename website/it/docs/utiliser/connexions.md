---
title: Connessioni SSH e RDP, chiavi SSH
description: "Archiviare gli accessi SSH e RDP in Hirzla: host, porta, nome utente, password, chiave SSH, host di salto e impronta dell'host, sigillati nella cassaforte."
---

# Connessioni SSH e RDP, chiavi SSH

Una **connessione** archivia tutto ciò che serve per raggiungere una macchina: host, porta, nome
utente, password, chiave SSH, host di salto (bastione) e impronta dell'host. Una **chiave SSH**
archivia una chiave privata OpenSSH sigillata. Hirzla le conserva e ne copia i valori. Per SSH e SFTP avvia il client
del sistema. Presente nei file pubblicati dalla versione 1.0.0 (le note di
rilascio la annunciano con la 1.1.0).

## Archiviare una chiave SSH { #ranger-une-cle-ssh }

1. Fare clic su **Aggiungi**, poi su **Chiave SSH**.
2. Indicare un **Titolo**.
3. «File della chiave privata»: fare clic su **Choisir…**
   (*Scegli…*) e selezionare la chiave (formato OpenSSH, che inizia con
   `-----BEGIN OPENSSH PRIVATE KEY-----`).
4. Se la chiave è protetta, inserire la sua «Passphrase della chiave (se ne ha una)»
   (*Passphrase della chiave, se ne ha una*).
5. Aggiungere se necessario un **Nome utente** e delle etichette, poi
   **Salva**.

Se accanto alla chiave si trova un file `.pub`, la chiave pubblica viene archiviata insieme a
essa. Il file originale non viene modificato.

![Modulo Nouveau secret di tipo Clé SSH: file della chiave privata, passphrase, nome utente](/assets/captures/nouvelle-cle-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo Nouveau secret di tipo Clé SSH: file della chiave privata, passphrase, nome utente](/assets/captures/nouvelle-cle-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La scheda di una chiave SSH mostra la «Clé publique» (*Chiave pubblica*, pulsante **Copier la clé
publique**, *Copia la chiave pubblica*) e la «Passphrase», sigillata.

!!! warning "Limitazione"
    La chiave privata resta sigillata nella cassaforte e **nessun comando la restituisce**: né
    l'applicazione, né la riga di comando. Hirzla firma con essa quando si apre una connessione, e non genera chiavi.
    Conservi il Suo file di chiave: la cassaforte non ne è un backup utilizzabile. Una chiave SSH
    non si può modificare dopo la creazione.

## Creare una connessione SSH { #creer-une-connexion-ssh }

1. Fare clic su **Aggiungi**, poi su **Connessione SSH, SFTP o RDP**. SFTP passa per SSH: la
   stessa connessione serve per entrambi.
2. Compilare:

    | Campo | Contenuto |
    | --- | --- |
    | Titolo | Obbligatorio |
    | Hôte (nom ou adresse) (*Host, nome o indirizzo*) | Obbligatorio: nome della macchina o indirizzo IP |
    | Porta | Facoltativo, da 1 a 65535; 22 per impostazione predefinita |
    | Nome utente | L'account sulla macchina |
    | Connettersi con | Password, chiave SSH o entrambe: compaiono solo i campi necessari |
    | Password | Facoltativo; **Genera** ne estrae una |
    | Chiave SSH della cassaforte | Una chiave SSH già archiviata nella cassaforte |
    | Rebond (connexion SSH par laquelle passer) (*Host di salto, connessione SSH attraverso cui passare*) | Un'altra connessione SSH che funge da bastione |
    | Impronta della chiave dell'host | Facoltativa: `SHA256:` seguito da 43 caratteri |

3. Aggiungere se necessario etichette, note, spuntare **Preferito**, poi
   **Salva**.

![Modulo di una connessione SSH: host, porta, nome utente, chiave SSH della cassaforte e host di salto](/assets/captures/nouvelle-connexion-ssh-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Modulo di una connessione SSH: host, porta, nome utente, chiave SSH della cassaforte e host di salto](/assets/captures/nouvelle-connexion-ssh-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Creare una connessione RDP { #creer-une-connexion-rdp }

Stesso modulo con il tipo **Connessione RDP**: «Host», «Porta» (3389 per
impostazione predefinita), «Nome utente», **Dominio**, «Password», un host di salto
SSH se la macchina è raggiungibile solo tramite un bastione, e l'impronta del certificato del
server. Una connessione RDP non accetta una chiave SSH.

## La scheda di una connessione { #la-fiche-dune-connexion }

La scheda mostra l'host e la porta («porta 22 (predefinita)»), il nome
utente, il dominio (RDP), la password sigillata, la chiave SSH collegata, la catena completa degli
host di salto con l'indirizzo di ciascuno, e l'impronta dell'host. Le azioni **Copia la password**, **Copia il nome utente** e **Saisir dans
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
| «Collegamento interrotto: la destinazione non è su questo computer» | Segreto eliminato, o in un armadietto che non si può leggere |
| «Destinazione nel cestino» | Ripristinare la destinazione, o sceglierne un'altra |
| «Collegamento rifiutato: la destinazione non è del tipo atteso» | Il collegamento non punta a una chiave SSH o a una connessione SSH |
| «Catena di host di salto troppo lunga o circolare» | Più di 8 host di salto, oppure A passa per B che passa per A |

In un armadietto condiviso, un collegamento verso il proprio armadietto personale è consentito, ma
gli altri membri lo vedono interrotto.

## Ritrovare le connessioni { #retrouver-vos-connexions }

Il filtro **Connessioni**, sopra l'elenco, riunisce le connessioni SSH e RDP; il
filtro **Chiavi SSH** riunisce le chiavi.

## Modificare una connessione { #modifier-une-connexion }

Fare clic su **Modifica**. Lasciare vuota la password per mantenerla, o spuntare
**Cancella la password attuale**. Gli altri campi si modificano
direttamente.

## Aprire una connessione SSH o SFTP { #le-coffre-nouvre-pas-de-session }

Nella scheda di una connessione SSH, **Apri**, accanto a «Terminale (SSH)» o «File (SFTP)», avvia il
client OpenSSH del sistema in un terminale. **Copia** fornisce lo stesso comando, da incollare a mano.
Non contiene né la password né la chiave.

1. Per una connessione con password, copiarla dalla scheda e incollarla quando il client la chiede.
2. Per una connessione con chiave, su macOS e Linux, Hirzla firma con la **chiave conservata nella
   cassaforte**. Il client riceve solo la firma, mai la chiave.
3. Alla prima connessione, confrontare l'impronta mostrata dal client con quella della scheda.

### Connettersi con una chiave della cassaforte { #cle-du-coffre }

- **L'impronta dell'host è salvata**: fare clic su **Apri** vale come autorizzazione per una
  connessione, entro un minuto. Ogni altra richiesta viene sottoposta all'utente.
- **Non lo è**: Hirzla mostra l'impronta ricevuta. Confrontarla con quella del server, poi scegliere
  **Autorizza**; una casella permette di salvarla nella connessione.
- **La macchina presenta un'altra impronta**: Hirzla rifiuta e lo segnala. Non viene firmato nulla.

«Non chiedere più per questa macchina fino al blocco» vale per quella chiave e quella macchina. Senza
risposta, la richiesta viene rifiutata dopo un minuto. Bloccare la cassaforte revoca tutte le
autorizzazioni e chiude l'accesso alle chiavi; una sessione SSH già aperta continua.

La chiave deve essere di tipo Ed25519, ECDSA P-256 o P-384, con la passphrase nella scheda se ne ha una.
Serve OpenSSH 8.9 o successivo. Hirzla rifiuta le richieste di un agente inoltrato a un'altra macchina
(`ssh -A`) e i certificati dell'host.

**Apri** non compare se un host di salto è interrotto, o se l'host o il nome utente contiene uno spazio
o un carattere speciale. Il client OpenSSH deve essere installato sul computer.

Da riga di comando, `hirzla connexion voir NOM` mostra il comando `ssh` corrispondente
(`ssh -p PORT -J REBOND identifiant@hôte`), da ricopiare.

!!! warning "Limitazione"
    La chiave serve solo alle connessioni avviate con **Apri**, non a un `ssh` digitato altrove. Su
    Windows, se il nome della Sua cartella utente contiene uno spazio o un accento, il client usa il Suo
    file di chiave. Hirzla non avvia un client Desktop remoto e non gli passa la password.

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
