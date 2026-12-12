---
title: I Suoi dispositivi
description: Aggiungere una postazione al Suo account Hirzla in modalità Server, revocare un dispositivo perso o rubato e sapere quali password cambiare dopo la revoca.
---

# I Suoi dispositivi

In modalità Server, il Suo account può comprendere più dispositivi: ciascuno riceve i Suoi
armadietti condivisi, con una propria cassaforte e una propria password principale. La scheda
**Serveur › Vos appareils** (*Server › I Suoi dispositivi*) li elenca e consente di revocare un
dispositivo perso, rubato o eliminato. Queste funzioni sono disponibili dalla versione 2.1.0, come
la registrazione di un dispositivo (ADR 0081, annunciata nelle note della 2.0.0, che non è stata
pubblicata).

## Dispositivo di certificazione { #appareil-de-certification }

La postazione che si è unita per prima al server detiene la Sua **chiave di membro**: è un
**dispositivo di certificazione**. Solo esso può aggiungere un dispositivo al Suo account e
revocare un dispositivo. Un dispositivo aggiunto successivamente non è **mai** un dispositivo di
certificazione: legge e scrive nei Suoi armadietti condivisi, ma non può né registrare né revocare.

## L'elenco dei Suoi dispositivi { #la-liste-de-vos-appareils }

**Serveur › Vos appareils** mostra i dispositivi registrati a Suo nome, così come questa
postazione li conosce dall'ultima sincronizzazione:

- «Ce poste» (*Questa postazione*) per primo, poi «Appareil» (*Dispositivo*) seguito dall'inizio
  del suo identificativo;
- il **codice** che il dispositivo mostrava quando si è unito al Suo account (20 caratteri in
  gruppi di cinque): è ciò che Le consente di riconoscere un telefono o una postazione;
- la data di registrazione, poi il numero di armadietti che legge, oppure «révoqué» (*revocato*);
- un pulsante **Révoquer** (*Revoca*) per ogni altro dispositivo attivo.

![Scheda Vos appareils: questa postazione, poi un altro dispositivo attivo](/assets/captures/vos-appareils-clair.webp){ .capture width="1296" height="732" loading="lazy" }

Da riga di comando: `hirzla appareil liste`.

## Aggiungere un dispositivo { #ajouter-un-appareil }

Nella versione 2.2.0, il dispositivo da aggiungere è una **postazione** su cui usa la **riga di
comando**. L'applicazione per computer sa certificare un nuovo dispositivo, ma non sa essere essa
stessa il nuovo dispositivo: al primo avvio propone solo di creare una cassaforte.

Le servono: il link di invito del server (lo stesso usato per unirsi), il Suo dispositivo di
certificazione a portata di mano e almeno **un armadietto condiviso** nel Suo account.

**Sulla nuova postazione** (N):

1. Esegua `hirzla coffres enroler ALIAS LIEN` in un terminale (ALIAS è il nome locale della nuova
   cassaforte, LIEN il link `hirzla-invitation:…`, oppure `@file`).
2. Il comando mostra un **codice di controllo** di 20 caratteri, poi attende al massimo 10 minuti.

**Sul dispositivo di certificazione** (E), nell'applicazione:

3. Apra **Serveur › Ajouter un appareil** (*Server › Aggiungi un dispositivo*).
4. Inserisca il codice in **Code affiché par l'appareil** (*Codice mostrato dal dispositivo*) e
   faccia clic su **Chercher l'appareil** (*Cerca il dispositivo*).
5. L'applicazione mostra l'**Empreinte de votre clé de membre** (*Impronta della Sua chiave di
   membro*). La confronti, carattere per carattere, con quella mostrata dalla nuova postazione.
   Se sono identiche, faccia clic su **Les empreintes sont identiques : ajouter** (*Le impronte
   sono identiche: aggiungi*); altrimenti su **Annuler** (*Annulla*): qualcuno si sta
   interponendo.
6. L'applicazione mostra «Appareil certifié. Terminez sur l'appareil (mot de passe maître) ; ce
   poste attend…» (*Dispositivo certificato. Termini sul dispositivo (password principale);
   questa postazione è in attesa…*).

