---
title: Importare da KeePass o da un file CSV
description: "Migrare a Hirzla da KeePass, KeePassXC, Bitwarden, Firefox o Chrome: importazione di un database KDBX o di un CSV, colonne riconosciute, elementi ripresi."
---

# Importare da KeePass o da un file CSV

Hirzla importa un database KeePass (KDBX 3.1 o 4) o un file CSV esportato da un altro gestore di
password o da un browser. L'importazione si esegue in **Réglages › Données › Importer**
(*Impostazioni › Dati › Importa*). Ogni voce viene creata dal nucleo nello **armadietto
personale**; nulla viene inviato fuori dalla Sua postazione.

![Scheda Importer delle impostazioni e finestra di importazione di un database KeePass KDBX](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Importer delle impostazioni e finestra di importazione di un database KeePass KDBX](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Origine | Applicazione | Riga di comando |
| --- | --- | --- |
| Database KeePass KDBX | Sì | Sì: `hirzla import-kdbx` |
| File CSV | Sì | No |
| Esportazione cifrata di un armadietto Hirzla | Sì | Sì: `hirzla casier importer` (vedere [Esportare un armadietto](exporter-un-casier.md)) |

## Da KeePass o KeePassXC (KDBX) { #depuis-keepass-ou-keepassxc-kdbx }

È la via da preferire: il database resta cifrato fino al nucleo, che lo legge e lo decifra da sé.
Nessun file in chiaro passa sul disco.

1. Fare clic su **Importer depuis KeePass (KDBX)…** (*Importa da KeePass (KDBX)…*).
2. Fare clic su **Choisir la base…** (*Scegli il database…*) e scegliere il file `.kdbx`.
3. Inserire il **Mot de passe de la base KeePass** (*Password del database KeePass*). Se il
   database è protetto da un file chiave, sceglierlo con **Fichier clé…** (*File chiave…*);
   lasciare vuota la password se il database non ne ha una.
4. Fare clic su **Importer** (*Importa*). Un resoconto indica che cosa è stato creato e che cosa
   no.

![Resoconto di un'importazione KeePass: segreti importati ed elementi non ripresi](/assets/captures/import-kdbx-compte-rendu-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Resoconto di un'importazione KeePass: segreti importati ed elementi non ripresi](/assets/captures/import-kdbx-compte-rendu-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Database accettati { #bases-acceptees }

| | Supportato | Rifiutato |
| --- | --- | --- |
| Versione del formato | KDBX 3.0, 3.1, 4.0 e 4.1 (KeePass 2, KeePassXC) | KDBX 2 e precedenti (KeePass 1, `.kdb`) |
| Cifratura | AES-256 o ChaCha20 | Twofish |
| Derivazione della chiave | Argon2d, Argon2id o AES-KDF | |
| Flusso interno | Salsa20 (KDBX 3) o ChaCha20 | ArcFour |
| Protezione | Password, file chiave, o entrambi | |
| File chiave | XML versione 1.0 e 2.0, file di 32 byte, 64 caratteri esadecimali, o qualsiasi altro file (preso tramite la sua impronta SHA-256), come KeePass | Un file chiave XML illeggibile |
| Dimensione | File fino a 64 MiB | Oltre |

!!! warning "Limitazione"
    Un database rifiutato per il suo formato mostra ancora un vecchio messaggio, «seules les
    bases KDBX 4 (Argon2d ou Argon2id, AES-256 ou ChaCha20) protégées par un mot de passe seul
    sont importées» (*vengono importati solo i database KDBX 4, Argon2d o Argon2id, AES-256 o
    ChaCha20, protetti dalla sola password*). Questo messaggio è inesatto: i database KDBX 3.1,
    l'AES-KDF e i file chiave sono accettati. Il rifiuto dipende da un altro punto della tabella
    precedente, il più delle volte Twofish o un database KDBX 2. La prossima versione mostra un
    messaggio corretto.

### Che cosa viene ripreso { #ce-qui-est-repris }

| Elemento KeePass | In Hirzla |
| --- | --- |
| Titolo, nome utente, password, indirizzo, note | Gli stessi campi |
| Gruppi | Una cartella dell'armadietto personale, nella stessa posizione |
| Etichette | Etichette |
| Campi personalizzati | Campi personalizzati, nascosti se lo erano |
| Allegati | File allegati del segreto (64 per voce, al massimo 100 MiB ciascuno) |
| Riferimenti tra voci (`{REF:…@I:…}`) | Sostituiti dal valore a cui puntano |
| TOTP di KeePassXC (`otp`), di KeePass 2 (`TimeOtp-*`) e di KeeTrayTOTP | TOTP del segreto |
| Scadenza, digitazione automatica di KeePass, HOTP, TOTP non convertibili (Steam, fuori dai limiti) | Conservati così come sono in campi |
| Cronologia delle voci, cestino di KeePass | Non importati, conteggiati nel resoconto |

!!! warning "Limitazione"
    I file allegati importati vengono conservati nella cassaforte, ma l'applicazione 2.2.0 non è
    ancora in grado di mostrarli né di salvarli sul disco. Seguono il segreto in
    un'[esportazione di armadietto](exporter-un-casier.md).

Da riga di comando:

```sh
hirzla import-kdbx ancienne-base.kdbx
hirzla import-kdbx ancienne-base.kdbx --fichier-cle ancienne-base.keyx
```

## Da un file CSV { #depuis-un-fichier-csv }

L'importazione CSV esiste solo nell'applicazione.

1. Esportare le password in CSV dal gestore di password attuale o dal browser.
2. In **Réglages › Données › Importer**, fare clic su **Importer un fichier CSV…** (*Importa un
   file CSV…*) e scegliere il file.
3. Leggere il resoconto, poi eliminare il file CSV.

![Resoconto di un'importazione CSV, con il promemoria di eliminare il file](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Resoconto di un'importazione CSV, con il promemoria di eliminare il file](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Hirzla non sceglie in base al software di origine: legge i nomi delle colonne della prima riga.
Le esportazioni CSV di KeePass, KeePassXC, Bitwarden, Firefox e Chrome vengono riconosciute in
questo modo, come qualsiasi foglio di calcolo la cui prima riga indichi i nomi delle colonne. La
guida [Importare un file CSV](../guides/migrer-csv.md) descrive in dettaglio le esportazioni di
ogni software.

### Colonne riconosciute { #colonnes-reconnues }

Maiuscole e accenti vengono ignorati nei nomi delle colonne; `_`, `-` e `'` valgono come uno
spazio (`login_uri` vale `login uri`). Una colonna con un nome sconosciuto viene ignorata. Se un
nome compare due volte, conta la prima colonna.

| Ruolo | Nomi di colonna riconosciuti |
| --- | --- |
| Titolo | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Nome utente | `username`, `user name`, `user`, `login`, `login_username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Password | `password`, `login_password`, `mot de passe`, `pass`, `passwd` |
| Indirizzo web | `url`, `uri`, `login_uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Note | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Gruppo | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Preferito | `favorite`, `favourite`, `favori`, `fav` (valori `1`, `true`, `yes`, `oui`, `vrai`, `x`) |
| Tipo | `type` (valore `note`, `securenote` o `secure note`: la riga diventa una nota) |
| TOTP | `totp`, `login_totp`, `otp`, `otpauth` |

La prima riga deve indicare almeno una colonna **password** o **note**, e almeno una colonna
**titolo**, **indirizzo web** o **nome utente**. Altrimenti il file viene rifiutato («Colonnes non
reconnues…», *Colonne non riconosciute…*).

### Come viene creata ogni riga { #comment-chaque-ligne-est-creee }

- Una riga senza password né note viene ignorata (conteggiata come «sans mot de passe ni note»,
  *senza password né nota*).
- Una riga che ha solo note, o il cui tipo è `note`, diventa una **Nota**. Le altre diventano
  **Password**.
- Senza titolo, il titolo è l'host dell'indirizzo, altrimenti il nome utente, altrimenti «Sans
  titre» (*Senza titolo*).
- Più indirizzi nella stessa cella, uno per riga, diventano più indirizzi web.
- Il **gruppo** diventa un'**etichetta** (senza il suo livello radice, «Root», «Racine»…), non
  una cartella. Per conservare le cartelle di un database KeePass, preferire l'importazione KDBX.
- I codici **TOTP** di un CSV **non** vengono importati: il resoconto li conta. Aggiungerli in
  seguito su ogni segreto, o passare per l'importazione KDBX.

### Formato del file { #format-du-fichier }

| | |
| --- | --- |
| Codifica | Solo UTF-8 (un file in Latin-1 viene rifiutato) |
| Separatore | Virgola, punto e virgola o tabulazione, rilevato automaticamente |
| Virgolette | Celle tra virgolette, anche su più righe |
| Limiti | 32 MiB, 100 000 righe, 64 colonne, 1 MiB per cella |

!!! warning "Eliminare subito il file CSV"
    Un'esportazione CSV contiene tutte le Sue password **in chiaro**. La elimini non appena
    l'importazione è terminata, poi svuoti il cestino del sistema. Su un disco SSD, la
    cancellazione fisica non è garantita: esegua l'esportazione su un supporto che controlla.

## Dopo l'importazione { #apres-limport }

- Verificare alcune voci, poi creare un [kit di recupero](recouvrement.md) se non è già stato
  fatto.
- Importare due volte lo stesso file crea duplicati: Hirzla non unisce le voci.
- Conservare il vecchio database per qualche giorno, il tempo di convalidare la migrazione, poi
  eliminarlo.
- Per passare da KeePass a Hirzla passo dopo passo, vedere la guida
  [Passare da KeePass a Hirzla](../guides/quitter-keepass.md).
