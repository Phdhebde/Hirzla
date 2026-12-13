---
title: Passkey
description: "Creare e usare passkey custodite nella cassaforte Hirzla tramite l'estensione del browser: attivazione, accesso, phishing e limitazioni."
---

# Passkey

Hirzla può creare e custodire le Sue passkey (standard WebAuthn) nella cassaforte, e poi usarle
per accedere ai siti. Tutto passa dall'estensione del browser, e la modalità è **disattivata per
impostazione predefinita**. La chiave privata non lascia mai il nucleo: è il nucleo a firmare per
il sito, dopo il Suo clic. Disponibile dalla versione 1.2.0.

Servono l'estensione Hirzla e il suo host nativo installati: vedere
[Installare l'estensione](../installer/extension.md).

## Attivare la modalità Passkey { #activer-le-mode-cles-dacces }

1. Aprire la finestra dell'estensione (icona Hirzla o ++alt+shift+h++).
2. Nella scheda **Clés d'accès** (*Passkey*), che indica «Désactivées : Hirzla ne lit aucune
   page.» (*Disattivate: Hirzla non legge nessuna pagina.*), fare clic su **Activer** (*Attiva*).
3. Il browser chiede di consentire l'estensione su tutti i siti `https`: accettare.
4. La scheda indica «Activées : Hirzla propose ses clés d'accès sur les sites en https.»
   (*Attivate: Hirzla propone le sue passkey sui siti https.*).

Per vedere le richieste di accesso dei siti, l'estensione deve inserire un piccolo script in ogni
pagina `https` (solo nel frame principale). Per questo la modalità è disattivata per impostazione
predefinita: finché lo è, Hirzla non legge nessuna pagina. **Désactiver** (*Disattiva*) rimuove
questi script e restituisce l'autorizzazione al browser.

!!! warning "Limitazione"
    Nella versione 2.2.0, la richiesta di autorizzazione del browser chiude spesso la finestra
    dell'estensione prima del termine dell'attivazione. Se la scheda indica ancora «Désactivées»
    quando la si riapre, fare di nuovo clic su **Activer**: l'autorizzazione è già concessa, non
    viene posta nessuna nuova domanda. Ricaricare poi le schede già aperte.

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).
    L'estensione attiva la modalità anche quando la richiesta del browser chiude la sua finestra,
    e la estende alle schede `https` già aperte.

## Creare una passkey { #creer-une-cle-dacces }

1. Con la cassaforte sbloccata, sul sito, scegliere di creare una passkey (spesso nelle
   impostazioni di sicurezza del proprio account).
2. Si apre una finestra «Nouvelle clé d'accès» (*Nuova passkey*) di Hirzla: «Créer une clé
   d'accès Hirzla pour ce site :» (*Creare una passkey Hirzla per questo sito:*), con il nome del
   sito e dell'account.
3. Verificare il sito mostrato in alto, poi fare clic su **Créer la clé d'accès** (*Crea la
   passkey*).

La chiave viene archiviata nell'armadietto personale della cassaforte (con più casseforti
sbloccate: la cassaforte predefinita se è sbloccata, altrimenti la prima cassaforte sbloccata).
Come tutto l'armadietto personale, resta su questo dispositivo: non viene inviata al server in
modalità Server.

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).
    La finestra di creazione propone gli elenchi «Casier» (*Armadietto*) e «Dossier» (*Cartella*)
    per scegliere dove archiviare la chiave.

## Accedere con una passkey { #se-connecter-avec-une-cle-dacces }

1. Sul sito, scegliere di accedere con una passkey.
2. La finestra «Connexion par clé d'accès» (*Accesso con passkey*) elenca i Suoi account per
   questo sito: «Se connecter avec :» (*Accedi con:*). Con più casseforti, ogni account indica
   «Coffre : alias» (*Cassaforte: alias*).
3. Fare clic su **Utiliser** (*Usa*) accanto all'account desiderato.

Altri pulsanti:

| Pulsante | Effetto |
| --- | --- |
| **Utiliser un autre appareil** (*Usa un altro dispositivo*) | Restituisce il controllo al browser, che propone il proprio autenticatore (telefono, chiave di sicurezza, sistema). |
| **Annuler** (*Annulla*) | Rifiuta la richiesta; il sito riceve un rifiuto. |
| **Réessayer** (*Riprova*) | Dopo un messaggio di errore, per esempio una volta sbloccata la cassaforte. |

