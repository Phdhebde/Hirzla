---
title: Domande frequenti
description: "Domande frequenti su Hirzla, gestore di password open source: prezzo, licenza, uso offline, KeePass, passkey, TOTP, server, certificazione."
---

# Domande frequenti

Risposte brevi alle domande più comuni su Hirzla, versione 2.3.0. Ogni risposta rimanda alla pagina
che tratta l'argomento in dettaglio.

## Informazioni generali { #generalites }

### Che cos'è Hirzla? { #quest-ce-que-hirzla }

Hirzla è una cassaforte per password libera e gratuita per Windows, macOS e Linux. Cifra sulla
vostra postazione password, note, chiavi SSH, codici TOTP e passkey, con una crittografia ibrida
classica e post-quantistica. Funziona da sola su una postazione (modalità Self), oppure collegata a
un server `hirzlad` ospitato da voi e che non può leggere alcun segreto (modalità Server).
Vedere [Presentazione](../decouvrir/index.md).

### Hirzla è gratuito? { #hirzla-est-il-gratuit }

Sì. Hirzla è gratuito, senza abbonamento, senza account e senza versione a pagamento, sia per i
privati sia per le aziende e le pubbliche amministrazioni. Da dicembre 2026 non esiste più
un'offerta di licenza commerciale.

### Hirzla è open source? { #hirzla-est-il-open-source }

