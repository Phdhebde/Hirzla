---
title: Riferimento delle impostazioni
description: "Tutte le impostazioni dell'applicazione Hirzla, sezione per sezione (Generale, Scorciatoie, Sicurezza, Condivisione…), con i valori predefiniti."
---

# Riferimento delle impostazioni

Questa pagina elenca ogni impostazione dell'applicazione desktop Hirzla 2.6.1, con il suo valore
predefinito e il luogo in cui è conservata. Aprire **Impostazioni** in fondo alla barra laterale
(++ctrl+comma++), poi scegliere una sezione nella colonna di sinistra, con il mouse o con
++arrow-up++ e ++arrow-down++.

Una scelta si applica appena viene fatta, senza pulsanti da premere. Solo la fonte degli
aggiornamenti, la password principale e il kit di recupero vanno confermati.

Le impostazioni sono conservate in tre posti:

| Dove | Che cosa vi è conservato | Ambito |
| --- | --- | --- |
| Nella cassaforte | Blocco, appunti, sospensione, sessione | La cassaforte, qualunque sia la postazione che la sblocca |
| Su questa postazione (`preferences.json`) | Lingua, area di notifica, ricerca rapida, avvisi di digitazione, autorizzazione di Windows Hello / Touch ID | Questa postazione |
| Su questa postazione (`mise-a-jour.json`) | Ricerca di nuove versioni e relativa fonte | Questa postazione |
| Nella finestra dell'applicazione | Tema, animazioni, durata di visualizzazione, scorciatoie da tastiera, sincronizzazione automatica, «Per iniziare» nascosto | Questa postazione |

