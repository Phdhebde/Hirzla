---
title: Segreti, TOTP e generatore da riga di comando
description: "Gestire le password con la CLI hirzla: leggere, creare, generare, codici TOTP, connessioni SSH e RDP, cartelle, importazione KeePass, esportazione cifrata."
---

# Segreti, TOTP, connessioni, generatore, cartelle e importazione

Questa pagina descrive i comandi `hirzla` che leggono e scrivono i segreti della cassaforte:
password, codici TOTP, connessioni SSH e RDP, chiavi SSH, generatore, cartelle, importazione
KeePass ed esportazione cifrata di un armadietto. La cassaforte deve essere sbloccata
(`hirzla unlock`), tranne per `gen` che avvia il nucleo da solo. Per gli appunti e l'uso negli
script, vedere [Primi passi](index.md).

## Indicare un segreto { #designer-un-secret }

| Forma | Significato |
| --- | --- |
| `NOM` | Titolo esatto del segreto, senza distinzione tra maiuscole e minuscole, tra i segreti attivi (cestino escluso). Se più segreti hanno questo titolo, la CLI li elenca sullo standard error e chiede di precisare con `--id`. |
| `--id ID` | Inizio dell'identificativo mostrato da `ls` (almeno 4 cifre esadecimali). Cestino incluso. |

Campi (`--champ`): `titre`, `identifiant`, `mot-de-passe`, `notes` (anche `title`,
`username`, `password`, `note`).

`CASIER` (opzione `--casier`): nome di un armadietto (`Personnel` per il Suo armadietto
personale) o inizio del suo identificativo, almeno 4 cifre esadecimali.

## Leggere e scrivere segreti { #lire-et-ecrire-des-secrets }

### `ls` { #ls }

Elenca i segreti, senza il loro valore.

