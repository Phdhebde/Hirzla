---
title: Unirsi a un server
description: "Collegare la cassaforte per password Hirzla al server self-hosted hirzlad della Sua organizzazione con un link di invito e verificarne l'impronta."
---

# Unirsi a un server

In modalità Server, la Sua cassaforte sincronizza gli **armadietti condivisi** con il server
`hirzlad` della Sua organizzazione. Il server è cieco: trasporta operazioni sigillate sulla Sua
postazione e non riceve mai un segreto in chiaro né una chiave in grado di dissigillarne uno. Il
Suo **armadietto personale** non lascia mai la postazione, e la cassaforte resta utilizzabile
offline.

Le servono una cassaforte già creata e sbloccata ([Primi passi](../utiliser/index.md)) e un
amministratore del server. Per la differenza tra le due modalità, veda
[Modalità Self e modalità Server](../decouvrir/modes.md).

!!! warning "Nessun ritorno alla modalità Self"
    Una cassaforte collegata a un server resta tale: né l'applicazione né la riga di comando
    offrono la possibilità di «lasciare il server». Solo una revoca del dispositivo la scollega
    (vedere [I Suoi dispositivi](appareils.md)). Per tenere una cassaforte indipendente a parte,
    usi [più casseforti](../utiliser/plusieurs-coffres.md).

## 1. Trasmettere la Sua identità { #1-transmettre-votre-identite }

L'amministratore crea il Suo account a partire dalla Sua chiave pubblica di membro. Questa chiave
non consente di dissigillare alcun segreto.

1. Apra **Serveur › Votre identité** (*Server › La Sua identità*) e faccia clic su
   **Enregistrer votre clé publique…** (*Salva la Sua chiave pubblica…*). Consegni il file
   all'amministratore.
2. Gli legga l'**Empreinte de votre clé** (*Impronta della Sua chiave*), mostrata nella stessa
   scheda, attraverso un altro canale: a voce, al telefono. La confronterà prima di creare il Suo
   account.

L'impronta dimostra che il file ricevuto è davvero il Suo. Se viaggiasse insieme al file, chi
sostituisse il file sostituirebbe anche l'impronta.

## 2. Ricevere l'invito { #2-recevoir-linvitation }

L'amministratore Le consegna un **link di invito**: un testo che inizia con
`hirzla-invitation:`. Contiene l'indirizzo del server, il certificato dell'autorità del sito e
l'impronta del server. È lo stesso per tutti i membri e non contiene alcun segreto.

L'amministratore Le trasmette anche, preferibilmente attraverso un altro canale, l'**impronta del
server**: 20 caratteri tra lettere maiuscole e cifre, mostrati in gruppi di cinque, per esempio
`M7QKX R4PZD 2VNBT L6WEA`. È la riga `fingerprint` mostrata da `hirzlad init`. La lunga sequenza
esadecimale di 96 caratteri (`server_key_fingerprint`, mostrata anche da `hirzlad admin etat`)
**non** è quella che l'applicazione si aspetta. Vedere
[Installare e inizializzare hirzlad](../administrer/installer.md).

## 3. Unirsi con il link { #3-rejoindre-avec-le-lien }

1. Apra **Serveur › Rejoindre un serveur** (*Server › Unirsi a un server*) (oppure, nella
   schermata iniziale, la scheda **Votre organisation › Rejoindre** (*La Sua organizzazione ›
   Unirsi*)).
2. Incolli il link in **Lien d'invitation** (*Link di invito*) e faccia clic su **Rejoindre avec
   le lien** (*Unirsi con il link*).

![Scheda Rejoindre un serveur, con il campo Lien d'invitation](/assets/captures/rejoindre-un-serveur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Rejoindre un serveur, con il campo Lien d'invitation](/assets/captures/rejoindre-un-serveur-sombre.webp){ .capture .sombre width="1600" height="1030" loading="lazy" }

Il nucleo confronta l'impronta contenuta nel link con la chiave presentata dal server **prima di
inviargli qualsiasi cosa**. Se coincidono, l'applicazione annuncia:

- «Serveur rattaché par le lien d'invitation, empreinte vérifiée. Le serveur reconnaît votre
  compte.» (*Server collegato tramite il link di invito, impronta verificata. Il server riconosce
  il Suo account.*): la procedura è terminata;
- oppure «… Le serveur ne connaît pas encore votre compte : transmettez votre identité à
  l'administrateur.» (*… Il server non conosce ancora il Suo account: trasmetta la Sua identità
  all'amministratore.*): esegua il passaggio 1, poi faccia clic su **Synchroniser**
  (*Sincronizza*) una volta creato l'account.