**Di nuovo sulla nuova postazione**:

7. Digiti `oui` se le impronte sono identiche.
8. Scelga la **password principale** di questa nuova cassaforte (due volte). È propria di questo
   dispositivo.
9. Il comando risponde «Appareil enrôlé : le coffre est rattaché à votre compte et
   synchronisé.» (*Dispositivo registrato: la cassaforte è collegata al Suo account e
   sincronizzata.*). Il dispositivo di certificazione annuncia «Appareil ajouté à N casier(s)
   partagé(s).» (*Dispositivo aggiunto a N armadietti condivisi.*).

Da riga di comando, il dispositivo di certificazione esegue i passaggi da 3 a 6 con
`hirzla appareil ajouter CODE`, e `hirzla serveur invitation` mostra il link (con un codice QR in
un terminale). Il pulsante **Afficher le lien d'invitation en code QR** (*Mostra il link di
invito come codice QR*) dell'applicazione fa lo stesso.

!!! warning "Limitazione"
    - Il nuovo dispositivo riceve i Suoi **armadietti condivisi**, non l'armadietto personale del
      dispositivo di certificazione: ogni dispositivo ha il proprio.
    - L'appuntamento dura **10 minuti**. Trascorso questo tempo: «L'appareil ne s'est pas
      présenté en 10 minutes : recommencez.» (*Il dispositivo non si è presentato entro 10
      minuti: ricominci.*).
    - Senza un armadietto condiviso nel Suo account, l'aggiunta viene rifiutata. Crei prima un
      armadietto condiviso (vedere [Armadietti condivisi e ruoli](casiers-partages.md)).
    - Un server in versione 1.x rifiuta la registrazione del dispositivo: «Ce serveur ne permet pas encore
      l'enrôlement» (*Questo server non consente ancora la registrazione del dispositivo*).

!!! note "In sviluppo"
    Al di fuori dei file pubblicati: le applicazioni Android e iOS, la cui schermata «Rejoindre mon
    compte» (*Unirsi al mio account*) svolge il ruolo del nuovo dispositivo. La scheda **Ajouter un
    appareil** parla già di un telefono; nella versione 2.2.0, solo una postazione con la riga di
    comando può unirsi al Suo account. Vedere [Telefoni](../installer/telephones.md).

## Revocare un dispositivo { #revoquer-un-appareil }

1. Da un **dispositivo di certificazione**, apra **Serveur › Vos appareils** e sincronizzi.
2. Riconosca il dispositivo dal suo codice, poi faccia clic su **Révoquer** sulla sua riga.
3. Legga la conferma **Révoquer cet appareil ?** (*Revocare questo dispositivo?*) e faccia clic
   su **Révoquer**.
4. L'applicazione annuncia «Appareil révoqué dans N casier(s). Leur clé a tourné.» (*Dispositivo
   revocato in N armadietti. La loro chiave è stata ruotata.*) e mostra l'elenco dei **segreti da
   cambiare**.

![Vos appareils dopo una revoca: dispositivi revocati ed elenco dei segreti da cambiare](/assets/captures/appareil-revoque-clair.webp){ .capture width="1296" height="1308" loading="lazy" }

Che cosa fa la revoca:

- è firmata dalla Sua chiave di membro e pubblicata in ogni armadietto in cui il dispositivo
  compare;
- la chiave di ciascuno di questi armadietti **ruota**: il dispositivo non legge più le nuove
  versioni;
- viene iscritta nel registro di trasparenza delle chiavi, anche se il dispositivo non compare in
  alcun armadietto;
- è **definitiva**: un dispositivo revocato non torna indietro. Per riutilizzarlo, lo aggiunga
  come nuovo dispositivo.

Da un dispositivo che non è di certificazione: «Ce poste ne détient pas votre clé de membre.
Révoquez l'appareil depuis un appareil de certification.» (*Questa postazione non detiene la Sua
chiave di membro. Revochi il dispositivo da un dispositivo di certificazione.*).