```text
hirzla ls [RECHERCHE] [--corbeille] [--casier CASIER]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `RECHERCHE` | testo | nessuna | Mantiene solo i segreti corrispondenti. |
| `--corbeille` | nessuno | assente | Include i segreti nel cestino. |
| `--casier` | armadietto | tutti | Elenca solo questo armadietto (nome o inizio dell'identificativo). Dalla 2.6.0. |

Ogni riga riporta l'identificativo (8 cifre esadecimali), il tipo, il titolo e il nome utente.

```sh
hirzla ls messagerie
```

### `get` { #get }

Restituisce un valore: sullo standard output se non è un terminale, altrimenti negli appunti,
cancellati dopo il tempo impostato.

```text
hirzla get NOM | --id ID [--champ CHAMP] [--stdout]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--champ` | campo | `mot-de-passe` (`notes` per una nota) | Campo da restituire. |
| `--id` | identificativo | nessuno | Indica il segreto tramite il suo identificativo invece del titolo. |
| `--stdout` | nessuno | assente | Scrive il valore sullo standard output anche in un terminale. |

```sh
hirzla get Messagerie --champ identifiant
```

### `set` { #set }

Crea il segreto NOM, oppure modifica il segreto attivo con lo stesso titolo. Il valore viene
richiesto due volte al terminale, oppure letto dalla prima riga dello standard input.

```text
hirzla set NOM [--identifiant U] [--url URL]… [--tag T]… [--note] [--generer [LONGUEUR]]
               [--casier CASIER] [--retirer-url URL]… [--retirer-tag T]…
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--identifiant` | testo | nessuno | Nome utente. |
| `--url` | indirizzo, ripetibile | nessuno | Aggiunge un indirizzo. |
| `--tag` | testo, ripetibile | nessuna | Aggiunge un'etichetta. |
| `--note` | nessuno | assente | Crea una nota sicura. Fuori da un terminale, viene letto l'intero standard input (al massimo 1 MiB). |
| `--generer` | lunghezza facoltativa | 24 | Genera il valore invece di richiederlo, con tutte le famiglie di caratteri. Non usa le modalità né i profili di `gen`. |
| `--casier` | armadietto | armadietto personale | Armadietto in cui creare il segreto. Limita anche a questo armadietto la ricerca di un segreto esistente. |
| `--retirer-url` | indirizzo, ripetibile | nessuno | Segreto esistente: rimuove un indirizzo. Dalla 1.2.0. |
| `--retirer-tag` | testo, ripetibile | nessuna | Segreto esistente: rimuove un'etichetta. Dalla 1.2.0. |

Su un segreto esistente, se fornisce solo indirizzi o etichette (senza `--identifiant` né
`--generer`), il valore non viene richiesto di nuovo.

Risposta: «Segreto creato.», «Segreto modificato.» o
«Niente da modificare.»

```sh
hirzla set Messagerie --identifiant moi@exemple.fr --url https://mail.exemple.fr --generer 32
```

Per un valore generato con una modalità o un profilo, passi per `gen`:

```sh
hirzla gen --mode phrase 7 | hirzla set "Wi-Fi bureau"
```

### `rm` { #rm }

Sposta un segreto nel cestino, oppure lo elimina definitivamente.

```text
hirzla rm NOM | --id ID [--purger]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--purger` | nessuno | assente | Eliminazione definitiva, senza passare dal cestino. |
| `--id` | identificativo | nessuno | Indica il segreto tramite il suo identificativo. |

```sh
hirzla rm "Ancien compte"
```

### `restore` { #restore }

Recupera un segreto dal cestino, oppure ripristina una versione precedente (che diventa una nuova
versione).

```text
hirzla restore NOM | --id ID [--version N]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--version` | numero, a partire da 1 | nessuna | Ripristina la versione N mostrata da `history`. |
| `--id` | identificativo | nessuno | Indica il segreto tramite il suo identificativo (utile per un segreto nel cestino). |

```sh
hirzla restore --id 3f9a
```

### `history` { #history }

Mostra le versioni di un segreto, dalla più recente: numero, data (UTC), titolo, stato e campi
modificati. Con `--version` e `--champ`, restituisce un campo di una versione, come `get`.

```text
hirzla history NOM | --id ID [--version N --champ CHAMP] [--stdout]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--version` | numero | nessuna | Versione da leggere. Va con `--champ`. |
| `--champ` | campo | nessuno | Campo da restituire. Va con `--version`. |
| `--stdout` | nessuno | assente | Scrive il valore sullo standard output anche in un terminale. |

```sh
hirzla history Messagerie --version 2 --champ mot-de-passe --stdout
```

## Generatore { #generateur }

### `gen` { #gen }

Genera una password e la restituisce come `get`. L'entropia viene scritta sullo standard error:
«Entropie : X bits (Y face à une recherche quantique).» (*Entropia: X bit (Y contro una ricerca
quantistica).*) `gen` avvia il nucleo se necessario e non registra nulla nella cassaforte. Vedere
anche [Generatore](../utiliser/generateur.md).

```text
hirzla gen [TAILLE] [--mode MODE] [options du mode] [--stdout]
hirzla gen --profil PROFIL [--stdout]
```

| Modalità (`--mode`) | TAILLE (predefinito; limiti) | Opzioni ammesse |
| --- | --- | --- |
| `caracteres` (predefinita) | caratteri (24; da 8 a 256) | `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles`, `--min`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition`, `--lettre-en-tete` |
| `phrase` | parole (6; da 3 a 32) | `--separateur`, `--majuscule`, `--chiffres` |
| `prononcable` | sillabe (9; da 4 a 128) | `--majuscule`, `--chiffres`, `--sans-ambigus` |
| `pin` | cifre (6; da 4 a 12) | `--sans-repetition`, `--sans-suite` |
| `modele` (implicita con `--modele`) | senza TAILLE | `--modele`, `--symboles`, `--exclure`, `--sans-ambigus`, `--memes-touches`, `--sans-repetition` |

