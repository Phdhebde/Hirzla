---
title: Passare da KeePass a Hirzla
description: "Passare da KeePass o KeePassXC a Hirzla: importazione diretta di un database KDBX 3.1 o 4, cartelle, allegati, TOTP e ciò che non viene ripreso."
---

# Passare da KeePass a Hirzla

Hirzla importa direttamente un database KeePass o KeePassXC (file `.kdbx`, formati KDBX 3.1 e
4): il nucleo legge e decifra il database da sé, crea un segreto per ogni voce nel Suo
armadietto personale, ricrea i Suoi gruppi come cartelle e conserva gli allegati. Non è
necessario passare da un'esportazione CSV in chiaro. Questa pagina spiega come procedere e che
cosa viene ripreso.

## Che cosa offre Hirzla rispetto a KeePass { #ce-que-hirzla-apporte-par-rapport-a-keepass }

Entrambi conservano le Sue password in un file cifrato locale, senza account né cloud. Hirzla
aggiunge:

- una cifratura ibrida classica e post-quantistica per la condivisione (vedere
  [Perché il post-quantistico](post-quantique.md));
- un nucleo isolato: l'interfaccia, l'estensione e la riga di comando non vedono mai le
  chiavi;
- un server `hirzlad` self-hosted e cieco per condividere armadietti in team
  ([modalità Server](../decouvrir/modes.md));
- un'estensione del browser che compila solo sull'origine esatta, in https.

## Database accettati { #bases-acceptees }

Hirzla accetta i database KDBX 3.1 (e 3.0), 4.0 e 4.1, cifrati in AES-256 o ChaCha20, protetti
da una password, da un file chiave o da entrambi, fino a 64 MiB e 100 000 voci. I database
KeePass 1 (`.kdb`, KDBX 2) e la cifratura Twofish vengono rifiutati. I dettagli, e il messaggio
di errore non aggiornato che mostra un database rifiutato, si trovano in
[Importare da KeePass o da un file CSV](../utiliser/importer.md#bases-acceptees).

## Importare { #importer }

1. In KeePass o KeePassXC, faccia un backup del Suo database e annoti la sua password e,
   all'occorrenza, la posizione del suo file chiave.
2. Installi Hirzla e crei la Sua cassaforte ([Primi passi](../utiliser/index.md)).
3. Apra Réglages › Données › Importer, poi faccia clic su **Importer depuis KeePass (KDBX)…**
   (*Importa da KeePass (KDBX)…*). Al termine della creazione della cassaforte, la scheda
   **Importer** (*Importa*) della schermata «Votre coffre est prêt» (*La Sua cassaforte è
   pronta*) porta allo stesso punto.
4. Faccia clic su **Choisir la base…** (*Scegli il database…*) e selezioni il file `.kdbx`.
5. Inserisca la **Mot de passe de la base KeePass** (*Password del database KeePass*). Se il
   database usa un file chiave, faccia clic su **Fichier clé…** (*File chiave…*) e lo scelga;
   lasci vuota la password se il database non ne ha una.
6. Faccia clic su **Importer**. Il resoconto indica il numero di segreti creati e ciò che non è
   stato possibile riprendere.

![Finestra di importazione di un database KeePass KDBX](/assets/captures/import-kdbx-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra di importazione di un database KeePass KDBX](/assets/captures/import-kdbx-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Da riga di comando, con la cassaforte sbloccata: `hirzla import-kdbx BASE.kdbx`, con
`--fichier-cle FICHIER` se necessario. La password del database viene chiesta senza eco.

Il file del database non viene modificato e non viene inviato da nessuna parte. Hirzla non ne
conserva una copia: una volta verificata l'importazione, conservi o elimini il vecchio database
secondo le Sue esigenze.

## Che cosa viene ripreso { #ce-qui-est-repris }

| In KeePass | In Hirzla |
| --- | --- |
| Una voce | Un segreto di tipo **Mot de passe** (*Password*); una voce senza nome utente, password, indirizzo né codice monouso diventa una **Note** (*Nota*) |
| Titolo | Titolo; in mancanza, il nome host dell'indirizzo, poi il nome utente, poi «Sans titre» (*Senza titolo*) |
| Nome utente, password | Nome utente, password |
| URL | Indirizzo web, usato dall'estensione per la compilazione |
| Note | Note |
| Gruppo | **Cartella** dell'armadietto personale, con la stessa struttura |
| Etichette (tag) | Etichette |
| Campi personalizzati | Campi personalizzati, protetti se lo erano in KeePass |
| Allegati | File allegati del segreto (al massimo 64 per segreto) |
| Codice TOTP (KeePass 2, KeePassXC, plugin KeeTrayTOTP) | Codice TOTP calcolato da Hirzla, quando la configurazione è convertibile |
| Riferimenti tra voci (`{REF:…@I:…}`) | Sostituiti dal valore a cui puntano |
| Data di scadenza | Campo personalizzato «Expiration» |
| Impostazioni di digitazione automatica non standard | Campo personalizzato «Saisie automatique KeePass» |

## Che cosa non viene ripreso { #ce-qui-nest-pas-repris }

- **La cronologia delle voci**: viene importata solo la versione attuale; il resoconto conta
  le versioni tralasciate.
- **Il cestino di KeePass**: le sue voci vengono ignorate e conteggiate.
- **I codici TOTP non convertibili**: vengono conservati così come sono in campi
  personalizzati, e conteggiati.
- **I valori fuori dai limiti della cassaforte** (campo personalizzato troppo lungo, più di 64
  campi, allegato troppo grande o oltre il 64°): conteggiati nel resoconto.
- **I riferimenti per titolo o per nome utente** (`@T:`, `@U:`…): restano scritti così come
  sono.
- **Le icone, i colori, le sequenze di digitazione** di KeePass.

Tutto viene importato nello **armadietto personale**. Le voci di uno stesso gruppo si ritrovano
nella stessa cartella, che può rinominare o spostare in seguito.

!!! warning "Limitazione"
    Gli allegati importati vengono effettivamente conservati nella cassaforte, cifrati, ma
    l'applicazione 2.2.0 non consente ancora di visualizzarli né di scaricarli, e nemmeno la
    riga di comando. Vengono ripresi se esporta l'armadietto. Conservi il Suo database KeePass
    finché potrebbe avere bisogno di un file allegato.

## Dopo l'importazione { #apres-limport }

1. Scorra alcuni segreti e verifichi nomi utente, password e indirizzi.
2. Installi l'[estensione del browser](../installer/extension.md) per compilare le Sue
   credenziali sui siti.
3. Crei il Suo [kit di recupero](../utiliser/recouvrement.md), se non l'ha già fatto.
4. Archivi o elimini il vecchio database. Se lo conserva, resta protetto dalla propria password
   KeePass.

!!! warning "Limitazione"
    Eliminare il vecchio database `.kdbx` non ne garantisce la cancellazione fisica su un SSD.
    Resta cifrato con la sua password KeePass: se questa era debole, cambi anche le password più
    importanti.

## Vedere anche { #voir-aussi }

- [Importare segreti](../utiliser/importer.md)
- [Importare tramite CSV](migrer-csv.md), se proviene da un altro gestore
- [Armadietti e cartelle](../utiliser/casiers-et-dossiers.md)