Da riga di comando: `hirzla appareil revoquer APPAREIL` (conferma con `oui`, oppure `--oui` fuori
da un terminale).

### I segreti da cambiare { #les-secrets-a-changer }

Dopo la revoca, il riquadro elenca i segreti degli armadietti che il dispositivo poteva leggere:
«L'appareil révoqué ne recevra plus rien. Ce qu'il lisait déjà, il a pu le copier : changez ces
mots de passe sur leurs sites ou leurs machines, puis mettez-les à jour ici.» (*Il dispositivo
revocato non riceverà più nulla. Ciò che leggeva già potrebbe averlo copiato: cambi queste
password sui rispettivi siti o macchine, poi le aggiorni qui.*). Le cambi iniziando dalle più
sensibili.

## Cancellazione alla revoca { #effacement-a-la-revocation }

Alla successiva connessione al server, un dispositivo revocato verifica la propria revoca firmata,
poi **cancella i suoi armadietti condivisi** e il suo collegamento al server. Il suo armadietto
personale e la sua cassaforte vengono conservati; torna in modalità Self. L'applicazione mostra:
«Ce poste a été révoqué depuis un autre de vos appareils. Les casiers partagés en ont été
effacés ; votre casier personnel est gardé. Pour les retrouver, ajoutez ce poste à votre compte
comme un nouvel appareil.» (*Questa postazione è stata revocata da un altro dei Suoi dispositivi.
Gli armadietti condivisi sono stati cancellati; il Suo armadietto personale è stato conservato. Per
ritrovarli, aggiunga questa postazione al Suo account come nuovo dispositivo.*).

!!! warning "Limitazione"
    La cancellazione è **cooperativa**: richiede un server in versione 2.1.0 o successiva e un
    dispositivo che si riconnette con una versione onesta di Hirzla. Un dispositivo che resta
    offline, o il cui software è stato modificato, conserva la propria copia. Ciò che ha letto
    prima potrebbe averlo copiato: solo il cambio delle password e la rotazione delle chiavi La
    proteggono.

## Dispositivo perso o rubato { #appareil-perdu-ou-vole }

1. Da un altro dispositivo di certificazione, **lo revochi** immediatamente (vedere sopra). La
   cassaforte del dispositivo perso resta cifrata dalla sua password principale, ma la revoca gli
   impedisce di leggere ciò che verrà scritto in seguito.
2. **Cambi i segreti** dell'elenco mostrato dopo la revoca, sui rispettivi siti e macchine, poi in
   Hirzla.
3. Avvisi il responsabile della sicurezza della Sua organizzazione.

Se il dispositivo perso era il Suo **unico** dispositivo di certificazione, non può più revocare
né aggiungere dispositivi da solo. Chieda ai proprietari dei Suoi armadietti condivisi di
rimuoverLa da ciascuno di essi (la chiave ruota), poi valuti con l'amministratore il seguito da
dare al Suo account. Il [kit di recupero](../utiliser/recouvrement.md) sblocca di nuovo la
cassaforte solo se possiede ancora una copia del suo file.

!!! warning "Non ancora disponibile"
    Specificato (ADR 0084) ma non ancora implementato: l'approvazione di un altro dei Suoi
    dispositivi prima di ogni apertura di un armadietto condiviso, che proteggerebbe anche un
    dispositivo rubato insieme alla sua password. Il recupero di un account tramite depositari
    (`roles.md`) è implementato in una libreria ma non è esposto né nell'applicazione né nella riga
    di comando.

## Se compare un dispositivo sconosciuto { #si-un-appareil-inconnu-apparait }

Il registro di trasparenza delle chiavi segnala «Appareil inconnu inscrit à votre nom»
(*Dispositivo sconosciuto registrato a Suo nome*) quando un dispositivo che non ha registrato è
iscritto con la Sua identità. L'avviso contiene un pulsante **Révoquer cet appareil** (*Revoca
questo dispositivo*). Lo revochi se non lo riconosce, e avvisi il Suo responsabile della
sicurezza. Vedere [Avvisi della modalità Server](alertes.md).