Un'opzione che non si applica alla modalità scelta viene rifiutata.

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--sans-minuscules`, `--sans-majuscules`, `--sans-chiffres`, `--sans-symboles` | nessuno | tutte le famiglie | Rimuove una famiglia di caratteri. |
| `--min` | `MIN,MAJ,CHIFFRES,SYMBOLES` | 1 per famiglia scelta | Numero minimo per ciascuna famiglia (al massimo 9 ciascuna). |
| `--symboles` | elenco | `!#$%&()*+,-./:;<=>?@[]^_{\|}~` | Simboli ammessi. |
| `--exclure` | elenco | nessuno | Caratteri da non estrarre mai. |
| `--sans-ambigus` | nessuno | assente | Esclude `0 O o 1 l I`. |
| `--memes-touches` | nessuno | assente | Solo le lettere digitate con gli stessi tasti in AZERTY e in QWERTY (cifre e simboli esclusi). |
| `--sans-repetition` | nessuno | assente | Mai due volte lo stesso carattere di seguito. |
| `--lettre-en-tete` | nessuno | assente | Inizia con una lettera. |
| `--sans-suite` | nessuno | assente | Modalità `pin`: niente tre cifre consecutive in ordine crescente o decrescente (`123`, `987`). |
| `--separateur` | un carattere ASCII, né lettera né cifra | `-` | Modalità `phrase`: separatore delle parole. |
| `--majuscule` | nessuno | assente | Modalità `phrase`: maiuscola all'inizio di ogni parola. Modalità `prononcable`: prima lettera maiuscola. |
| `--chiffres` | da 0 a 4 | 0 | Modalità `phrase`: un numero di N cifre inserito tra le parole. Modalità `prononcable`: un blocco finale di N cifre. |
| `--modele` | modello | nessuno | `a` minuscola, `A` maiuscola, `9` cifra, `#` simbolo, `*` qualsiasi carattere; `\x` per una `x` letterale; punteggiatura e spazi vengono ricopiati, qualsiasi altra lettera o cifra viene rifiutata. Al massimo 256 byte. |
| `--profil` | profilo | nessuno | Impostazioni predefinite (vedere sotto). Esclude TAILLE, `--mode` e qualsiasi altra opzione tranne `--stdout`. |
| `--stdout` | nessuno | assente | Scrive il valore sullo standard output anche in un terminale. |

Profili, tutti in modalità caratteri:

| Profilo | Impostazioni | Entropia prevista |
| --- | --- | --- |
| `defaut` | 24 caratteri, 2 per famiglia, simboli `!#$%&*+-=?@^_`, senza ambigui, senza ripetizioni, lettera iniziale | 128 bit |
| `longue-duree` | 40 caratteri, 1 per famiglia | 256 bit |
| `site-capricieux` | 16 caratteri, 1 per famiglia, simboli `-_!`, senza ripetizioni, lettera iniziale | 80 bit |
| `wifi` | 20 caratteri, senza simboli, senza ambigui | 80 bit |
| `compte-de-service` | 32 caratteri, 1 per famiglia, simboli `-_.+=^~`, senza ripetizioni | 128 bit |

```sh
hirzla gen --mode phrase 6 --separateur . --majuscule
hirzla gen --profil longue-duree --stdout
hirzla gen --modele 'Aaaa-9999-####'
```

Impostazioni impossibili (fuori dai limiti o contraddittorie) vengono rifiutate: «réglages
refusés : hors bornes, contradictoires…» (*impostazioni rifiutate: fuori dai limiti,
contraddittorie…*).

## Codici TOTP (autenticazione a due fattori) { #codes-totp-double-authentification }

### `totp` { #totp }

Dalla 1.1.0. Restituisce, aggiunge, rimuove o crea un codice TOTP. Una sola azione per comando.
Vedere anche [Codici TOTP](../utiliser/totp.md).

```text
hirzla totp NOM | --id ID [--suivant] [--stdout]
hirzla totp NOM | --id ID --definir
hirzla totp NOM | --id ID --retirer
hirzla totp NOM --creer [--identifiant U] [--casier CASIER] [--tag T]…
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| (nessuna azione) | | | Restituisce il codice attuale, come `get`. La validità residua viene mostrata sullo standard error. |
| `--suivant` | nessuno | assente | Restituisce il codice del periodo successivo. |
| `--stdout` | nessuno | assente | Scrive il codice sullo standard output anche in un terminale. |
| `--definir` | nessuno | assente | Aggiunge o sostituisce il TOTP di una password o di un codice TOTP. L'URI `otpauth://` o il segreto base32 viene richiesto senza eco. |
| `--retirer` | nessuno | assente | Rimuove il TOTP da un segreto. |
| `--creer` | nessuno | assente | Crea un segreto di tipo codice TOTP chiamato NOM (niente `--id`). L'URI o il segreto viene richiesto senza eco. |
| `--identifiant`, `--casier`, `--tag` | vedere `set` | | Solo con `--creer`. |

Vengono rifiutati: gli URI HOTP, i codici Steam, un segreto troppo corto, e i codici al di fuori
di 6-8 cifre o con un periodo al di fuori di 15-300 secondi.

