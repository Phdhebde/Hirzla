---
title: Specifiche
description: "Specifiche di Hirzla: formato della cassaforte, protocollo di sincronizzazione, API locale, crittografia post-quantistica, traguardo di sicurezza."
---

# Specifiche

Questa pagina rimanda alle specifiche di Hirzla, raccolte nella cartella
[`docs/`](https://github.com/Phdhebde/Hirzla/tree/main/docs) del repository, e spiega a che cosa
serve ciascuna. Sono in francese. Il formato della cassaforte e il protocollo vengono scritti prima
di essere implementati; un cambiamento di formato passa per un ADR e un numero di versione.

!!! warning "Limitazione"
    Alcuni documenti risalgono al 15 novembre 2026 e su alcuni punti sono in ritardo rispetto al
    codice (sblocco hardware, congelamento, quarantena, approvazioni, distribuiti in seguito),
    oppure descrivono il traguardo completo del prodotto anziché l'esistente. In caso di
    discordanza, fa fede il codice. Lo [stato delle funzioni](../decouvrir/fonctions.md) indica ciò
    che è distribuito.

## Formati e protocolli { #formats-et-protocoles }

| Documento | Contenuto |
| --- | --- |
| [Formato della cassaforte](https://github.com/Phdhebde/Hirzla/blob/main/docs/format.md) | Il file `.hirzla`: intestazione, metodi di sblocco, gerarchia delle chiavi, armadietti, segreti, cartelle, operazioni, codifica CBOR canonica, limiti. `FORMAT_VERSION` vale 3 per una cassaforte nuova, 4 per una cassaforte legata alla postazione. |
| [Protocollo di sincronizzazione](https://github.com/Phdhebde/Hirzla/blob/main/docs/sync-protocol.md) | Messaggi tra la postazione e `hirzlad`, autenticazione legata alla sessione TLS, unione deterministica, compattazione, revoca, registrazione di un dispositivo. |
| [API locale del nucleo](https://github.com/Phdhebde/Hirzla/blob/main/docs/api-locale.md) | Il canale tra i client (applicazione, CLI, host nativo) e `hirzla-core`: frame, operazioni, codici di errore, profili. Il numero nell'intestazione del documento non è quello dell'ultima versione dell'API: ogni sezione indica la versione che l'ha introdotta. |
| [Registro di trasparenza](https://github.com/Phdhebde/Hirzla/blob/main/docs/transparence.md) | Il registro delle chiavi pubbliche in sola aggiunta: albero di Merkle, teste firmate, prove, ciò che ogni postazione verifica e gli avvisi che emette. |
| [Eventi di audit](https://github.com/Phdhebde/Hirzla/blob/main/docs/evenements.md) | Catalogo degli eventi del registro, codifica, catena di hash, punti di controllo firmati, verifica offline, formati di esportazione (JSON, CEF, syslog). |
| [Integrazione Hornn](https://github.com/Phdhebde/Hirzla/blob/main/docs/integration-hornn.md) | Come l'agente del bastione Hornn usa un segreto senza che l'utente lo veda: membro macchina, autorizzazione di sessione firmata. |

## Sicurezza { #securite }

| Documento | Contenuto |
| --- | --- |
| [Crittografia](https://github.com/Phdhebde/Hirzla/blob/main/docs/crypto.md) | Suite ibrida V1 (P-384 con ML-KEM-1024, P-384 con ML-DSA-87, AES-256-GCM, HKDF-SHA-512, Argon2id), combinatore ibrido, separazione dei domini, gerarchia delle chiavi. |
| [Modello di minaccia](https://github.com/Phdhebde/Hirzla/blob/main/docs/modele-de-menace.md) | Risorse, attaccanti, ciò che è protetto e ciò che non lo è. Riepilogo pubblico: [Modello di minaccia e limiti](../securite/modele-de-menace.md). |
| [Traguardo di sicurezza](https://github.com/Phdhebde/Hirzla/blob/main/docs/cible-de-securite.md) | Bozza v2 del documento di ingresso di una valutazione CSPN: perimetro, ipotesi, minacce, funzioni di sicurezza. Hirzla non è né certificato né qualificato. |
| [Ruoli e diritti](https://github.com/Phdhebde/Hirzla/blob/main/docs/roles.md) | I sei ruoli, i tre livelli (organizzazione, armadietto, segreto), i gruppi, e la loro traduzione in chiavi e firme. |
| [Architettura](https://github.com/Phdhebde/Hirzla/blob/main/docs/architecture.md) | Componenti, flussi e confini di fiducia. Riepilogo: [Architettura del codice](architecture.md). |

## Valutazione { #evaluation }

La cartella [`docs/evaluation/`](https://github.com/Phdhebde/Hirzla/tree/main/docs/evaluation)
prepara un'eventuale valutazione CSPN. Non equivale né a una certificazione né a un audit.

| Documento | Contenuto |
| --- | --- |
| [Guida all'installazione e all'uso sicuro](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/guide-agd.md) | Configurazione prevista per la valutazione su Linux x86-64: installazione, server, esercizio. |
| [Interfacce da testare](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/interfaces.md) | Tutte le superfici attraverso cui entra un dato esterno, con i loro limiti, il codice che le decodifica e il target di fuzzing associato. |
| [Dipendenze di terze parti](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/dependances.md) | Inventario delle dipendenze bloccate e del loro stato. |
| [Revisione interna](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/revue-interne.md) | Revisioni di sicurezza condotte dal progetto stesso (novembre e dicembre 2026). Non si tratta di un audit esterno. |
| [Piano di test manuali](https://github.com/Phdhebde/Hirzla/blob/main/docs/evaluation/plan-de-tests-v1.md) | Casi da eseguire su macchine reali prima di una versione. |

Vedere anche [Test, revisione e valutazione](../securite/evaluation.md).

## Distribuzione e hardware { #livraison-et-materiel }

| Documento | Contenuto |
| --- | --- |
| [Distribuzione](https://github.com/Phdhebde/Hirzla/blob/main/docs/livraison.md) | Produzione, firma e pubblicazione dei programmi di installazione; compilazione riproducibile; manifesto dei client. Alcune sezioni descrivono piani non realizzati (AppImage, repository di pacchetti firmati). |
| [Guida dell'editore](https://github.com/Phdhebde/Hirzla/blob/main/docs/guide-signature.md) | Ciò che l'editore fa personalmente per firmare e pubblicare una versione. |
| [Prototipi di custodia hardware](https://github.com/Phdhebde/Hirzla/blob/main/docs/keystore-prototypes.md) | Risultati e test manuali per TPM, Secure Enclave, Windows Hello, FIDO2. |
| [Installare su uno smartphone](https://github.com/Phdhebde/Hirzla/blob/main/docs/installer-sur-un-telephone.md) | Procedura per sviluppatori per Android e iOS. |
| [Chiave dell'editore](https://github.com/Phdhebde/Hirzla/blob/main/docs/cles/hirzla-editeur.hex) | Chiave pubblica ibrida dell'editore, in esadecimale. La sua impronta si trova in `SECURITY.md`. |

## Riferimento { #reference }

| Documento | Contenuto |
| --- | --- |
| [Glossario](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) | I termini fissati in francese e il loro nome nel codice. Versione pubblica: [Glossario](../aide/glossaire.md). |
| [Decisioni di architettura](https://github.com/Phdhebde/Hirzla/tree/main/docs/adr) | Un file per decisione. Tabella: [Decisioni di architettura](adr.md). |
| [Note di rilascio](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) | Novità e limiti noti di ogni versione. |

I documenti `docs/installation.md`, `docs/feuille-de-route.md` e `docs/PROMPTS.md` sono storici o
superati su diversi punti; questo sito li sostituisce per l'installazione e l'uso.
