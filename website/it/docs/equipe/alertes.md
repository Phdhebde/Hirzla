---
title: Avvisi della modalità Server
description: "Gli avvisi di Hirzla in modalità Server: quarantena, scritture congelate, registro delle chiavi sospetto, accesso perso, server non raggiungibile."
---

# Avvisi della modalità Server

In modalità Server, ogni postazione verifica ciò che il server le trasmette: firme, diritti,
registro di trasparenza delle chiavi. Quando qualcosa non torna, Hirzla non lo applica in
silenzio: mette una modifica in quarantena, congela le scritture di un armadietto o sospende la
condivisione, e glielo comunica. Questa pagina spiega ogni avviso e che cosa occorre fare. Queste
protezioni esistono dalla versione 1.0.0 (ADR 0045, 0059).

Gli avvisi compaiono in un banner nella parte superiore dell'applicazione (pulsante **Voir le
détail**, *Vedi i dettagli*), nell'indicatore di stato della barra superiore e nella vista
**Server**.

## Panoramica { #vue-densemble }

| Avviso | Che cosa succede | Che cosa fa Lei |
| --- | --- | --- |
| Modifica in quarantena | Una modifica sospetta attende la decisione di un proprietario | Proprietario: accettarla o rifiutarla (altrimenti rifiuto automatico dopo 7 giorni) |
| «Scritture congelate» | Una rimozione annunciata non è stata ricevuta da più di un'ora | Sincronizzare; se il congelamento persiste, avvisare il responsabile della sicurezza |
| «Registro sospetto: condivisione sospesa» | Il registro delle chiavi è incoerente | Avvisare il responsabile della sicurezza |
| «Accesso perso» | Il server non Le fornisce più un armadietto | Chiedere l'accesso al suo proprietario |
| «Server non raggiungibile» | Nessuna connessione sicura al server | Verificare la rete; nel frattempo lavorare offline |
| «Impronta da confermare» | L'impronta del server non è ancora confermata | Confrontarla con l'amministratore ([Unirsi a un server](index.md)) |
| Avvisi del registro (chiave usurpata, dispositivo sconosciuto, nome visualizzato sconosciuto…) | Un'iscrizione a Suo nome non proviene da Lei | Vedere più avanti |

## Quarantena { #quarantaine }

Una modifica va in quarantena quando è stata scritta **mentre il suo autore veniva rimosso** (per
esempio da un dispositivo che non aveva ancora ricevuto la sua rimozione), oppure quando
appartiene a un **ramo divergente** della storia dell'armadietto. Non viene né applicata né
mostrata ai membri che non sono proprietari.

1. In **Server › Armadietti condivisi**, faccia clic su
   **Quarantena** nella riga dell'armadietto.
2. La finestra **Quarantena di «…»** elenca ogni modifica:
   **Modifica**, **Autore**, **Causa** («Scritta durante la rimozione del suo autore» o «Branche divergente»
   (*Ramo divergente*)) e data di **Rifiuto automatico**.
3. Selezioni le modifiche, poi faccia clic su **Accetta** o **Rifiuta**.
   La decisione viene firmata dalla Sua postazione e inviata al server.
