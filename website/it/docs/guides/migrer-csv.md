---
title: Importare da un browser o da un gestore (CSV)
description: "Importare le password in Hirzla da Chrome, Firefox, Bitwarden o 1Password tramite CSV: colonne riconosciute, importazione, eliminazione del file."
---

# Importare da un browser o da un gestore (CSV)

Per passare a Hirzla da un browser (Chrome, Edge, Firefox…) o da un altro gestore di password
(Bitwarden, 1Password…), esporti le Sue credenziali in un file CSV, importi questo file
nell'applicazione desktop (Réglages › Données › **Importer un fichier CSV…** (*Importa un file
CSV…*)), poi elimini il CSV, che contiene le Sue password in chiaro. Questa pagina descrive
ogni passaggio e le colonne che Hirzla riconosce davvero.

Proviene da KeePass o KeePassXC? Importi piuttosto direttamente il database `.kdbx`, senza file
in chiaro: vedere [Passare da KeePass a Hirzla](quitter-keepass.md).

## Prima di cominciare { #avant-de-commencer }

- Crei prima la Sua cassaforte Hirzla ([Primi passi](../utiliser/index.md)).
- Prepari una cartella locale per il file esportato, al di fuori di qualsiasi cartella
  sincronizzata con un cloud (OneDrive, iCloud Drive, Dropbox…): il CSV vi verrebbe copiato in
  chiaro.
- L'importazione CSV si fa solo nell'**applicazione desktop**: la riga di comando `hirzla` non
  ha un comando di importazione CSV.

## 1. Esportare le credenziali { #1-exporter-vos-identifiants }

I menu indicati di seguito sono quelli dei software interessati: possono cambiare da una
versione all'altra. Scelga sempre il formato **CSV**, non cifrato.

=== "Chrome, Edge, Brave"

    Apra il gestore di password del browser (in Chrome:
    `chrome://password-manager/settings`), poi l'azione di esportazione delle password. Il
    browser chiede la password della Sua sessione e salva un file `.csv`.

=== "Firefox"

    Apra `about:logins`, poi il menu della pagina e l'azione di esportazione delle credenziali.
    Firefox scrive un file `.csv`.

=== "Bitwarden"

    Nella cassaforte web o nell'applicazione desktop, usi l'esportazione della cassaforte e
    scelga il formato `.csv` (non `.json`, non il formato cifrato).

=== "Altro gestore o foglio di calcolo"

    Esporti in formato CSV. Apra poi il file in un editor di testo per verificare che la
    **prima riga** dia un nome alle colonne (vedere la tabella più avanti). Un foglio di calcolo
    può servire anche a rinominare una colonna prima dell'importazione; in tal caso salvi in
    CSV UTF-8.

## 2. Importare in Hirzla { #2-importer-dans-hirzla }

1. Sblocchi la Sua cassaforte nell'applicazione desktop.
2. Vada in Réglages › Données. Nella scheda **Importer** (*Importa*), faccia clic su
   **Importer un fichier CSV…**.
3. Scelga il file esportato.
4. Legga il resoconto: numero di segreti importati, righe ignorate o rifiutate, codici TOTP
   non importati, e il promemoria «Pensez à supprimer le fichier CSV : il contient vos mots de
   passe en clair.» (*Ricordi di eliminare il file CSV: contiene le Sue password in chiaro.*).

