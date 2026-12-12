---
title: Account e inviti
description: Creare gli account dei membri su hirzlad, server self-hosted di Hirzla, verificarne l'impronta e produrre il link di invito che collega le loro postazioni.
---

# Account e inviti

Questa pagina crea l'account di un membro su `hirzlad` e produce il link di invito che collega
la sua postazione al server.

Un **account** è la chiave pubblica di membro di una persona, iscritta nel registro di
trasparenza del server. L'amministratore non vede mai password né chiavi private: riceve un file
di chiavi pubbliche, ne verifica l'impronta tramite un altro canale, poi lo iscrive.

## Panoramica { #vue-densemble }

| Passaggio | Chi | Come |
| --- | --- | --- |
| 1. Esportare la propria identità | Il membro | **Serveur › Votre identité › Enregistrer votre clé publique…** (*Server › La Sua identità › Salva la Sua chiave pubblica…*), oppure `hirzla serveur identite --sortie membre.pub` |
| 2. Trasmettere il file e l'impronta della propria chiave | Il membro | Il file con qualsiasi mezzo; l'impronta (20 caratteri) tramite un **altro canale** (telefono, di persona) |
| 3. Creare l'account | L'amministratore | `hirzlad admin creer-compte` |
| 4. Produrre il link di invito | L'amministratore | `hirzlad invitation` (una volta per tutti) |
| 5. Trasmettere il link e l'impronta del server | L'amministratore | Il link tramite messaggistica interna, l'impronta del server tramite un altro canale |
| 6. Unirsi | Il membro | **Serveur › Rejoindre un serveur** (*Server › Unisciti a un server*), oppure `hirzla serveur rejoindre LIEN` ([Unirsi a un server](../equipe/index.md)) |

L'ordine dei passaggi 3 e 6 può essere invertito: una postazione che si unisce prima della
creazione del proprio account viene collegata, ma il server la riconosce solo una volta creato
l'account.

## Creare un account { #creer-un-compte }

Il server deve essere dissigillato ([Sigillo](sceau.md)). Con le opzioni comuni `$ADM`:

```sh
hirzlad admin creer-compte $ADM --membre membre.pub --empreinte "ABCDE FGHIJ KLMNO PQRS2"
```

```text
Compte créé.
Membre : 3f9c…
Empreinte de la clé de membre : ABCDE FGHIJ KLMNO PQRS2
Compte : 59eb…
Rang dans le journal des clés : 4
```

- `--membre`: il file prodotto da `hirzla serveur identite --sortie` (al massimo 64 KiB).
- `--empreinte`: l'impronta della chiave del membro, letta tramite un altro canale. Si scrive
  in 20 caratteri (lettere da A a Z, cifre da 2 a 7); spazi, trattini e minuscole sono
  accettati. L'opzione è facoltativa per il comando, ma **la indichi sempre**: `hirzlad`
  confronta l'impronta del file prima di qualsiasi connessione, e rifiuta senza creare nulla se
  non coincidono.

| Messaggio | Causa |
| --- | --- |
| `empreinte différente : le fichier porte la clé … Aucun compte n'a été créé ; vérifiez le fichier avec le membre.` | Il file non corrisponde all'impronta indicata: file sostituito o errore di digitazione. |
| `compte refusé : clé de membre non valide ou déjà inscrite.` | Il membro ha già un account, oppure la chiave non è valida. |
| `fichier de clé de membre non valide (attendu : « hirzla serveur identite --sortie »).` | Non è un file di identità Hirzla. |

L'iscrizione è pubblica all'interno del server: le postazioni verificano ogni chiave nel
registro di trasparenza prima di condividere un armadietto con essa.

## Produrre il link di invito { #produire-le-lien-dinvitation }

Il link di invito riunisce ciò che serve a una postazione per unirsi al server: l'indirizzo, il
certificato dell'autorità del sito e l'impronta del server. È **identico per tutti** i membri e
non contiene **alcun segreto**.

```sh
/opt/hirzlad/hirzlad invitation --data /var/lib/hirzlad \
    --address hirzla://coffre.exemple.fr --ca ac-site.pem > invitation.txt
```

- Il link (`hirzla-invitation:…`) viene scritto sullo standard output.
- `--address`: `hirzla://HÔTE` o `hirzla://HÔTE:PORT`, senza `/`, `@`, `?` né `#`. L'host può
  essere un nome DNS (la postazione lo risolve) o un indirizzo IP; deve figurare nel
  certificato della porta dei dispositivi. Senza porta, la postazione usa la 7443.