Sì. Tutto il codice (applicazione, nucleo, riga di comando, estensione, server) è pubblicato su
[GitHub](https://github.com/Phdhebde/Hirzla) con licenza AGPL-3.0-or-later, insieme alle
specifiche del formato della cassaforte e del protocollo di sincronizzazione. Vedere
[Licenza](licence.md).

### Su quali sistemi funziona Hirzla? { #sur-quels-systemes-hirzla-fonctionne-t-il }

Windows 10 e 11 x64, macOS 11 e successivi su chip Apple (non sui Mac Intel) e Linux x86-64 con i
pacchetti deb e rpm, oppure un archivio per la riga di comando. L'estensione funziona con Firefox
128 e successivi e con i browser Chromium 121 e successivi (Chrome, Edge, Brave). Il server
`hirzlad` funziona su Linux x86-64. Vedere
[Sistemi supportati](../decouvrir/plateformes.md).

### Esiste un'app per smartphone? { #existe-t-il-une-application-pour-telephone }

Non nelle versioni pubblicate. Nel repository esistono app Android e iOS in fase di sviluppo: non
sono né sull'App Store né su Google Play e si installano solo con una procedura per sviluppatori.
Vedere [Hirzla su uno smartphone](../installer/telephones.md).

### Hirzla ha bisogno di Internet? { #hirzla-a-t-il-besoin-dinternet }

No. Hirzla si installa e si usa senza rete; non invia alcuna telemetria. In modalità Server, il
nucleo si connette unicamente al server a cui l'avete collegato. L'applicazione desktop può
cercare le nuove versioni, ma questa funzione è disattivata per impostazione predefinita: nulla
esce dalla postazione finché voi, o la vostra organizzazione, non la attivate
([Aggiornare Hirzla](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree)).
Vedere [Distribuire in una rete isolata](../guides/reseau-isole.md).

### Bisogna creare un account? { #faut-il-creer-un-compte }

No. In modalità Self non ci sono né account né server: la vostra cassaforte è un file sulla
vostra postazione. In modalità Server, l'amministratore della vostra organizzazione crea il vostro
account sul proprio server, a partire dalla vostra chiave pubblica.

## Utilizzo { #utilisation }

### Come importo le mie password da KeePass? { #comment-importer-mes-mots-de-passe-depuis-keepass }

Nell'applicazione, aprite **Impostazioni** › Données ›
**Importa da KeePass (KDBX)…** e scegliete il vostro database.
Sono accettati i database KDBX 3.1 e 4, con password, file chiave o entrambi; i gruppi diventano
cartelle e gli allegati vengono conservati. Vedere
[Passare da KeePass a Hirzla](../guides/quitter-keepass.md).

### Come importo da Chrome, Firefox, Bitwarden o 1Password? { #comment-importer-depuis-chrome-firefox-bitwarden-ou-1password }

Esportate le vostre credenziali in formato CSV, poi usate **Impostazioni** › Données ›
**Importa un file CSV…**. Hirzla riconosce le colonne dalla loro
intestazione (titolo, nome utente, password, indirizzo, note, gruppo). I codici TOTP di un file
CSV non vengono importati. Eliminate poi il file CSV: contiene le vostre password in chiaro. Vedere
[Importare da CSV](../guides/migrer-csv.md).

### Hirzla compila le password nel browser? { #hirzla-remplit-il-les-mots-de-passe-dans-le-navigateur }

Sì, con l'estensione, su vostro clic e solo su un sito in https il cui indirizzo corrisponde
esattamente a quello salvato con il segreto. Non compila mai automaticamente, né in un riquadro
incorporato nella pagina. L'estensione si installa a mano, perché non è pubblicata in nessuno
store. Vedere [Compilare e salvare nel browser](../utiliser/navigateur.md).

### Hirzla gestisce i codici di autenticazione a due fattori (TOTP)? { #hirzla-gere-t-il-les-codes-de-double-authentification-totp }

Sì, dalla versione 1.1.0. Il nucleo calcola i codici TOTP, da soli o associati a una password, a
partire da un link `otpauth://` o da una chiave. L'estensione non compila ancora i codici nelle
pagine. Vedere [Codici TOTP](../utiliser/totp.md).

### Hirzla gestisce le passkey? { #hirzla-gere-t-il-les-cles-dacces-passkeys }

Sì, dalla versione 1.2.0, tramite l'estensione del browser. La funzione è disattivata per
impostazione predefinita: la attivate nell'estensione. Una passkey conservata nella cassaforte è
meno protetta di una chiave di sicurezza hardware, cosa che Hirzla ricorda al momento della sua
creazione. Vedere [Passkey](../utiliser/cles-d-acces.md).

### Posso aprire la mia cassaforte con Windows Hello, Touch ID o una chiave FIDO2? { #puis-je-ouvrir-mon-coffre-avec-windows-hello-touch-id-ou-une-cle-fido2 }

Sì, dalla versione 1.1.0, in **Impostazioni** › Sécurité › Déverrouillage. Una chiave FIDO2 deve
supportare l'estensione `hmac-secret`. Windows Hello e Touch ID sono disattivati per impostazione
predefinita, perché si basano su algoritmi classici: li autorizzate dopo un avviso. La password
principale resta sempre valida. Vedere [Bloccare e sbloccare](../utiliser/deverrouillage.md).

### Che cosa succede se dimentico la password principale? { #que-se-passe-t-il-si-joublie-mon-mot-de-passe-maitre }

Nessuno può reimpostarla: non è memorizzata da nessuna parte. L'unica soluzione è il kit di
recupero, un insieme di frammenti di emergenza di cui un numero minimo riapre la cassaforte e impone
una nuova password. Senza kit, la cassaforte è persa. Createlo subito, al momento della creazione
della cassaforte. Vedere [Kit di recupero](../utiliser/recouvrement.md).

### Come scelgo una buona password principale? { #comment-choisir-un-bon-mot-de-passe-maitre }

Usate una passphrase di almeno sei parole estratte a caso, per esempio con la modalità
**Passphrase** del generatore di Hirzla, e non riutilizzatela da nessuna
parte. L'applicazione richiede almeno 12 caratteri. Vedere
[Scegliere una password principale](../guides/mot-de-passe-maitre.md).

### Le mie password sono sincronizzate tra i miei dispositivi? { #mes-mots-de-passe-sont-ils-synchronises-entre-mes-appareils }

Solo gli armadietti condivisi, in modalità Server. L'armadietto personale di ogni dispositivo non è
mai sincronizzato: per ritrovare dei segreti su un'altra postazione, riponeteli in un armadietto
condiviso, oppure trasferite un'esportazione cifrata dell'armadietto. In modalità Self non c'è
sincronizzazione. Vedere [Modalità Self e modalità Server](../decouvrir/modes.md).

### Posso avere più casseforti? { #puis-je-avoir-plusieurs-coffres }

Sì, dalla versione 2.1.0: fino a 16 casseforti per dispositivo, ognuna con la propria password, il
proprio server e le proprie regole. L'applicazione le mostra in schede; creare, rinominare o
rimuovere una cassaforte si fa ancora dalla riga di comando. Vedere
[Più casseforti](../utiliser/plusieurs-coffres.md).

### Come faccio il backup della mia cassaforte? { #comment-sauvegarder-mon-coffre }

La cassaforte è un file cifrato (`coffre.hirzla`): copiatelo regolarmente su un supporto sicuro,
preferibilmente dopo aver chiuso Hirzla. Una copia si apre solo con la vostra password principale,
una chiave FIDO2 registrata o il kit di recupero; quella di una cassaforte legata alla postazione
si apre solo su quella postazione, o con il kit. Per consegnare dei segreti a qualcuno, usate
l'esportazione cifrata di un armadietto. Vedere
[Kit di recupero e password principale](../utiliser/recouvrement.md).

## Sicurezza { #securite }

### Che cosa significa «post-quantistico» per un gestore di password? { #que-signifie-post-quantique-pour-un-gestionnaire-de-mots-de-passe }

Significa che la cifratura deve resistere anche a un futuro computer quantistico, che romperebbe
RSA e le curve ellittiche. Un attaccante può registrare oggi dei dati cifrati per decifrarli più
tardi. Hirzla combina un algoritmo classico e un algoritmo standardizzato dal NIST: ML-KEM-1024 e
ML-DSA-87, con P-384. Vedere [Perché il post-quantistico](../guides/post-quantique.md).

### In Hirzla è tutto post-quantistico? { #tout-est-il-post-quantique-dans-hirzla }

No. Windows Hello, Touch ID, le passkey e i codici TOTP usano algoritmi classici imposti da terze
parti, e il canale TLS verso il server usa X25519 con ML-KEM-768. I vostri segreti, invece, sono
cifrati end-to-end in modalità ibrida con ML-KEM-1024 per la condivisione, e con AES-256 a riposo.
Vedere [Crittografia post-quantistica](../securite/cryptographie.md).

### Il server può leggere le mie password? { #le-serveur-peut-il-lire-mes-mots-de-passe }

No. `hirzlad` riceve solo operazioni cifrate e firmate sulle postazioni; non detiene alcuna chiave
di armadietto. Vede invece dei metadati: identificativi degli armadietti e dei membri, dimensioni,
orari di connessione. Vedere
[Server cieco e trasparenza delle chiavi](../securite/serveur-aveugle.md).

### Da che cosa protegge Hirzla, e da che cosa no? { #que-protege-hirzla-et-que-ne-protege-t-il-pas }

Protegge i vostri segreti dal furto del file della cassaforte, da un server compromesso, dalla
rete e da un sito di phishing. Non protegge una postazione già compromessa: un malware attivo
mentre la cassaforte è aperta legge ciò che leggete voi. Su un SSD, l'eliminazione non garantisce
la cancellazione fisica. Vedere [Modello di minaccia e limiti](../securite/modele-de-menace.md).

### Hirzla è stato sottoposto ad audit? { #hirzla-a-t-il-ete-audite }

Non da una terza parte indipendente. Il progetto ha condotto revisioni di sicurezza interne,
pubblicate nel repository, verifica le sue primitive con i vettori ufficiali del NIST e fa
fuzzing. Non si tratta di un audit esterno. Vedere
[Test, revisione e valutazione](../securite/evaluation.md).

### Come verifico che un file scaricato sia autentico? { #comment-verifier-quun-fichier-telecharge-est-authentique }

Confrontate la sua impronta con il file `SHA256SUMS` della versione (`sha256sum -c`) e verificatene
la provenienza con `gh attestation verify`. Il manifesto dei client, firmato con la chiave
dell'editore ibrida, si verifica con lo strumento `hirzla-signer`. Vedere
[Verificare un download](../securite/verifier.md).

### Perché Windows o macOS mostrano un avviso durante l'installazione? { #pourquoi-windows-ou-macos-affichent-ils-un-avertissement-a-linstallation }

I programmi di installazione non sono firmati con un certificato Authenticode né da Apple: per
questo Windows SmartScreen e macOS Gatekeeper mostrano un avviso. L'autenticità si basa sulla
chiave dell'editore di Hirzla, che il nucleo verifica a ogni avvio. Vedere
[Risoluzione dei problemi](depannage.md).

### Come segnalo una vulnerabilità di sicurezza? { #comment-signaler-une-faille-de-securite }

Non aprite un ticket pubblico. Usate la
[segnalazione privata di GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new),
oppure scrivete a contact@hirzla.fr indicando «Sécurité» nell'oggetto. La conferma di ricezione
arriva entro 3 giorni lavorativi. Vedere [Segnalare una vulnerabilità](../securite/signaler.md).

## Team e amministratori { #equipes-et-administrateurs }

### Come si condividono le password in un team? { #comment-partager-des-mots-de-passe-en-equipe }

Con la modalità Server: installate `hirzlad` sulla vostra infrastruttura, ogni membro vi collega
la propria cassaforte, poi un proprietario crea degli armadietti condivisi e assegna dei ruoli
(proprietario, gestore, editor, lettore, utente senza divulgazione, auditor). Vedere
[Armadietti condivisi e ruoli](../equipe/casiers-partages.md).

### Hirzla può essere self-hosted? { #hirzla-peut-il-etre-auto-heberge }

Sì, è l'unica modalità server: non esiste un servizio online Hirzla. `hirzlad` è un archivio Linux
x86-64, senza dipendenze di rete, che si avvia sigillato e attende un quorum di quote consegnate a
dei depositari. Vedere [Panoramica dell'amministrazione](../administrer/index.md).

### Che cosa succede se un collaboratore se ne va o perde il computer? { #que-se-passe-t-il-si-un-collaborateur-part-ou-perd-son-ordinateur }

Rimuovete il membro dai suoi armadietti: la chiave dell'armadietto viene rinnovata e le nuove
versioni gli diventano illeggibili. Un dispositivo perso si revoca da un altro dispositivo dello
stesso membro; il dispositivo revocato cancella i suoi armadietti condivisi quando si riconnette.
Ciò che una persona ha già letto resta leggibile per lei: cambiate i segreti interessati. Vedere
[I vostri dispositivi](../equipe/appareils.md).

### Il registro di audit può confluire nel nostro SIEM? { #le-journal-daudit-peut-il-aller-dans-notre-siem }

Il registro di `hirzlad` è concatenato, firmato e verificabile offline con `hirzla-audit-verify`,
che lo esporta in JSON, CEF o syslog sul proprio standard output. `hirzlad` non invia direttamente
il registro a un SIEM: l'inoltro va fatto con i vostri strumenti. Vedere
[Registro di audit e SIEM](../administrer/audit.md).

### Il server è ridondante? { #le-serveur-est-il-redondant }

No, non ancora: `hirzlad` funziona su un solo nodo. La replica su tre nodi è stata decisa ma non è
ancora implementata. Un guasto del server non blocca nessuno: ogni postazione conserva i propri
armadietti e resta utilizzabile, poi si sincronizza al ritorno del server. Vedere
[Backup e ripristino](../administrer/sauvegarde.md).

## Licenza e progetto { #licence-et-projet }

### Posso usare Hirzla nella mia azienda? { #puis-je-utiliser-hirzla-dans-mon-entreprise }

Sì, gratuitamente e senza formalità, purché non modifichiate il software. Se modificate `hirzlad`
e degli utenti lo usano attraverso la rete, l'AGPL vi chiede di offrire loro il codice sorgente
della vostra versione. Vedere [Licenza](licence.md).

### Hirzla è certificato dall'ANSSI? { #hirzla-est-il-certifie-par-lanssi }

No. Hirzla è progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
cybersicurezza), ma a oggi non è né certificato né qualificato. È in preparazione un fascicolo di
valutazione CSPN; la valutazione è rinviata. Vedere
[Il progetto](projet.md#evaluation-et-certification).

### Che differenza c'è con KeePass o Bitwarden? { #quelle-difference-avec-keepass-ou-bitwarden }

Come KeePass, Hirzla conserva una cassaforte cifrata locale, senza account. Come Bitwarden,
consente la condivisione cifrata end-to-end in un team; Hirzla esiste solo in self-hosting, senza
servizio online. Se ne
distingue per la cifratura ibrida post-quantistica, per il nucleo isolato che è l'unico a
detenere le chiavi e per il registro di trasparenza delle chiavi. Per contro, non ha ancora
un'app mobile pubblicata.

### Come si contribuisce o si contatta il progetto? { #comment-contribuer-ou-contacter-le-projet }

Il codice è aperto ai contributi su GitHub, a determinate condizioni (DCO e accordo di
contribuzione). Per qualsiasi altra domanda: contact@hirzla.fr. Vedere
[Contribuire](../contribuer/index.md) e [Il progetto](projet.md).