![Scheda Importer delle impostazioni, con il resoconto di un'importazione CSV](/assets/captures/import-csv-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Scheda Importer delle impostazioni, con il resoconto di un'importazione CSV](/assets/captures/import-csv-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Ogni riga diventa un segreto, creato dal nucleo nel Suo **armadietto personale**. Il file viene
letto sulla Sua postazione e nulla viene inviato altrove.

## Colonne riconosciute { #colonnes-reconnues }

Hirzla riconosce una colonna dalla sua **intestazione**, sulla prima riga del file. Maiuscole,
minuscole e accenti vengono ignorati, e `_`, `-` o un apostrofo valgono come uno spazio:
`login_uri`, `Login URI` e `login uri` sono equivalenti. Una colonna la cui intestazione non è
in questa tabella viene ignorata.

| Che cosa diventa la colonna | Intestazioni riconosciute |
| --- | --- |
| Titolo | `title`, `name`, `titre`, `nom`, `account`, `entry`, `entrée` |
| Nome utente | `username`, `user name`, `user`, `login`, `login username`, `identifiant`, `nom d'utilisateur`, `utilisateur`, `email`, `e-mail`, `courriel` |
| Password | `password`, `login password`, `mot de passe`, `pass`, `passwd` |
| Indirizzo web | `url`, `uri`, `login uri`, `website`, `web site`, `site`, `site web`, `adresse web`, `adresse` |
| Note | `notes`, `note`, `extra`, `comments`, `comment`, `commentaire`, `commentaires` |
| Etichetta (da un gruppo) | `group`, `groupe`, `folder`, `dossier`, `grouping`, `category`, `catégorie` |
| Preferito | `favorite`, `favourite`, `favori`, `fav` |
| Tipo | `type` |
| Codice TOTP (non importato) | `totp`, `login totp`, `otp`, `otpauth` |

Regole di interpretazione:

- **Colonne obbligatorie.** La prima riga deve nominare almeno una colonna di password o di
  note, **e** almeno una colonna di titolo, di indirizzo o di nome utente. Altrimenti il file
  viene rifiutato.
- **Titolo assente.** Hirzla usa il nome host dell'indirizzo, poi il nome utente, poi «Sans
  titre» (*Senza titolo*). È il caso delle esportazioni di Firefox, che non hanno una colonna
  di titolo.
- **Più indirizzi** in una cella, uno per riga, danno più indirizzi web.
- **Gruppo o cartella.** Il valore diventa un'**etichetta**, non una cartella Hirzla. Un primo
  livello chiamato «Root», «Racine», «KeePass», «Database» o «Base de données» viene rimosso
  (`Root/Internet/Forums` dà l'etichetta `Internet/Forums`).
- **Preferito.** `1`, `true`, `yes`, `oui`, `vrai` o `x` contrassegnano il segreto come
  preferito.
- **Tipo.** `note`, `securenote` o `secure note` creano una **Nota**. Anche una riga senza nome
  utente né password ma con delle note diventa una nota. Una nota conserva solo il titolo e le
  note.
- **Riga vuota.** Una riga senza password né nota viene ignorata e conteggiata.
- **Vince la prima colonna.** Se due colonne hanno lo stesso ruolo, viene letta solo la prima.

!!! warning "Limitazione"
    I codici TOTP di un file CSV **non vengono importati**: il resoconto indica «N code(s)
    TOTP non importé(s)» (*N codici TOTP non importati*). Li aggiunga poi a mano, modificando
    il segreto (campo **Double authentification (TOTP)** (*Autenticazione a due fattori
    (TOTP)*)). Nemmeno i campi personalizzati, gli allegati, le etichette originali (colonna
    `tags`) e la cronologia passano attraverso il CSV.

### Esempi di esportazioni { #exemples-dexports }

| Origine | Intestazioni tipiche | Che cosa legge Hirzla |
| --- | --- | --- |
| Chrome e derivati | `name`, `url`, `username`, `password`, e `note` a seconda della versione | tutto |
| Firefox | `url`, `username`, `password`, poi colonne tecniche | indirizzo, nome utente, password; titolo ricavato dall'indirizzo |
| Bitwarden | `folder`, `favorite`, `type`, `name`, `notes`, `fields`, `reprompt`, `login_uri`, `login_username`, `login_password`, `login_totp` | tutto tranne `fields`, `reprompt` e il TOTP |
| KeePassXC | `Group`, `Title`, `Username`, `Password`, `URL`, `Notes`, `TOTP`, … | tutto tranne il TOTP; il gruppo diventa un'etichetta |

Per un altro gestore, confronti la prima riga del Suo file con la tabella delle colonne
riconosciute. Se un'intestazione è diversa (per esempio `Web Address`), la rinomini in un
editor di testo prima dell'importazione.

### Formato del file { #format-du-fichier }

| Punto | Requisito |
| --- | --- |
| Codifica | UTF-8 (con o senza indicatore dell'ordine dei byte) |
| Separatore | virgola, punto e virgola o tabulazione, dedotto dalla prima riga |
| Virgolette | celle tra virgolette ammesse, con `""` per una virgoletta |
| Dimensione | al massimo 32 MiB, 100 000 righe, 64 colonne, 1 MiB per cella |

Possibili messaggi di rifiuto: «Fichier refusé : il n'est pas encodé en UTF-8.» (*File
rifiutato: non è codificato in UTF-8.*), «Fichier refusé : un guillemet ouvert n'est jamais
fermé.» (*File rifiutato: una virgoletta aperta non viene mai chiusa.*), «Colonnes non
reconnues : la première ligne doit nommer au moins une colonne « mot de passe » (password) ou
« notes ».» (*Colonne non riconosciute: la prima riga deve nominare almeno una colonna
«password» o «notes».*). Le righe che il nucleo rifiuta (valore troppo lungo o non ammesso)
sono elencate per numero; le altre vengono importate.

## 3. Eliminare il file CSV { #3-supprimer-le-fichier-csv }

Il CSV contiene tutte le Sue password **in chiaro**. Lo elimini non appena ha verificato
l'importazione:

1. Elimini il file, poi svuoti il cestino del sistema.
2. Elimini anche ogni copia: download del browser, allegato di posta elettronica, chiavetta
   USB, cartella sincronizzata.
3. Se il file è passato da una cartella sincronizzata, lo elimini anche dal cestino del
   servizio online.

!!! warning "Limitazione"
    Su un SSD o su un file system con journaling, l'eliminazione di un file non garantisce la
    cancellazione fisica del suo contenuto. Se il CSV è rimasto su un disco non cifrato o in un
    cloud, consideri esposte le password interessate e cambi le più importanti.

## 4. Dopo l'importazione { #4-apres-limport }

1. Verifichi alcuni segreti: nome utente, password, indirizzo.
2. Aggiunga i codici TOTP che non sono stati importati.
3. Organizzi i Suoi segreti in [cartelle](../utiliser/casiers-et-dossiers.md) se necessario.
4. Installi l'[estensione del browser](../installer/extension.md). Disattivi poi il gestore di
   password integrato del browser, per evitare due proposte di compilazione, ed elimini le
   password che conservava se non Le servono più.
5. Crei il Suo [kit di recupero](../utiliser/recouvrement.md), se non l'ha già fatto.

## Vedere anche { #voir-aussi }

- [Importare segreti](../utiliser/importer.md)
- [Scegliere una password principale](mot-de-passe-maitre.md)