![Server collegato tramite il link di invito, impronta verificata](/assets/captures/rejoindre-par-lien-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Server collegato tramite il link di invito, impronta verificata](/assets/captures/rejoindre-par-lien-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Un link troncato, modificato o di una versione sconosciuta viene rifiutato: «Lien d'invitation
non valide ou altéré. Demandez-le à nouveau à l'administrateur du serveur, ou saisissez
l'adresse, l'autorité et l'empreinte séparément.» (*Link di invito non valido o alterato. Lo
richieda di nuovo all'amministratore del server, oppure inserisca l'indirizzo, l'autorità e
l'impronta separatamente.*).

![Link di invito alterato rifiutato](/assets/captures/lien-d-invitation-altere-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Link di invito alterato rifiutato](/assets/captures/lien-d-invitation-altere-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Senza link: i tre elementi { #sans-lien-les-trois-elements }

Sotto «ou, sans lien, saisissez les trois éléments» (*oppure, senza link, inserisca i tre
elementi*):

1. **Adresse du serveur** (*Indirizzo del server*), come indicato nell'invito, per esempio
   `hirzla://coffre.exemple.fr` (porta 7443 per impostazione predefinita).
2. **Certificat de l'autorité du site** (*Certificato dell'autorità del sito*): **Choisir le
   fichier…** (*Scegli il file…*), poi il file PEM consegnato con l'invito. Serve ad aprire la
   connessione cifrata, non a dare fiducia al server.
3. **Empreinte du serveur (facultative)** (*Impronta del server (facoltativa)*): se la possiede,
   la inserisca. Il nucleo la confronta prima di qualsiasi invio, come con un link.
4. Faccia clic su **Rejoindre le serveur** (*Unirsi al server*).

Se non viene inserita alcuna impronta, compare la scheda **Confirmer l'empreinte du serveur**
(*Conferma l'impronta del server*), con lo stato «Empreinte non vérifiée» (*Impronta non
verificata*) e l'impronta presentata dal server. Nulla viene inviato al server prima della Sua
conferma.

1. La confronti, carattere per carattere, con quella che l'amministratore Le ha trasmesso
   attraverso un altro canale.
2. Ricopi l'impronta dell'amministratore in **Recopiez l'empreinte transmise par
   l'administrateur** (*Ricopi l'impronta trasmessa dall'amministratore*) (spazi e trattini
   vengono ignorati).
3. Faccia clic su **Confirmer l'empreinte** (*Conferma l'impronta*).

![Scheda Confirmer l'empreinte du serveur, impronta non verificata](/assets/captures/confirmer-l-empreinte-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

## Se l'impronta è diversa { #si-lempreinte-differe }

Con un link o un'impronta inserita, il nucleo rifiuta: «Empreinte inattendue : elle ne
correspond pas à la clé présentée. Rien n'a été enregistré ni envoyé. Vérifiez l'empreinte
auprès de son détenteur par un autre canal ; si elle est exacte, quelqu'un s'interpose
peut-être entre vous et le serveur.» (*Impronta inattesa: non corrisponde alla chiave
presentata. Nulla è stato registrato né inviato. Verifichi l'impronta con chi la detiene
attraverso un altro canale; se è esatta, forse qualcuno si sta interponendo tra Lei e il
server.*)

![Rifiuto Impronta inattesa: nulla è stato registrato né inviato](/assets/captures/empreinte-inattendue-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

Che cosa fare:

1. Non confermi nulla e non riprovi con un'altra impronta.
2. Chiami l'amministratore e rileggete insieme l'impronta, attraverso un canale che conosce
   (telefono, a voce), non tramite il messaggio con cui Le è arrivato il link.
3. Se l'impronta dell'amministratore è proprio quella che ha inserito, non si connetta da questa
   rete: forse un intermediario sta presentando un'altra chiave. L'amministratore verifica il
   server e la rete.

Un semplice errore di trascrizione si corregge rileggendo l'impronta: contiene solo le lettere
dalla A alla Z e le cifre da 2 a 7 (mai 0 né 1).

## Dopo il collegamento { #apres-le-rattachement }

La scheda **Connexion** (*Connessione*) mostra l'**Adresse** (*Indirizzo*), l'**Empreinte**
(*Impronta*) («vérifiée», *verificata*) e la **Dernière synchronisation** (*Ultima
sincronizzazione*). La barra superiore mostra lo stato («Synchronisé à 10:05», *Sincronizzato
alle 10:05*) e un pulsante **Synchroniser**.

![Vista Server dopo il collegamento: connessione sincronizzata e registro coerente](/assets/captures/serveur-synchronise-clair.webp){ .capture width="1600" height="1031" loading="lazy" }

- **Synchronisation automatique** (*Sincronizzazione automatica*): Désactivée (*Disattivata*),
  Toutes les minutes (*Ogni minuto*), **Toutes les 5 minutes** (*Ogni 5 minuti*) (predefinita),
  Toutes les 15 minutes (*Ogni 15 minuti*), Toutes les heures (*Ogni ora*). Impostazione di
  questa postazione.
- Il nucleo si connette solo durante una sincronizzazione o un'azione di condivisione, e solo
  verso il server collegato.
- Offline, i Suoi armadietti restano leggibili e modificabili; le modifiche partono alla
  sincronizzazione successiva. Due modifiche concorrenti vengono unite senza intervento; il valore
  scartato resta nella cronologia del segreto.
- Iscriva poi il Suo **Nom affiché** (*Nome visualizzato*) (Serveur › Votre identité): gli altri
  membri La trovano solo a partire da questo nome. Vedere
  [Armadietti condivisi e ruoli](casiers-partages.md).

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla serveur identite --sortie ma-cle-de-membre       # file per l'amministratore
hirzla serveur rejoindre 'hirzla-invitation:…'          # oppure @file-del-link
hirzla serveur rejoindre hirzla://coffre.exemple.fr --ac autorite.pem --empreinte M7QKXR4PZD2VNBTL6WEA
hirzla serveur confirmer M7QKXR4PZD2VNBTL6WEA           # se collegato senza --empreinte
hirzla serveur etat
hirzla serveur sync
```

Per creare subito una nuova cassaforte collegata al server, accanto a una cassaforte esistente:
`hirzla coffres rejoindre ALIAS LIEN`. Vedere [Server, dispositivi, approvazioni](../cli/serveur.md).

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

Sul ramo di sviluppo, `hirzlad` produce un link di invito **versione 2** non appena
l'organizzazione ha registrato un armadietto del criterio (vedere
[Tipi di account e criterio dell'organizzazione](organisation.md)). Hirzla 2.2.0 rifiuta questo
link come non valido; l'amministratore può produrre un link della versione precedente con
`hirzlad invitation --v1`.