```sh
hirzla totp Messagerie --definir
hirzla totp Messagerie
```

## Connessioni SSH e RDP { #connexions-ssh-et-rdp }

Una connessione conserva l'host, la porta, il nome utente, l'eventuale password, la chiave SSH,
gli host di salto e l'impronta attesa dell'host. La CLI non avvia la connessione: `connexion voir`
mostra il comando `ssh` da usare. Vedere [SSH e RDP](../utiliser/connexions.md).

### `connexion ssh` e `connexion rdp` { #connexion-ssh-et-connexion-rdp }

```text
hirzla connexion ssh NOM --hote H [--port P] [--identifiant U] [--cle CLÉ] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
hirzla connexion rdp NOM --hote H [--port P] [--identifiant U] [--domaine D] [--rebond REBOND]
                     [--empreinte E] [--mot-de-passe] [--casier CASIER] [--tag T]…
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--hote` | nome o indirizzo | obbligatorio | Host di destinazione. |
| `--port` | da 1 a 65535 | 22 (SSH), 3389 (RDP) | Porta. |
| `--identifiant` | testo | nessuno | Account sull'host. |
| `--cle` | titolo | nessuna | Solo SSH: titolo di una chiave SSH della cassaforte (vedere `cle-ssh ajouter`). |
| `--domaine` | testo | nessuno | Solo RDP: dominio Windows. |
| `--rebond` | titolo | nessuno | Titolo di una connessione SSH della cassaforte che funge da host di salto (bastione). |
| `--empreinte` | testo | nessuna | Impronta attesa della chiave dell'host. |
| `--mot-de-passe` | nessuno | assente | Chiede la password due volte e la conserva. |
| `--casier` | armadietto | armadietto personale | Armadietto della connessione. |
| `--tag` | testo, ripetibile | nessuna | Etichetta. |

Risposta: «Connessione creata (id).»

```sh
hirzla connexion ssh "Bastion" --hote bastion.exemple.fr --identifiant admin --cle "Clé admin"
hirzla connexion ssh "Base interne" --hote 10.0.4.12 --rebond "Bastion" --identifiant postgres
```

### `connexion voir` { #connexion-voir }

Mostra la scheda di una connessione, senza password né note: tipo, titolo, host e porta, dominio,
nome utente, presenza di una password, chiave SSH e relativa chiave pubblica, catena di host di salto
(al massimo 8), impronta, etichette e, per SSH, la riga
`Commande : ssh [-p P] [-J …] identifiant@hôte`.

```text
hirzla connexion voir NOM | --id ID
```

```sh
hirzla connexion voir "Base interne"
```

### `connexion modifier` { #connexion-modifier }

```text
hirzla connexion modifier NOM | --id ID [options de création] [--titre T] [--effacer CHAMP]…
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| opzioni di creazione | vedere sopra | | Tutte tranne `--casier` e `--tag`. |
| `--titre` | testo | nessuno | Nuovo titolo. |
| `--effacer` | campo, ripetibile | nessuno | Svuota un campo: `port`, `identifiant`, `domaine`, `mot-de-passe`, `cle`, `rebond`, `empreinte`, `notes`. |

Risposta: «Connessione modificata.»

```sh
hirzla connexion modifier "Bastion" --port 2222 --effacer empreinte
```

### `cle-ssh ajouter` { #cle-ssh-ajouter }

Conserva una chiave SSH privata esistente, in formato OpenSSH. Il file originale non viene
modificato.

```text
hirzla cle-ssh ajouter NOM FICHIER [--publique FICHIER] [--identifiant U] [--phrase]
                       [--casier CASIER] [--tag T]…
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--publique` | file | `FICHIER.pub` se esiste | Chiave pubblica associata. |
| `--identifiant` | testo | nessuno | Nome utente associato. |
| `--phrase` | nessuno | assente | Chiede la passphrase della chiave e la conserva. |
| `--casier` | armadietto | armadietto personale | Armadietto della chiave. |
| `--tag` | testo, ripetibile | nessuna | Etichetta. |

```sh
hirzla cle-ssh ajouter "Clé admin" ~/.ssh/id_ed25519 --phrase
```

## Profili { #profils }

Un profilo conserva i recapiti di una persona. Veda [Profili](../utiliser/secrets.md#profils).

```text
hirzla profil ajouter NOM [--civilite T] [--prenom T] [--autres-prenoms T] [--nom T]
                      [--naissance AAAA-MM-JJ] [--societe T] [--mail M] [--telephone N]
                      [--adresse LIGNE]… [--code-postal C] [--ville V] [--region R] [--pays CODE]
                      [--casier CASIER] [--tag T]…