![Impostazioni, sezione Generale: visualizzazione, finestra e digitazione](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Impostazioni, sezione Generale: visualizzazione, finestra e digitazione](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Generale { #general }

### Visualizzazione { #affichage }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Lingua | Sistema, Français, English, Español, Italiano, Deutsch | Sistema |
| Tema | Quello del sistema, Chiaro, Scuro | Quello del sistema |
| Animazioni | Discrete, Ovunque, Nessuna | Discrete |
| Durata di visualizzazione di un segreto rivelato | 5, 10, 15 o 30 secondi | 15 secondi |

Cambiare lingua ricarica la finestra; la cassaforte resta nel suo stato. «Sistema» segue la lingua
del sistema; quando non è nessuna delle cinque lingue, l'interfaccia è in inglese. La lingua scelta
vale anche per la riga di comando, salvo se `HIRZLA_LANG` o le variabili di lingua del sistema ne
indicano una.

«Discrete» anima ciò che si fa con il mouse; la tastiera risponde senza ritardo. Se il sistema
chiede di ridurre le animazioni, prevale la sua impostazione.

### Finestra e digitazione { #fenetre-et-saisie }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Mantieni Hirzla nell'area di notifica | Spuntato o no | Spuntato |
| Ricerca rapida con una scorciatoia di sistema | Spuntato o no | Non spuntato |
| Applicazioni senza avviso di digitazione | Elenco delle applicazioni per le quali si è chiesto di non essere più avvisati | Vuoto |

Con l'area di notifica spuntata, chiudere la finestra la nasconde senza bloccare la cassaforte; non
spuntata, chiudere la finestra blocca la cassaforte e chiude Hirzla. Su un desktop senza area di
notifica, l'aiuto indica che chiudere la finestra chiude Hirzla. Vedere [Bloccare e
sbloccare](deverrouillage.md).

La ricerca rapida apre una piccola finestra di ricerca da qualsiasi applicazione. **Cambia** ne
sceglie i tasti. Vedere [Da un'altra applicazione](raccourcis.md#depuis-une-autre-application).

Nell'elenco delle applicazioni, **Avvisa di nuovo** ripristina l'avviso per un'applicazione,
**Avvisa di nuovo per tutte** per tutte. Vedere [Digitazione automatica](saisie-automatique.md).

![Sezione Generale: area di notifica, ricerca rapida e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Sezione Generale: area di notifica, ricerca rapida e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

## Scorciatoie da tastiera { #raccourcis-clavier }

Questa sezione elenca tutti i comandi con i loro tasti e permette di cambiarli. **Ripristina
predefinite** riporta le scorciatoie originali. Vedere [Scorciatoie da tastiera](raccourcis.md).

## Aggiornamento { #mise-a-jour }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Cercare nuove versioni | Spuntata o no | Non spuntata: Hirzla non contatta alcun server |
| Fonte degli aggiornamenti | Indirizzo `https://` che termina con `/` | Pagina delle versioni pubblicate su GitHub |

**Cerca ora** interroga subito la fonte. Un criterio dell'organizzazione o il file
`mise-a-jour.conf` della postazione può imporre o vietare la fonte: la scheda lo indica
(«Impostazione fissata dalla Sua organizzazione.»). Vedere
[Aggiornare](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

La sezione mostra anche la «Versione del nucleo» e la «Versione dell'applicazione».

## Sicurezza { #securite }

### Blocco { #verrouillage }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Blocca dopo | 1, 2, 5, 10, 15 o 30 minuti, 1, 4 o 8 ore | 5 minuti |
| Cancella la copia dopo | 10, 15, 20 o 30 secondi, 1, 2 o 5 minuti | 30 secondi |
| Blocca la cassaforte anche: alla sospensione del computer | Spuntato o no | Spuntato |
| Blocca la cassaforte anche: al blocco della Sua sessione | Spuntato o no | Spuntato |

Queste impostazioni sono salvate nella cassaforte. La cassaforte viene bloccata anche quando si
esce da Hirzla.

Da riga di comando, `hirzla settings` accetta valori al di fuori di questi elenchi: blocco da 30
secondi a 24 ore, appunti da 5 a 600 secondi. Un valore di questo tipo compare così com'è
nell'elenco dell'applicazione.

![Sezione Sicurezza: blocco dopo 5 minuti, copia cancellata dopo 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1000" loading="lazy" }
![Sezione Sicurezza: blocco dopo 5 minuti, copia cancellata dopo 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1000" loading="lazy" }

In modalità Server, un criterio dell'organizzazione può limitare questi due tempi: si applica il
valore più restrittivo, compare «Imposto dall'organizzazione» e l'impostazione della cassaforte non
viene riscritta. Vedere [Tipi di account e criterio
dell'organizzazione](../equipe/organisation.md).

### Password principale { #mot-de-passe-maitre }

Campi «Password attuale», «Nuova password» (almeno
12 caratteri) e «Conferma», pulsante **Cambia la password**. Il nucleo sigilla di nuovo la chiave
della cassaforte; i segreti non vengono cifrati
di nuovo, e la vecchia password non sblocca più la cassaforte.

### Sblocco { #deverrouillage }

| Elemento | Predefinito |
| --- | --- |
| Elenco dei metodi e loro stato | Solo password principale, «Sempre valida» |
| Consenti Windows Hello / Touch ID | Non spuntato (conservato su questa postazione) |
| Aggiungi Chiave di sicurezza FIDO2… / Aggiungi Windows Hello… / Aggiungi Touch ID… | In base a ciò che la postazione consente |
| Rimuovi | Solo sull'ultimo metodo |

Vedere [Bloccare e sbloccare](deverrouillage.md).

### Kit di recupero { #kit-de-recouvrement }

| Impostazione | Limiti | Predefinito |
| --- | --- | --- |
| Frammenti da creare | Da 2 a 16 | 3 |
| Frammenti necessari | Da 2 a 16 | 2 |

**Crea il kit…** scrive i frammenti in una cartella scelta; diventa **Sostituisci il kit…** quando
esiste un kit. **Rimuovi il kit** lo
elimina. Vedere [Kit di recupero e password principale](recouvrement.md).

### Protezione dei processi { #protection-des-processus }

Una tabella, in sola lettura, indica per il **Nucleo** e l'**Applicazione** lo stato di tre misure
del sistema:

| Misura | Significato |
| --- | --- |
| Memoria esclusa dal file di swap | La memoria del processo non finisce sul disco |
| Dump della memoria vietati | Un arresto anomalo non scrive la memoria in un file |
| Tracciamento vietato | Un altro programma non può leggere la memoria del processo |

Ogni misura è «Applicata», «Parziale», «Impossibile su questo sistema», «Non riuscita» o «Non
tentata (motore web)». Il blocco della memoria è possibile solo su Linux, e solo se il sistema lo
consente (`LimitMEMLOCK=infinity` per il servizio, per esempio): vedere
[Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Importa ed esporta { #importer-et-exporter }

| Parte | Che cosa fa | Pagina |
| --- | --- | --- |
| Importa | **Importa segreti…** apre la pagina di importazione. Tutto va nell'armadietto personale, tranne l'esportazione di un armadietto, che crea un nuovo armadietto. | [Importare](importer.md) |
| Esportazione cifrata di un armadietto | «Armadietto», poi «Passphrase generata da Hirzla (otto parole, consigliato)» (predefinito) o «Password scelta» (almeno 16 caratteri), e **Esporta…** | [Esportare un armadietto](exporter-un-casier.md) |

## Eliminazione { #suppression }

**Elimina questa cassaforte…** cancella da questa postazione la cassaforte visualizzata, dopo due
conferme. Vedere [Eliminare una cassaforte](supprimer-un-coffre.md).

## Condivisione { #partage }

- **Server**: la connessione al server Hirzla e la sincronizzazione. Vedere [Unirsi a un
  server](../equipe/index.md).
- **I Suoi dispositivi** e **Approvazioni**: mostrati quando la cassaforte è collegata a un server.
- **Organizzazione**: il criterio della Sua organizzazione. Vedere [Tipi di account e criterio
  dell'organizzazione](../equipe/organisation.md).

### Server { #serveur }

In modalità Server, questa parte contiene le impostazioni della connessione:

| Impostazione | Scelte | Predefinito | Conservata |
| --- | --- | --- | --- |
| Sincronizzazione automatica | Disattivata, Ogni minuto, Ogni 5 minuti, Ogni 15 minuti, Ogni ora | Ogni 5 minuti | Nella finestra, su questa postazione |
| Nome visualizzato (scheda La Sua identità) | Testo libero, **Salva il nome** | Nessuno | Firmato e iscritto nel registro del server |

Il nucleo si connette al server solo durante una sincronizzazione o un'azione di condivisione, e
solo verso il server collegato. Il pulsante di sincronizzazione, in fondo alla barra laterale
accanto al nome della cassaforte, avvia una sincronizzazione in qualsiasi momento. Vedere [Unirsi a
un server](../equipe/index.md).

## Impostazioni dell'estensione { #reglages-de-lextension }

La finestra dell'estensione ha impostazioni proprie: **Passkey** (disattivate per
impostazione predefinita) e il generatore (lunghezza 20, simboli spuntati). Vedere
[Passkey](cles-d-acces.md) e [Compilare e salvare nel browser](navigateur.md).
