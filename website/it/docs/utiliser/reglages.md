---
title: Riferimento delle impostazioni
description: Tutte le impostazioni dell'applicazione Hirzla, scheda per scheda (Generale, Sicurezza, Dati) e nella vista Server, con i valori predefiniti.
---

# Riferimento delle impostazioni

!!! info "Dalla versione 2.6.0"

    L'applicazione desktop ha una nuova presentazione: una barra laterale mostra gli armadietti, le
    loro cartelle, il cestino e le impostazioni, e la scheda ha un solo pulsante principale. Le
    schermate e parte dei testi e delle scorciatoie di questa pagina mostrano ancora la precedente.

Questa pagina elenca ogni impostazione dell'applicazione desktop Hirzla 2.3.0, con il suo valore
predefinito e il luogo in cui è conservata. Aprire **Impostazioni** nel riquadro di
sinistra: tre schede, **Generale**, **Sicurezza** e **Dati**,
si scorrono con il mouse o con ++arrow-left++ e ++arrow-right++. Le impostazioni della modalità
Server si trovano nella vista **Server**.

Le impostazioni sono conservate in tre posti:

| Dove | Che cosa vi è conservato | Ambito |
| --- | --- | --- |
| Nella cassaforte | Blocco, appunti, sospensione, sessione | La cassaforte, qualunque sia la postazione che la sblocca |
| Su questa postazione (`preferences.json`) | Lingua, area di notifica, avvisi di digitazione, autorizzazione di Windows Hello / Touch ID | Questa postazione |
| Su questa postazione (`mise-a-jour.json`) | Ricerca di nuove versioni e relativa fonte | Questa postazione |
| Nella finestra dell'applicazione | Tema, durata di visualizzazione, sincronizzazione automatica, blocco «Per iniziare» nascosto | Questa postazione |