- `--ca`: il certificato PEM dell'autorità che ha emesso il certificato della porta dei
  dispositivi (al massimo 64 KiB).
- Il comando legge l'intestazione in chiaro della directory dei dati. Non dissigilla nulla, non
  acquisisce il lock e funziona mentre il server è in esecuzione. Lo esegua con un account che
  può leggere `hirzlad.seal` (ad esempio `sudo -u hirzlad`).

## Trasmettere l'impronta del server { #transmettre-lempreinte-du-serveur }

Il link contiene già l'impronta del server, e la postazione la confronta con la chiave
presentata prima di autenticarsi. La comunichi comunque tramite un altro canale, perché un
membro possa verificare un link ricevuto via messaggio, o unirsi senza link (indirizzo,
certificato della CA e impronta inseriti separatamente).

L'impronta da trasmettere è la riga **`fingerprint`** mostrata da `hirzlad init`: 20 caratteri
in base32, ad esempio `QLIZV4AESMWUVWVR3JJ3`. È l'unica forma che le postazioni accettano.

!!! warning "Non trasmetta `server_key_fingerprint`"
    `server_key_fingerprint` (96 caratteri esadecimali) e l'«Empreinte de la clé du serveur»
    di `hirzlad admin etat` sono lo SHA-384 completo della stessa chiave. Le postazioni non lo
    accettano.

Nessun comando mostra di nuovo la riga `fingerprint`. Se l'ha persa, si ricava dalla forma
lunga, presa da `hirzlad admin etat`: sono i primi 20 caratteri del base32 dello stesso
SHA-384.

```sh
printf %s "EMPREINTE_HEXADECIMALE_DE_96_CARACTERES" | tr a-f A-F \
    | basenc --base16 -d | base32 -w0 | cut -c1-20
```

## Quando un membro lascia l'organizzazione { #quand-un-membre-quitte-lorganisation }

`hirzlad admin` non ha **alcun comando per elencare, disattivare o eliminare un account**.
L'uscita si gestisce dalle postazioni:

1. I proprietari di ogni armadietto condiviso rimuovono il membro; la chiave dell'armadietto
   viene rinnovata ([Armadietti condivisi e ruoli](../equipe/casiers-partages.md)).
2. Se collabora, il membro revoca i propri dispositivi dal suo dispositivo di certificazione
   ([I Suoi dispositivi](../equipe/appareils.md)): una revoca è firmata dalla sua chiave di
   membro, nessun altro può farla. Il server rifiuta poi qualsiasi sessione di un dispositivo
   revocato.
3. Cambi le password dei segreti che il membro poteva leggere.

!!! warning "Limitazione"
    La rimozione da un armadietto non cancella ancora la copia che i dispositivi del membro ne
    conservano (ADR 0089, punto aperto). Un dispositivo revocato cancella la propria
    cassaforte alla connessione successiva (versione 2.1.0, server 2.1 o più recente), ma un
    dispositivo che non si riconnette mai conserva ciò che aveva già letto.

## Tipi di account e armadietto dei criteri { #types-de-compte-et-casier-de-politique }

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

La prossima versione introduce dei tipi di account (interno, fornitore esterno, macchina) e un
criterio dell'organizzazione, pubblicati da un proprietario in uno **armadietto dei criteri**
(ADR 0086). L'amministratore non sceglie né cambia il tipo di un account; il suo ruolo si
limita a:

1. Registrare **una volta** l'armadietto dei criteri, con l'identificativo (32 caratteri
   esadecimali) e l'impronta che il proprietario gli comunica fuori banda:

    ```sh
    hirzlad admin casier-de-politique $ADM --casier ID --empreinte EMPREINTE
    ```

    Una seconda registrazione viene rifiutata: cambiare armadietto dei criteri equivale a
    cambiare organizzazione.

2. Produrre poi link di invito in **versione 2**, che contengono questo armadietto. `hirzlad
   invitation` lo fa automaticamente non appena è registrato. Una postazione in versione 2.2.0
   o precedente rifiuta un link versione 2: l'opzione `--v1` produce ancora un link
   versione 1.

In questa versione, il server rifiuta anche la sessione di un account la cui scadenza è
passata. La registrazione dell'armadietto dei criteri porta la directory dei dati alla
versione 6, senza ritorno possibile ([Aggiornare `hirzlad`](mise-a-jour.md)). Veda anche
[Tipi di account e criterio dell'organizzazione](../equipe/organisation.md).