hirzla profil voir NOM | --id ID
hirzla profil modifier NOM | --id ID [opzioni di creazione] [--titre T] [--effacer CHAMP]…
```

Un indirizzo su più righe ripete `--adresse`. `--pays` attende un codice di due lettere. `modifier`
accetta le opzioni di creazione tranne `--casier` e `--tag`; `--effacer` prende il nome di un'opzione
senza i trattini, oppure `notes`. `profil voir` non mostra le note. `get --champ` consegna un dato con lo
stesso nome.

```sh
hirzla profil ajouter "Personnel" --prenom Marie --nom Durand --mail marie@exemple.fr \
  --adresse "12 rue des Lilas" --adresse "Bâtiment B" --code-postal 01000 --ville Bourg-en-Bresse --pays FR
hirzla get "Personnel" --champ mail
hirzla profil modifier "Personnel" --ville Lyon --effacer telephone
```

## Armadietti e cartelle { #casiers-et-dossiers }

Un segreto appartiene a un armadietto (il Suo armadietto personale `Personnel`, oppure un
armadietto condiviso in modalità Server), e può essere collocato in una cartella di quell'armadietto. Per creare un armadietto condiviso e aggiungervi membri, vedere
[Server, dispositivi, approvazioni](serveur.md#casiers-partages). Vedere anche
[Armadietti e cartelle](../utiliser/casiers-et-dossiers.md).

### `dossier` { #dossier }

Dalla 1.1.0. `CHEMIN`: nomi separati da `/` (`Banque/Comptes`), oppure `#` seguito dall'inizio
dell'identificativo della cartella (almeno 4 cifre esadecimali).

```text
hirzla dossier liste [--casier CASIER]
hirzla dossier creer CHEMIN [--casier CASIER]
hirzla dossier renommer CHEMIN NOM [--casier CASIER]
hirzla dossier deplacer CHEMIN DESTINATION [--casier CASIER]
hirzla dossier supprimer CHEMIN [--oui] [--casier CASIER]
```

