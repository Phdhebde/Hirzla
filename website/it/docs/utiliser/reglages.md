---
title: Riferimento delle impostazioni
description: Tutte le impostazioni dell'applicazione Hirzla, scheda per scheda (Generale, Sicurezza, Dati) e nella vista Server, con i valori predefiniti.
---

# Riferimento delle impostazioni

Questa pagina elenca ogni impostazione dell'applicazione desktop Hirzla 2.2.0, con il suo valore
predefinito e il luogo in cui è conservata. Aprire **Réglages** (*Impostazioni*) nel riquadro di
sinistra: tre schede, **Général** (*Generale*), **Sécurité** (*Sicurezza*) e **Données** (*Dati*),
si scorrono con il mouse o con ++arrow-left++ e ++arrow-right++. Le impostazioni della modalità
Server si trovano nella vista **Serveur** (*Server*).

Le impostazioni sono conservate in tre posti:

| Dove | Che cosa vi è conservato | Ambito |
| --- | --- | --- |
| Nella cassaforte | Blocco, appunti, sospensione, sessione | La cassaforte, qualunque sia la postazione che la sblocca |
| Su questa postazione (`preferences.json`) | Area di notifica, avvisi di digitazione, autorizzazione di Windows Hello / Touch ID | Questa postazione |
| Nella finestra dell'applicazione | Tema, durata di visualizzazione, sincronizzazione automatica, blocco «Bien démarrer» (*Per iniziare*) nascosto | Questa postazione |

