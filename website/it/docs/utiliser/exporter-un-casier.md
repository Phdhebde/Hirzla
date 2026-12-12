---
title: Esportare un armadietto cifrato
description: Consegnare a un collega una copia cifrata di un armadietto Hirzla senza server, protetta da una passphrase, e importare un'esportazione ricevuta.
---

# Esportare un armadietto cifrato

L'esportazione cifrata produce una copia di un armadietto della cassaforte in un unico file,
sigillato dal nucleo con una password di esportazione. Un collega lo importa nella propria
cassaforte, senza server. Disponibile dalla versione 1.1.0 (ADR 0077), nell'applicazione e da riga
di comando. Hirzla non ha un'esportazione in chiaro.

## Esportare { #exporter }

1. Aprire **Réglages › Données › Export chiffré d'un casier** (*Impostazioni › Dati ›
   Esportazione cifrata di un armadietto*).
2. Scegliere il **Casier** (*Armadietto*).
3. Sotto **Mot de passe de l'export** (*Password dell'esportazione*), mantenere **Phrase de passe
   tirée par Hirzla (huit mots, recommandé)** (*Passphrase estratta da Hirzla, otto parole,
   consigliato*), oppure scegliere **Mot de passe choisi** (*Password scelta*) e inserirla due
   volte (almeno 16 caratteri, di cui 8 diversi).
4. Fare clic su **Exporter…** (*Esporta…*) e scegliere dove salvare il file `.hirzla-export`.
5. Il risultato mostra il percorso del file, il numero di segreti e di allegati, poi, per una
   passphrase estratta, «Phrase de passe de l'export, affichée une seule fois :» (*Passphrase
   dell'esportazione, mostrata una sola volta:*). Annotarla o fare clic su **Copier** (*Copia*).

La passphrase estratta conta otto parole dell'elenco francese del generatore, separate da
trattini. Viene mostrata una sola volta: Hirzla non la conserva.

!!! warning "Trasmettere la password tramite un altro canale"
    Chiunque possieda il file e la sua password legge tutto l'armadietto. Inviare il file da una
    parte (chiavetta USB, posta elettronica) e la password dall'altra (a voce, per telefono).

### Che cosa contiene l'esportazione { #ce-que-contient-lexport }

| Esportato | Non esportato |
| --- | --- |
| Il valore attuale di ogni segreto attivo, con tutti i suoi campi: password, note, TOTP, chiavi SSH, passkey, campi personalizzati | I segreti nel cestino |
| I file allegati | La cronologia delle versioni |
| Le etichette, gli indirizzi e la cartella di ogni segreto | I membri, i ruoli e le regole di un armadietto |
| I collegamenti tra segreti dello stesso armadietto (chiave SSH di una connessione, host di salto) | I collegamenti verso un segreto di un altro armadietto, rimossi e conteggiati |
| Il nome, la descrizione, il colore e l'icona dell'armadietto | Qualsiasi chiave, qualsiasi nome utente, il registro delle operazioni |

## Importare un'esportazione ricevuta { #importer-un-export-recu }

1. Aprire **Réglages › Données › Importer** (*Impostazioni › Dati › Importa*) e fare clic su
   **Importer un export de casier…** (*Importa un'esportazione di armadietto…*).
2. Fare clic su **Choisir le fichier…** (*Scegli il file…*).
3. Inserire il **Mot de passe de l'export**. Indicare se necessario un **Nom du nouveau casier
   (facultatif)** (*Nome del nuovo armadietto, facoltativo*); altrimenti viene ripreso il nome
   dell'esportazione.
4. Fare clic su **Importer** (*Importa*). L'applicazione annuncia «Nouveau casier créé : N
   secret(s), N pièce(s) jointe(s).» (*Nuovo armadietto creato: N segreti, N allegati.*).

Il nucleo verifica l'intero file prima di scrivere qualsiasi cosa: un file alterato o una
password errata non scrivono nulla. L'importazione crea sempre un **nuovo armadietto**, con nuove
chiavi, e ne ricrea le cartelle. Nulla viene unito agli armadietti esistenti: importare due volte
lo stesso file produce due armadietti.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla casier exporter Famille famille.hirzla-export                  # passphrase estratta
hirzla casier exporter Famille famille.hirzla-export --mot-de-passe   # password scelta
hirzla casier importer famille.hirzla-export --nom "Famille (copie)"
```

Con la passphrase estratta, la CLI la mostra una sola volta sull'output di errore. Vedere
[Segreti da riga di comando](../cli/secrets.md).

## Limitazioni { #limites }

!!! warning "Limitazione"
    - Un file consegnato non si può revocare: togliere in seguito l'accesso a un collega non gli
      sottrae la sua copia. Non si sincronizza nemmeno: le modifiche fatte dopo non vi figurano.
    - Gli **armadietti condivisi** di un server non si possono ancora esportare. L'elenco
      **Casier** li propone, ma il nucleo rifiuta l'esportazione. Si possono esportare solo gli
      armadietti della cassaforte (armadietto personale e armadietti importati).
    - Un armadietto importato è un armadietto della cassaforte, mai un armadietto condiviso del
      server.