Hirzla lascia rispondere il browser da solo, senza aprire la propria finestra, quando la modalità
è disattivata, quando il nucleo non risponde, quando non c'è una cassaforte, o quando la
cassaforte è sbloccata ma non esiste alcun account Hirzla per quel sito. Se la cassaforte è
bloccata, la finestra si apre e invita a sbloccarla.

### Messaggi frequenti { #messages-frequents }

| Messaggio | Che cosa fare |
| --- | --- |
| «Le coffre est verrouillé. Ouvrez-le dans Hirzla, puis cliquez sur Réessayer.» (*La cassaforte è bloccata. La sblocchi in Hirzla, poi faccia clic su Riprova.*) | Sbloccare la cassaforte nell'applicazione, poi **Réessayer**. |
| «Ce site demande une vérification récente…» (*Questo sito richiede una verifica recente…*) | Il sito esige che Lei abbia dimostrato la Sua identità di recente. Bloccare e poi sbloccare di nuovo la cassaforte in Hirzla, poi **Réessayer**. |
| «Une clé d'accès Hirzla existe déjà pour ce compte sur ce site.» (*Esiste già una passkey Hirzla per questo account su questo sito.*) | Usare la chiave esistente. |
| «Ce site demande un algorithme que Hirzla ne prend pas en charge.» (*Questo sito richiede un algoritmo che Hirzla non supporta.*) | Usare un altro dispositivo. |
| «Hirzla ne répond pas. Ouvrez l'application Hirzla, puis cliquez sur Réessayer.» (*Hirzla non risponde. Apra l'applicazione Hirzla, poi faccia clic su Riprova.*) | Avviare l'applicazione. |

Hirzla dichiara al sito una verifica dell'utente solo se la cassaforte è stata sbloccata meno di
5 minuti prima, con la password principale o con un metodo hardware.

## Protezione dal phishing { #protection-contre-lhameconnage }

Una passkey è legata a un dominio. Il **nucleo** verifica, prima di qualsiasi firma:

- che la pagina sia servita in `https`;
- che il dominio della chiave sia il sito stesso o un dominio superiore (`exemple.fr` per
  `compte.exemple.fr`);
- che questo dominio non sia un suffisso pubblico (`fr`, `co.uk`, `github.io`…), in base a un
  elenco fissato in ogni versione di Hirzla, senza chiamate di rete.

L'origine è quella fornita dal browser, mai quella dichiarata dalla pagina. Un sito falso con un
altro nome di dominio non può quindi far firmare una chiave del sito vero, anche se l'estensione o
l'host nativo fossero compromessi. La finestra di Hirzla mostra il sito visto dal browser («Site
vu par le navigateur, en https», *Sito visto dal browser, in https*) o il dominio della chiave; la
pagina non può né disegnare in questa finestra né farvi clic.

## Nell'applicazione { #dans-lapplication }

Una passkey compare nell'elenco con il tipo «Clé d'accès» (*Passkey*, sotto il filtro **Tout**,
*Tutto*). La sua scheda mostra il «Site» (*Sito*), l'«Identifiant» (*Nome utente*), il «Nom
affiché» (*Nome visualizzato*), e ricorda:

- «Clé privée» (*Chiave privata*): custodita nella cassaforte, mai mostrata né copiata; firma
  solo per quel sito, dall'estensione Hirzla;
- «Protection» (*Protezione*): una passkey custodita in una cassaforte è meno protetta di una
  chiave di sicurezza hardware: è esposta quanto un file della Sua postazione.

È possibile contrassegnarla come preferita, spostarla nel cestino o eliminarla come qualsiasi
segreto. Non si può modificare, e l'applicazione non può crearne. La riga di comando la elenca
(`hirzla ls`) ma non firma mai.

## Limitazioni { #limites }

!!! warning "Limitazione"
    - Una passkey in una cassaforte software è meno protetta di una chiave di sicurezza
      hardware: un software malevolo che controlla la Sua sessione mentre la cassaforte è
      sbloccata può usarla.
    - Viene servito solo il frame principale della pagina: un accesso con passkey in un frame
      incorporato passa dal browser.
    - Attivare la modalità inserisce uno script in ogni pagina `https`, e una pagina può sapere
      che la modalità è attiva.
    - Solo gli algoritmi ES256 ed Ed25519. Nessuna importazione né esportazione di passkey verso
      un altro gestore di password.
    - Hirzla non è registrato come fornitore di passkey del sistema (Windows, macOS): funziona
      solo nel browser in cui è installata l'estensione.
    - La modalità Passkey è esclusa dalla configurazione prevista per la valutazione CSPN.

Il funzionamento dettagliato è descritto
nell'[ADR 0079](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0079-cles-d-acces-passkeys.md)
(in francese).