![Impostazioni, scheda Général: schede Affichage e Sur ce poste](/assets/captures/reglages-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Impostazioni, scheda Général: schede Affichage e Sur ce poste](/assets/captures/reglages-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Scheda Generale { #onglet-general }

### Visualizzazione { #affichage }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Thème (*Tema*) | Celui du système, Clair, Sombre (*Quello del sistema, Chiaro, Scuro*) | Quello del sistema |
| Durée d'affichage d'un secret révélé (*Durata di visualizzazione di un segreto rivelato*) | 5, 10, 15 o 30 secondi | 15 secondi |

Queste due scelte si applicano immediatamente.

### Su questa postazione { #sur-ce-poste }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Garder Hirzla dans la zone de notification (*Mantieni Hirzla nell'area di notifica*) | Spuntato o no | Spuntato |
| Applications sans avertissement de saisie (*Applicazioni senza avviso di digitazione*) | Elenco delle applicazioni per le quali è stata spuntata «Ne plus m'avertir pour cette application» (*Non avvisarmi più per questa applicazione*) | Vuoto |

Spuntata, chiudere la finestra la nasconde senza bloccare la cassaforte; non spuntata, chiudere la
finestra blocca la cassaforte e chiude Hirzla. Su un desktop senza area di notifica, l'aiuto
indica «Ce bureau n'a pas de zone de notification : fermer la fenêtre verrouille le coffre et
arrête Hirzla.» (*Questo desktop non ha un'area di notifica: chiudere la finestra blocca la
cassaforte e chiude Hirzla.*). Vedere [Bloccare e sbloccare](deverrouillage.md).

Nell'elenco delle applicazioni, **Avertir de nouveau** (*Avvisa di nuovo*) ripristina l'avviso per
un'applicazione, **Avertir de nouveau pour toutes** (*Avvisa di nuovo per tutte*) per tutte.
Vedere [Digitazione automatica](saisie-automatique.md).

![Scheda Sur ce poste: area di notifica e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Sur ce poste: area di notifica e applicazioni senza avviso di digitazione](/assets/captures/reglages-sur-ce-poste-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Scheda Sicurezza { #onglet-securite }

### Cassaforte { #coffre }

| Impostazione | Scelte | Predefinito |
| --- | --- | --- |
| Verrouillage automatique après inactivité (*Blocco automatico dopo inattività*) | 1, 2, 5, 10, 15 o 30 minuti, 1, 4 o 8 ore | 5 minuti |
| Effacement du presse-papiers après une copie (*Svuotamento degli appunti dopo una copia*) | 10, 20 o 30 secondi, 1, 2 o 5 minuti | 30 secondi |
| Verrouiller aussi le coffre : à la mise en veille du poste (*Blocca la cassaforte anche: alla sospensione della postazione*) | Spuntato o no | Spuntato |
| Verrouiller aussi le coffre : au verrouillage de votre session (*Blocca la cassaforte anche: al blocco della sessione*) | Spuntato o no | Spuntato |

Fare clic su **Enregistrer les réglages** (*Salva le impostazioni*; «Réglages du coffre
enregistrés.», *Impostazioni della cassaforte salvate.*). Queste impostazioni sono salvate nella
cassaforte. La cassaforte viene bloccata anche quando si esce da Hirzla.

La scheda mostra anche la «Version du noyau» (*Versione del nucleo*) e la «Version de
l'application» (*Versione dell'applicazione*).

Da riga di comando, `hirzla settings` accetta valori al di fuori di questi elenchi: blocco da
30 secondi a 24 ore, appunti da 5 a 600 secondi. Un valore di questo tipo compare così com'è
nell'elenco dell'applicazione.

![Scheda Coffre: blocco dopo 5 minuti, appunti 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Coffre: blocco dopo 5 minuti, appunti 30 secondi, sospensione e sessione spuntate](/assets/captures/reglages-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).
    In modalità Server, un criterio dell'organizzazione potrà limitare il tempo di blocco e
    quello di svuotamento degli appunti: si applicherà il valore più restrittivo. Vedere
    [Tipi di account e criterio dell'organizzazione](../equipe/organisation.md).

### Password principale { #mot-de-passe-maitre }

Campi «Mot de passe actuel» (*Password attuale*), «Nouveau mot de passe» (*Nuova password*, almeno
12 caratteri) e «Confirmation» (*Conferma*), pulsante **Changer le mot de passe** (*Cambia la
password*). Il nucleo sigilla di nuovo la chiave della cassaforte; i segreti non vengono cifrati
di nuovo, e la vecchia password non sblocca più la cassaforte.

### Sblocco { #deverrouillage }

| Elemento | Predefinito |
| --- | --- |
| Elenco dei metodi e loro stato | Solo password principale, «Toujours valable» (*Sempre valida*) |
| Autoriser Windows Hello / Touch ID (*Consenti Windows Hello / Touch ID*) | Non spuntato (conservato su questa postazione) |
| Ajouter Clé de sécurité FIDO2… / Windows Hello… / Touch ID… (*Aggiungi chiave di sicurezza FIDO2… / Windows Hello… / Touch ID…*) | In base a ciò che la postazione consente |
| Retirer (*Rimuovi*) | Solo sull'ultimo metodo |

Vedere [Bloccare e sbloccare](deverrouillage.md).

### Kit di recupero { #kit-de-recouvrement }

| Impostazione | Limiti | Predefinito |
| --- | --- | --- |
| Parts à créer (*Frammenti da creare*) | Da 2 a 16 | 3 |
| Parts nécessaires (*Frammenti necessari*) | Da 2 a 16 | 2 |

**Créer le kit…** (*Crea il kit…*) scrive i frammenti in una cartella scelta; diventa **Remplacer le
kit…** (*Sostituisci il kit…*) quando esiste un kit. **Retirer le kit** (*Rimuovi il kit*) lo
elimina. Vedere [Kit di recupero e password principale](recouvrement.md).

### Protezione dei processi { #protection-des-processus }

Una tabella, in sola lettura, indica per il **Noyau** (*Nucleo*) e l'**Application**
(*Applicazione*) lo stato di tre misure del sistema:

| Misura | Significato |
| --- | --- |
| Mémoire hors fichier d'échange (*Memoria fuori dal file di paging*) | La memoria del processo non finisce sul disco |
| Vidages mémoire interdits (*Dump di memoria vietati*) | Un arresto anomalo non scrive la memoria in un file |
| Traçage interdit (*Tracciamento vietato*) | Un altro programma non può leggere la memoria del processo |

Ogni misura è «Appliquée» (*Applicata*), «Partielle» (*Parziale*), «Impossible sur ce système»
(*Impossibile su questo sistema*), «Échec» (*Non riuscita*) o «Non tentée (moteur web)» (*Non
tentata, motore web*). Il blocco della memoria è possibile solo su Linux, e solo se il sistema lo
consente (`LimitMEMLOCK=infinity` per il servizio, per esempio): vedere
[Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Scheda Dati { #onglet-donnees }

| Scheda | Che cosa fa | Pagina |
| --- | --- | --- |
| Importer (*Importa*) | **Importer un fichier CSV…** (*Importa un file CSV…*), **Importer depuis KeePass (KDBX)…** (*Importa da KeePass (KDBX)…*), **Importer un export de casier…** (*Importa un'esportazione di armadietto…*); tutto va nell'armadietto personale, tranne l'esportazione di armadietto, che crea un nuovo armadietto | [Importare](importer.md) |
| Export chiffré d'un casier (*Esportazione cifrata di un armadietto*) | «Casier» (*Armadietto*), poi «Phrase de passe tirée par Hirzla (huit mots, recommandé)» (*Passphrase estratta da Hirzla, otto parole, consigliato*; predefinito) o «Mot de passe choisi» (*Password scelta*, almeno 16 caratteri), e **Exporter…** (*Esporta…*) | [Esportare un armadietto](exporter-un-casier.md) |
| Supprimer ce coffre (*Elimina questa cassaforte*) | **Supprimer ce coffre…** (*Elimina questa cassaforte…*) cancella da questa postazione la cassaforte visualizzata, dopo due conferme | [Eliminare una cassaforte](supprimer-un-coffre.md) |

## Vista Server { #vue-serveur }

In modalità Server, le impostazioni della connessione si trovano in **Serveur**, non in
**Réglages**:

| Impostazione | Scelte | Predefinito | Conservata |
| --- | --- | --- | --- |
| Synchronisation automatique (*Sincronizzazione automatica*) | Désactivée, Toutes les minutes, Toutes les 5 minutes, Toutes les 15 minutes, Toutes les heures (*Disattivata, Ogni minuto, Ogni 5 minuti, Ogni 15 minuti, Ogni ora*) | Ogni 5 minuti | Nella finestra, su questa postazione |
| Nom affiché (*Nome visualizzato*, scheda Votre identité, *La Sua identità*) | Testo libero, **Enregistrer le nom** (*Salva il nome*) | Nessuno | Firmato e iscritto nel registro del server |

Il nucleo si connette al server solo durante una sincronizzazione o un'azione di condivisione, e
solo verso il server collegato. Il pulsante **Synchroniser** (*Sincronizza*), in alto nella
finestra, avvia una sincronizzazione in qualsiasi momento. Vedere
[Unirsi a un server](../equipe/index.md).

## Impostazioni dell'estensione { #reglages-de-lextension }

La finestra dell'estensione ha impostazioni proprie: **Clés d'accès** (*Passkey*, disattivate per
impostazione predefinita) e il generatore (lunghezza 20, simboli spuntati). Vedere
[Passkey](cles-d-acces.md) e [Compilare e salvare nel browser](navigateur.md).
