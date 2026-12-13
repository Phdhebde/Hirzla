---
title: Glossario
description: "Glossario del gestore di password Hirzla: cassaforte, armadietto, segreto sigillato, accesso temporaneo, nucleo, registro di trasparenza."
---

# Glossario

Questo glossario definisce i termini usati da Hirzla, nell'applicazione come in questa
documentazione. Per ogni termine indica il nome francese, quello che compare nell'interfaccia
dell'applicazione (per ora in francese), e il nome usato nel codice, in inglese. Riprende il
glossario di riferimento del progetto,
[`docs/glossaire.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/glossaire.md) (in francese).

## Cassaforte e segreti { #coffre-et-secrets }

| Termine | Francese | Nel codice | Definizione |
| --- | --- | --- | --- |
| Cassaforte | Coffre | `Vault` | L'insieme degli armadietti di un utente o di un'organizzazione. Su una postazione, un file `.hirzla`. |
| Armadietto | Casier | `Locker` | Gruppo di segreti che condividono una chiave e dei diritti. |
| Armadietto personale | Casier personnel | `PersonalLocker` | Armadietto di un solo membro; contiene anche l'elenco dei suoi dispositivi. Non è sincronizzato dal server. |
| Cartella | Dossier | `Folder` | Organizzazione ad albero dei segreti di un armadietto. Una cartella non porta né chiave né diritti. |
| Albero visualizzato | Arbre affiché | `FolderTree` | L'albero delle cartelle così come ogni postazione lo calcola a partire dallo stato unificato. |
| Segreto | Secret | `Secret` | Una voce della cassaforte: password, nota, chiave SSH, connessione, codice TOTP, passkey, file. |
| Sigillato / dissigillato | Scellé / descellé | `sealed` / `unsealed` | Stato di un segreto: cifrato a riposo, oppure decifrato in memoria. |
| Bloccato / sbloccato | Verrouillé / ouvert | `locked` / `unlocked` | Stato della cassaforte: la sua chiave non è disponibile, oppure è disponibile. |
| Versione | Version | `Version` | Stato completo di un segreto in un dato momento; la cronologia conserva le versioni precedenti. |
| Accesso temporaneo | Bail | `Lease` | Accesso a un segreto limitato nel tempo. |
| Passphrase | Phrase de passe | `Passphrase` | Parole estratte a caso da un elenco, separate tra loro; una delle modalità del generatore. |
| Modello | Modèle | `Template` | Schema che stabilisce la natura di ogni posizione di un valore generato (lettera, cifra, simbolo). |
| Profilo di generazione | Profil de génération | `Profile` | Impostazioni del generatore salvate con un nome, per esempio «Site capricieux» (*Sito capriccioso*). |
| Connessione SSH | Connexion SSH | `SshConnection` | Segreto che descrive un accesso SSH: host, porta, account, password o chiave collegata, host di salto, impronta dell'host. |
| Connessione RDP | Connexion RDP | `RdpConnection` | Segreto che descrive un accesso Desktop remoto: host, porta, dominio, account, password, host di salto. |
| Host di salto (bastione) | Rebond | `Jump` | Connessione SSH attraverso la quale passa un'altra connessione (bastione). |
| Impronta dell'host | Empreinte de l'hôte | `HostKey` | Impronta SHA-256 della chiave di un host SSH o del certificato di un server RDP. |
| Collegamento al segreto | Lien de secret | `SecretLink` | Riferimento di un segreto a un altro; non conferisce alcun diritto e può essere interrotto. |

## Postazione, nucleo e sblocco { #poste-noyau-et-deverrouillage }

| Termine | Francese | Nel codice | Definizione |
| --- | --- | --- | --- |
| Nucleo | Noyau | `Core` | Il processo `hirzla-core`, l'unico a detenere le chiavi. L'applicazione, l'estensione e la riga di comando comunicano con lui senza vederne le chiavi. |
| Dispositivo | Appareil | `Device` | Una postazione o uno smartphone registrato da un membro. |
| Chiave del dispositivo | Clé du poste | `DeviceKey` | Chiave che apre la cassaforte locale. Ogni metodo di sblocco (password, Windows Hello, Touch ID, chiave FIDO2, kit) la incapsula a modo suo. |
| Kit di recupero | Kit de recouvrement | `RecoveryKit` | Frammenti di emergenza di una cassaforte in modalità Self; un numero minimo di frammenti riapre la cassaforte e impone una nuova password principale. |
| Depositario | Dépositaire | `Trustee` | Persona che detiene un frammento di recupero. |
| Registro delle casseforti | Registre des coffres | `VaultRegistry` | Elenco locale delle casseforti di un dispositivo, senza chiavi né segreti. |
| Alias della cassaforte | Alias de coffre | `VaultAlias` | Nome locale di una cassaforte, scelto dall'utente, leggibile senza sbloccarla. |
| Cassaforte attiva | Coffre actif | `ActiveVault` | In un'applicazione, la cassaforte a cui si riferiscono i comandi della schermata corrente. |
| Smistamento | Aiguillage | `VaultRouter` | Parte del client che trova, avvia e verifica il nucleo di una cassaforte. |
| Slot del nucleo | Emplacement de noyau | `CoreSlot` | In Android, uno dei sedici processi dichiarati in anticipo, ciascuno dei quali serve al massimo una cassaforte. |
| Chiave dell'editore | Clé d'éditeur | `PublisherKey` | Chiave ibrida dell'editore; firma il manifesto dei client e i pacchetti di aggiornamento. |
| Manifesto dei client | Manifeste des clients | `ClientManifest` | Elenco firmato delle impronte degli eseguibili installati; il nucleo rifiuta un client che non vi compare. |
| Pacchetto di aggiornamento | Paquet de mise à jour | `UpdatePackage` | File firmato che contiene una nuova versione, applicato senza rete. |

## Modalità Server, condivisione e ruoli { #mode-serveur-partage-et-roles }

| Termine | Francese | Nel codice | Definizione |
| --- | --- | --- | --- |
| Membro | Membre | `Member` | Persona o macchina titolare di un ruolo. |
| Membro macchina | Membre machine | `MachineMember` | Agente (bastione Hornn, rotazione) membro di un armadietto. |
| Chiave del membro | Clé du membre | `MemberKey` | Chiave di firma che identifica un membro e certifica i suoi dispositivi. |
| Certificato del dispositivo | Certificat d'appareil | `DeviceCert` | Chiavi pubbliche di un dispositivo, firmate con la chiave del membro. |
| Dispositivo di certificazione | Appareil de certification | `CertificationDevice` | Dispositivo che detiene la chiave privata del membro; solo lui aggiunge o revoca dispositivi. |
| Registrazione del dispositivo | Enrôlement | `Enrolment` | Aggiunta di un dispositivo a un membro. |
| Revoca del dispositivo | Révocation d'appareil | `DeviceRevocation` | Rimozione definitiva di un dispositivo, firmata con la chiave del membro. |
| Avviso di revoca | Avis de révocation | `DeviceRevokedNotice` | Messaggio del server che consegna a un dispositivo revocato la sua stessa revoca. |
| Cancellazione alla revoca | Effacement à la révocation | `RevocationErase` | Rimozione, da parte del dispositivo stesso, dei suoi armadietti condivisi una volta verificata la revoca; l'armadietto personale viene conservato. |
| Nome visualizzato | Nom affiché | `DisplayName` | Nome che un membro si attribuisce, firmato e iscritto nel registro; non prova nulla. |
| Profilo del membro | Profil de membre | `MemberProfile` | Oggetto firmato con la chiave del membro, che ne contiene il nome visualizzato. |
| Assegnazione | Attribution | `Grant` | Operazione firmata che conferisce un ruolo. |
| Anzianità | Ancienneté | `Seniority` | Rango di un proprietario; solo uno più anziano può rimuoverlo. |
| Approvazione | Accord | `Approval` | Firma di un proprietario allegata a un'azione che ne richiede più di una. |
| Quorum | Quorum | `Quorum` | Numero di proprietari necessario per rimuovere un proprietario più anziano. |
| Posta delle approvazioni | Courrier des accords | `ApprovalMail` | Pacchetto sigillato, trasportato dal server, che contiene una richiesta, un'approvazione o un rifiuto. |
| Richiesta da esaminare | Demande à examiner | `ReceivedRequest` | Richiesta di approvazione ricevuta, conservata fino alla risposta. |
| Pacchetto di copertura | Paquet leurre | `Cover` | Pacchetto della stessa dimensione inviato al destinatario di una richiesta e scartato dal suo nucleo, affinché il server non possa individuarlo. Da non confondere con un'esca. |
| Quarantena | Quarantaine | `Quarantine` | Operazione sospetta, né applicata né diffusa, in attesa della decisione di un proprietario. |
| Impronta | Empreinte | `Fingerprint` | Riepilogo breve di una chiave pubblica, da confrontare attraverso un altro canale (telefono, di persona). |
| Impronta confrontata | Empreinte comparée | `verified` | L'utente ha confrontato attraverso un altro canale l'impronta della chiave attuale di un membro. |
| Registro di trasparenza | Registre de transparence | `KeyLog` | Registro pubblico e verificabile delle chiavi pubbliche, in sola aggiunta; ogni postazione lo controlla prima di condividere. |
| Sigillo | Sceau | `Seal` | Ciò che protegge la chiave radice del server: un quorum di quote consegnate a dei depositari. |
| Esca | Leurre | `Decoy` | Credenziale fittizia destinata a segnalare un furto. Prevista, non ancora implementata. |
| Autorizzazione di sessione | Autorisation de session | `SessionGrant` | Autorizzazione firmata dal bastione Hornn, monouso, prima che un agente dissigilli un segreto. |
| Tipo di account | Type de compte | `AccountKind` | Interno, fornitore esterno o macchina; firmato da un proprietario dell'organizzazione. |
| Armadietto dei criteri | Casier de politique | `PolicyLocker` | Armadietto senza segreti che contiene i tipi di account e il criterio dell'organizzazione. |
| Criterio dell'organizzazione | Politique d'organisation | `OrgPolicy` | Regole imposte alle casseforti collegate, per tipo di account. |
| Scadenza | Échéance | `NotAfter` | Data dopo la quale un account fornitore esterno o macchina non apre più sessioni né la propria cassaforte. |
| Imposto dall'organizzazione | Imposé par l'organisation | `PolicyEnforced` | Impostazione riportata alla regola del criterio, oppure azione rifiutata da esso. |
| Dispositivo di approvazione | Appareil d'approbation | `ApproverDevice` | Dispositivo di un membro che dà la propria approvazione prima di un dissigillo. Specificato, non ancora implementato. |
| Elenco di approvazione | Liste d'approbation | `ApproverSet` | Dispositivi di approvazione di un membro, ordinati e firmati. Specificato, non ancora implementato. |

## Termini tecnici { #termes-techniques }

| Termine | Francese | Nel codice | Definizione |
| --- | --- | --- | --- |
| Operazione | Opération | `Operation` | Una modifica cifrata e firmata; l'unità della sincronizzazione. |
| Testa | Tête | `Head` | Operazione o versione che non si trova nel passato di nessun'altra. |
| Epoca | Époque | `Epoch` | Una chiave di armadietto, identificata dall'operazione che l'ha creata; cambia quando un membro o un dispositivo viene rimosso. |
| Biforcazione | Bifurcation | `Fork` | Due operazioni di uno stesso dispositivo con lo stesso rango: un segnale di anomalia. |
| Risigillatura | Rescellement | `Reseal` | Nuova versione identica di un segreto, sigillata con l'epoca corrente. |
| Compattazione | Compaction | `Compaction` | Eliminazione delle versioni inutili di un registro. |
| Residuo | Souche | `Stub` | Ciò che resta di un'operazione eliminata. |
| File di scambio | Fichier d'échange | `ExchangeFile` | File sigillato che trasporta operazioni in modalità Self. |
| Chiave di armadietto | Clé de casier | `LockerKey` | Chiave simmetrica di un armadietto. |
| Chiave dei dati | Clé de donnée | `DataKey` | Chiave di una versione di un segreto. |
| Busta | Enveloppe | `KeyEnvelope` | Chiave di armadietto cifrata per un dispositivo di un membro. |
| Scatola sigillata | Boîte scellée | `SealedBox` | Dato cifrato con una chiave dei dati nuova, a sua volta incapsulata. |
| Identificativo di blocco | Identifiant de bloc | `BlockId` | Identificativo opaco di un contenuto sigillato, legato ai dati associati della cifratura. |
| Suite | Suite | `SuiteId` | Identificativo di un insieme di algoritmi (la suite V1 è ibrida). |

## Altri termini usati in questo sito { #autres-termes-employes-sur-ce-site }

| Termine | Francese | Definizione |
| --- | --- | --- |
| Modalità Self | Mode Self | Hirzla da solo su una postazione, senza server né account. |
| Modalità Server | Mode Serveur | Hirzla collegato a un server `hirzlad` che sincronizza gli armadietti condivisi e gestisce i diritti, senza poter leggere alcun segreto. |
| `hirzlad` | `hirzlad` | Il server di Hirzla, da installare sulla vostra infrastruttura. |
| Host nativo | Hôte natif | Il programma `hirzla-native-host`, che collega l'estensione del browser al nucleo della postazione. |
| Cassaforte legata alla postazione | Coffre lié au poste | Cassaforte che la sola password principale non apre più: serve anche il chip della postazione (macOS, dalla riga di comando). |
| Ibrido | Hybride | Combinazione di un algoritmo classico e di un algoritmo post-quantistico; bisogna romperli entrambi. Vedere [Perché il post-quantistico](../guides/post-quantique.md). |
| ML-KEM-1024, ML-DSA-87 | ML-KEM-1024, ML-DSA-87 | Algoritmi post-quantistici standardizzati dal NIST (FIPS 203 e 204), per lo scambio di chiavi e la firma. |
| Argon2id | Argon2id | Funzione di derivazione lenta e onerosa in termini di memoria, applicata alla password principale. |