| Sottocomando | Effetto |
| --- | --- |
| `liste` | Albero delle cartelle, con il numero di segreti e l'identificativo (`#…`) di ciascuna. |
| `creer` | Crea la cartella e le cartelle superiori mancanti. Risposta: «Cartella creata (#id).» |
| `renommer` | Rinomina la cartella. |
| `deplacer` | Sposta la cartella sotto DESTINATION (`/`: la radice dell'armadietto). |
| `supprimer` | Elimina la cartella e le sue sottocartelle; i loro segreti vanno nel cestino. Senza `--oui`, mostra un riepilogo e chiede di digitare `oui` (terminale richiesto). |

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--casier` | armadietto | armadietto personale | Armadietto di cui si gestiscono le cartelle. |
| `--oui` | nessuno | assente | Solo `supprimer`: senza domanda. Obbligatoria fuori da un terminale. |

```sh
hirzla dossier creer Banque/Comptes
hirzla dossier liste
```

### `mv` { #mv }

Dalla 1.1.0. Colloca un segreto in una cartella del suo armadietto.

```text
hirzla mv NOM DESTINATION
hirzla mv --id ID DESTINATION
```

DESTINATION: percorso di una cartella, oppure `/` per la radice dell'armadietto. Risposta:
«Secret rangé dans “ … ”.» (*Segreto collocato in «…»*)

```sh
hirzla mv Messagerie Perso/Courriel
```

Con `--casier` (dalla 2.6.0), il segreto passa in un **altro armadietto** della stessa cassaforte:

```text
hirzla mv NOM [DOSSIER] --casier CASIER [--oui]
hirzla mv --id ID [DOSSIER] --casier CASIER [--oui]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `DOSSIER` | percorso | radice | Cartella dell'armadietto di destinazione. |
| `--casier` | armadietto | nessuno | Armadietto di destinazione (nome o inizio dell'identificativo). |
| `--oui` | nessuno | assente | Conferma in anticipo la condivisione; necessaria fuori da un terminale. |

Verso un armadietto condiviso, il comando nomina i membri che potranno leggere il segreto e chiede
conferma. L'originale va nel cestino del suo armadietto, con le versioni precedenti. Vedere
[Spostare un segreto in un altro armadietto](../utiliser/casiers-et-dossiers.md#deplacer-vers-un-autre-casier).

```sh
hirzla mv Messagerie Outils --casier "Équipe"
```

## Importare ed esportare { #importer-et-exporter }

### `import-kdbx` { #import-kdbx }

Importa un database KeePass o KeePassXC in formato KDBX 3.1 o 4 (AES-KDF, Argon2d o Argon2id;
AES-256 o ChaCha20). Viene richiesta la password del database. Vedere
[Passare da KeePass a Hirzla](../guides/quitter-keepass.md).

```text
hirzla import-kdbx FICHIER [--fichier-cle FICHIER]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--fichier-cle` | file | nessuno | File chiave del database. In questo caso è ammessa una password vuota. Dalla 1.1.0. |

Il resoconto indica il numero di segreti importati e, se presenti, le voci ignorate: vuote (solo
titolo), del cestino di KeePass, rifiutate dalla cassaforte, allegati troppo grandi, versioni
precedenti (la cronologia di KeePass non viene importata), TOTP non convertibili (conservati come
campo nascosto), campi personalizzati oltre i limiti.

```sh
hirzla import-kdbx ~/Documents/perso.kdbx --fichier-cle ~/Documents/perso.keyx
```

### `casier exporter` { #casier-exporter }

Dalla 1.1.0. Scrive una copia cifrata di un armadietto della cassaforte, senza server, per
trasmetterla o conservarla. Non esiste un'esportazione in chiaro. Vedere
[Esportare un armadietto](../utiliser/exporter-un-casier.md).

```text
hirzla casier exporter CASIER FICHIER [--mot-de-passe]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `CASIER` | armadietto | nessuno | Armadietto da esportare, per esempio `Personnel`. |
| `--mot-de-passe` | nessuno | passphrase generata | Scegliere la password dell'esportazione (almeno 16 caratteri, richiesta due volte). Senza questa opzione, viene generata una passphrase mostrata **una sola volta**, sullo standard error. |

Risposta: «Export écrit : chemin (N secret(s), M pièce(s) jointe(s)).» (*Esportazione scritta:
percorso (N segreti, M allegati).*) I segreti nel cestino non vengono esportati; i collegamenti
verso un altro armadietto vengono rimossi.

```sh
hirzla casier exporter Personnel ~/sauvegarde/personnel.hirzla-export
```

!!! warning "Limitazione"
    Trasmetta la password attraverso un canale diverso da quello del file. Chiunque possieda
    entrambi legge tutto l'armadietto, e un'esportazione non si può revocare.

### `casier importer` { #casier-importer }

Dalla 1.1.0. Importa un'esportazione in un **nuovo** armadietto della cassaforte. Viene richiesta
la password dell'esportazione.

```text
hirzla casier importer FICHIER [--nom NOM]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--nom` | testo | nome originale | Nome del nuovo armadietto. |

Risposta: «Casier importé (id) : N secret(s), M pièce(s) jointe(s).» (*Armadietto importato (id):
N segreti, M allegati.*), poi il numero di cartelle ricreate e di elementi non ripresi.

```sh
hirzla casier importer personnel.hirzla-export --nom "Archive 2025"
```

## Cosa non fa la CLI { #ce-que-la-cli-ne-fait-pas }

| Funzione | Dove trovarla |
| --- | --- |
| Importazione CSV (Bitwarden, browser, 1Password, fogli di calcolo) | Solo nell'applicazione: [Importare](../utiliser/importer.md), [Importare da CSV](../guides/migrer-csv.md). |
| File allegati | Né la CLI né l'applicazione li mostrano. Vengono creati solo dall'importazione KeePass e dall'importazione di un'esportazione di armadietto. |
| Passkey | Applicazione ed estensione: [Passkey](../utiliser/cles-d-acces.md). |
| Avviare una connessione SSH o RDP | `connexion voir` mostra il comando `ssh`; lo avvii Lei stesso. |
| Metodo TPM | Non ancora distribuito. |