![Impostazioni, scheda Général: schede Affichage e Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Impostazioni, scheda Général: schede Affichage e Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Scheda Generale { #onglet-general }

### Visualizzazione { #affichage }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Lingua | Sistema, Français, English, Español, Italiano, Deutsch | Sistema |
| Tema | Quello del sistema, Chiaro, Scuro | Quello del sistema |
| Durata di visualizzazione di un segreto rivelato | 5, 10, 15 o 30 secondi | 15 secondi |

Il tema e la durata di visualizzazione si applicano immediatamente. Cambiare lingua ricarica la
finestra; la cassaforte resta nel suo stato. «Sistema» segue la lingua del sistema; quando non è
nessuna delle cinque lingue, l'interfaccia è in inglese. La lingua scelta vale anche per la riga
di comando, salvo se `HIRZLA_LANG` o le variabili di lingua del sistema ne indicano una.

### Su questa postazione { #sur-ce-poste }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Mantieni Hirzla nell'area di notifica | Spuntato o no | Spuntato |
| Applicazioni senza avviso di digitazione | Elenco delle applicazioni per le quali è stata spuntata «Non avvisarmi più per questa applicazione» | Vuoto |

Spuntata, chiudere la finestra la nasconde senza bloccare la cassaforte; non spuntata, chiudere la
finestra blocca la cassaforte e chiude Hirzla. Su un desktop senza area di notifica, l'aiuto
indica «Questo desktop non ha un'area di notifica: chiudere la finestra blocca la cassaforte e chiude Hirzla.» Vedere [Bloccare e sbloccare](deverrouillage.md).

Nell'elenco delle applicazioni, **Avvisa di nuovo** ripristina l'avviso per
un'applicazione, **Avvisa di nuovo per tutte** per tutte.
Vedere [Digitazione automatica](saisie-automatique.md).

![Scheda Sur ce poste: area di notifica e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Sur ce poste: area di notifica e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Aggiornamento { #mise-a-jour }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Cercare nuove versioni | Spuntata o no | Non spuntata: Hirzla non contatta alcun server |
| Fonte degli aggiornamenti | Indirizzo `https://` che termina con `/` | Pagina delle versioni pubblicate su GitHub |

**Cerca ora** interroga subito la fonte. Un criterio dell'organizzazione o il file
`mise-a-jour.conf` della postazione può imporre o vietare la fonte: la scheda lo indica
(«Impostazione fissata dalla Sua organizzazione.»). Vedere
[Aggiornare](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Scheda Sicurezza { #onglet-securite }

### Cassaforte { #coffre }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Blocco automatico dopo inattività | 1, 2, 5, 10, 15 o 30 minuti, 1, 4 o 8 ore | 5 minuti |
| Cancellazione degli appunti dopo una copia | 10, 20 o 30 secondi, 1, 2 o 5 minuti | 30 secondi |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Blocca la cassaforte anche: alla sospensione della postazione*) | Spuntato o no | Spuntato |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Blocca la cassaforte anche: al blocco della sessione*) | Spuntato o no | Spuntato |

Fare clic su **Enregistrer les réglages** (*Salva le impostazioni*; «Réglages du coffre
enregistrés.», *Impostazioni della cassaforte salvate.*). Queste impostazioni sono salvate nella
cassaforte. La cassaforte viene bloccata anche quando si esce da Hirzla.

La scheda mostra anche la «Versione del nucleo» e la «Versione dell'applicazione».

Da riga di comando, `hirzla settings` accetta valori al di fuori di questi elenchi: blocco da
30 secondi a 24 ore, appunti da 5 a 600 secondi. Un valore di questo tipo compare così com'è
nell'elenco dell'applicazione.

![Scheda Coffre: blocco dopo 5 minuti, appunti 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Coffre: blocco dopo 5 minuti, appunti 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

In modalità Server, un criterio dell'organizzazione può limitare il tempo di blocco e quello di
svuotamento degli appunti: si applica il valore più restrittivo, e l'impostazione della
cassaforte non viene riscritta. Vedere
[Tipi di account e criterio dell'organizzazione](../equipe/organisation.md).

### Password principale { #mot-de-passe-maitre }

Campi «Password attuale», «Nouveau mot de passe» (*Nuova password*, almeno
12 caratteri) e «Conferma», pulsante **Cambia la password**. Il nucleo sigilla di nuovo la chiave della cassaforte; i segreti non vengono cifrati
di nuovo, e la vecchia password non sblocca più la cassaforte.

### Sblocco { #deverrouillage }

| Elemento | Predefinito |
| --- | --- |
| Elenco dei metodi e loro stato | Solo password principale, «Sempre valida» |
| Consenti Windows Hello / Touch ID | Non spuntato (conservato su questa postazione) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Aggiungi chiave di sicurezza FIDO2… / Windows Hello… / Touch ID…*) | In base a ciò che la postazione consente |
| Rimuovi | Solo sull'ultimo metodo |

Vedere [Bloccare e sbloccare](deverrouillage.md).

### Kit di recupero { #kit-de-recouvrement }

| Impostazione | Limiti | Predefinito |
| --- | --- | --- |
| Frammenti da creare | Da 2 a 16 | 3 |
| Frammenti necessari | Da 2 a 16 | 2 |

**Crea il kit…** scrive i frammenti in una cartella scelta; diventa **Sostituisci il kit…** quando esiste un kit. **Rimuovi il kit** lo
elimina. Vedere [Kit di recupero e password principale](recouvrement.md).

### Protezione dei processi { #protection-des-processus }

Una tabella, in sola lettura, indica per il **Nucleo** e l'**Applicazione** lo stato di tre misure del sistema:

| Misura | Significato |
| --- | --- |
| Memoria esclusa dal file di swap | La memoria del processo non finisce sul disco |
| Dump della memoria vietati | Un arresto anomalo non scrive la memoria in un file |
| Tracciamento vietato | Un altro programma non può leggere la memoria del processo |

Ogni misura è «Applicata», «Parziale», «Impossibile su questo sistema», «Non riuscita» o «Non tentata (motore web)». Il blocco della memoria è possibile solo su Linux, e solo se il sistema lo
consente (`LimitMEMLOCK=infinity` per il servizio, per esempio): vedere
[Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Scheda Dati { #onglet-donnees }

| Scheda | Che cosa fa | Pagina |
| --- | --- | --- |
| Importa | **Importa un file CSV…**, **Importa da KeePass (KDBX)…**, **Importa un'esportazione di armadietto…**; tutto va nell'armadietto personale, tranne l'esportazione di armadietto, che crea un nuovo armadietto | [Importare](importer.md) |
| Esportazione cifrata di un armadietto | «Armadietto», poi «Phrase de passe tirée par Hirzla (huit mots, recommandé)» (*Passphrase estratta da Hirzla, otto parole, consigliato*; predefinito) o «Mot de passe choisi» (*Password scelta*, almeno 16 caratteri), e **Esporta…** | [Esportare un armadietto](exporter-un-casier.md) |
| Elimina questa cassaforte | **Elimina questa cassaforte…** cancella da questa postazione la cassaforte visualizzata, dopo due conferme | [Eliminare una cassaforte](supprimer-un-coffre.md) |

## Vista Server { #vue-serveur }

In modalità Server, le impostazioni della connessione si trovano in **Server**, non in
**Impostazioni**:

| Impostazione | Scelte | Predefinito | Conservata |
| --- | --- | --- | --- |
| Sincronizzazione automatica | Disattivata, Ogni minuto, Ogni 5 minuti, Ogni 15 minuti, Ogni ora | Ogni 5 minuti | Nella finestra, su questa postazione |
| Nom affiché (*Nome visualizzato*, scheda Votre identité, *La Sua identità*) | Testo libero, **Salva il nome** | Nessuno | Firmato e iscritto nel registro del server |

Il nucleo si connette al server solo durante una sincronizzazione o un'azione di condivisione, e
solo verso il server collegato. Il pulsante **Sincronizza**, in alto nella
finestra, avvia una sincronizzazione in qualsiasi momento. Vedere
[Unirsi a un server](../equipe/index.md).

## Impostazioni dell'estensione { #reglages-de-lextension }

La finestra dell'estensione ha impostazioni proprie: **Clés d'accès** (*Passkey*, disattivate per
impostazione predefinita) e il generatore (lunghezza 20, simboli spuntati). Vedere
[Passkey](cles-d-acces.md) e [Compilare e salvare nel browser](navigateur.md).