4. Se l'autore non dovrebbe più scrivere, faccia clic su **Retirer ce membre du casier**
   (*Rimuovi questo membro dall'armadietto*): tutti i suoi dispositivi vengono rimossi dall'armadietto, la cui chiave ruota. Per rimuovere solo il dispositivo in questione, gli chieda di
   revocarlo (vedere [I Suoi dispositivi](appareils.md)).

![Finestra Quarantena di un armadietto: modifica, autore, causa e data di rifiuto automatico](/assets/captures/quarantaine-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra Quarantena di un armadietto: modifica, autore, causa e data di rifiuto automatico](/assets/captures/quarantaine-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

- Solo un **proprietario** dell'armadietto accetta o rifiuta; gli altri vedono «Solo un proprietario dell'armadietto può accettare o rifiutare queste modifiche.»
- Si possono accettare solo le modifiche ai dati. Un'operazione di controllo (ruolo, membro)
  messa in quarantena non si accetta: va rifatta.
- Senza decisione, la modifica viene **rifiutata automaticamente dopo 7 giorni**, dalla prima
  postazione di un proprietario che sincronizza dopo la scadenza. Questo tempo non è impostabile
  in alcun client.

Da riga di comando: `hirzla quarantaine CASIER`, poi `hirzla quarantaine CASIER accepter OP…`
o `rejeter OP…`.

## Scritture congelate { #ecritures-gelees }

Il registro delle chiavi annuncia la rimozione di un membro da un armadietto, ma il server non Le
ha trasmesso l'operazione corrispondente da **più di un'ora**. Per non scrivere segreti che un
membro rimosso potrebbe ancora leggere, la postazione **congela le scritture** di questo
armadietto: lo stato dell'armadietto diventa «Scritture congelate» e il
banner mostra «Scritture congelate in un armadietto condiviso.»

- La lettura e la sincronizzazione continuano; le scritture e l'amministrazione dell'armadietto
  vengono rifiutate.
- Il congelamento si scioglie da solo non appena l'operazione arriva.
- Faccia clic su **Sincronizza**. Se il congelamento persiste, avvisi il Suo
  responsabile della sicurezza: forse il server sta trattenendo l'operazione.

![Armadietto condiviso con scritture congelate, con il banner di avviso](/assets/captures/casier-gele-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Armadietto condiviso con scritture congelate, con il banner di avviso](/assets/captures/casier-gele-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Registro sospetto { #registre-suspect }

La scheda **Registro di trasparenza delle chiavi** mostra
«Registro sospetto: condivisione sospesa» quando il server presenta un registro incoerente: radice
ricalcolata diversa da quella firmata, registro più corto di un registro già verificato (vecchio
backup o storia riscritta), voce che viola le regole, testa diversa da quella vista da un'altra
postazione, o prova contraddittoria.

- I Suoi armadietti restano leggibili e modificabili.
- Il nucleo rifiuta qualsiasi nuova assegnazione di ruolo e qualsiasi nuovo armadietto condiviso.
- Lo stato non torna sano da solo. Avvisi il Suo responsabile della sicurezza.

## Avvisi del registro delle chiavi { #alertes-du-registre-des-cles }

La scheda **Registro di trasparenza delle chiavi** elenca anche questi avvisi:

| Avviso | Significato | Che cosa fare |
| --- | --- | --- |
| «Chiave di membro usurpata» | Una chiave che non è la Sua è iscritta a Suo nome | Avvisare il responsabile della sicurezza |
| «Dispositivo sconosciuto iscritto a Suo nome» | Un dispositivo che non ha registrato è iscritto a Suo nome | Pulsante **Revoca questo dispositivo** se non lo riconosce, poi avvisare il responsabile della sicurezza |
| «Revoca sconosciuta» | Una revoca che non ha effettuato è iscritta a Suo nome | Verificare i Suoi dispositivi, avvisare il responsabile della sicurezza |
| «Nome visualizzato sconosciuto iscritto a Suo nome» | Un nome visualizzato che non ha scelto è iscritto a Suo nome | Verificare il Suo nome in **Server › La Sua identità**, avvisare il responsabile della sicurezza |
| «Rimozione annunciata, non ricevuta» | Vedere «Scritture congelate» più sopra | Sincronizzare |
| «Rimozione non iscritta nel registro» | Una rimozione che ha pubblicato non è iscritta nel registro da più di un'ora | Sincronizzare; se persiste, avvisare l'amministratore |
| «Computer non iscritto nel registro» | Il certificato di questa postazione non è iscritto nel registro da più di un'ora | Sincronizzare; se persiste, avvisare l'amministratore |
| «Operazioni trattenute» | Alcune operazioni attendono da più di un'ora una dipendenza che il server non trasmette | Sincronizzare; se persiste, avvisare l'amministratore |

Per revocare un dispositivo sconosciuto, veda anche [I Suoi dispositivi](appareils.md).

## Accesso perso { #acces-perdu }

«Accesso perso: il server non Le fornisce più questo armadietto. Chieda l'accesso al suo proprietario.» È stato rimosso dall'armadietto, oppure il server non glielo trasmette più. Chieda
a un proprietario dell'armadietto di aggiungerLa di nuovo.

## Server non raggiungibile { #serveur-injoignable }

«Server irraggiungibile, oppure connessione sicura impossibile. Verifichi l'indirizzo e la rete, poi riprovi. I Suoi segreti restano disponibili su questo computer.»

Nulla va perso: i Suoi armadietti restano leggibili e modificabili, e le modifiche partono alla
sincronizzazione successiva. Se la connessione non riesce su una rete funzionante, avvisi
l'amministratore del server.

## Il server rifiuta questa postazione { #le-serveur-refuse-ce-poste }

«Le serveur refuse ce poste. Si votre compte n'existe pas encore, transmettez votre identité à
son administrateur, puis synchronisez. Si ce poste a été révoqué depuis un autre de vos
appareils, c'est définitif : il ne recevra plus rien.» (*Il server rifiuta questa postazione. Se
il Suo account non esiste ancora, trasmetta la Sua identità al suo amministratore, poi
sincronizzi. Se questa postazione è stata revocata da un altro dei Suoi dispositivi, la revoca è
definitiva: non riceverà più nulla.*)

Il server volutamente non dice quale delle due cause si applica. Se il Suo account è stato appena
richiesto, ne attenda la creazione; se il dispositivo è stato revocato, lo aggiunga di nuovo al
Suo account (vedere [I Suoi dispositivi](appareils.md)).

## Altri stati della sincronizzazione { #autres-etats-de-la-synchronisation }

L'indicatore della barra superiore può mostrare anche «Rifiutato dal server» o «Sincronizzazione impossibile»; i dettagli compaiono
nella scheda **Connessione** della vista Server. Una quota superata vi compare come
«Quota del server superata. Avvisi il suo amministratore.»
