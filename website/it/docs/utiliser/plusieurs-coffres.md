---
title: Più casseforti su una postazione
description: "Tenere fino a 16 casseforti per password Hirzla su una postazione: una scheda per cassaforte nell'applicazione, creazione e gestione da riga di comando."
---

# Più casseforti su una postazione

Una postazione può tenere fino a **16 casseforti** Hirzla, ciascuna con il proprio file, la propria
password principale, i propri metodi di sblocco e il proprio nucleo. Una cassaforte funziona da
sola (modalità Self) o collegata a **un** server: più casseforti permettono quindi di separare una
cassaforte personale da una cassaforte per organizzazione o per cliente. Disponibile dalla
versione 2.1.0 (ADR 0085; annunciata nelle note della 2.0.0, che non è stata pubblicata).

L'applicazione mostra e sblocca le casseforti registrate. Registrarle, rinominarle o rimuoverle
dall'elenco si fa da riga di comando.

## Che cosa fa l'applicazione { #ce-que-fait-lapplication }

Non appena sono registrate due casseforti, in alto nella finestra compare una barra di schede
**Coffres** (*Casseforti*), una scheda per cassaforte, denominata con il suo alias. Una forma
indica lo stato di ogni cassaforte: sbloccata, bloccata, da creare, non disponibile.

![Barra di schede di tre casseforti sopra l'applicazione](/assets/captures/plusieurs-coffres-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Barra di schede di tre casseforti sopra l'applicazione](/assets/captures/plusieurs-coffres-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

| Azione | Nell'applicazione |
| --- | --- |
| Passare da una cassaforte all'altra | Fare clic sulla sua scheda. Cambiare scheda non sblocca né blocca nulla: la visualizzazione viene cancellata, poi compare lo stato della cassaforte scelta. |
| Sbloccare o bloccare una cassaforte | Sulla sua scheda, come una cassaforte singola: ogni cassaforte ha la propria password e il proprio tempo di blocco. |
| Creare il file di una cassaforte registrata «da creare» | La sua scheda mostra il percorso di creazione. |
| Cercare in tutte le casseforti sbloccate | ++ctrl+k++: la palette raggruppa i risultati delle altre casseforti sbloccate sotto «Coffre « alias »» (*Cassaforte «alias»*). Scegliere un risultato passa alla scheda di quella cassaforte. |
| Bloccare tutto | Menu dell'area di notifica › **Tout verrouiller** (*Blocca tutto*). Il menu elenca anche ogni cassaforte e il suo stato. |
| Eliminare la cassaforte visualizzata | **Réglages › Données › Supprimer ce coffre…** (*Impostazioni › Dati › Elimina questa cassaforte…*, dalla 2.2.0). Vedere [Eliminare una cassaforte](supprimer-un-coffre.md). |

![Palette Ctrl+K: risultati della cassaforte visualizzata e di un'altra cassaforte sbloccata](/assets/captures/recherche-commune-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Palette Ctrl+K: risultati della cassaforte visualizzata e di un'altra cassaforte sbloccata](/assets/captures/recherche-commune-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

L'estensione del browser interroga ogni cassaforte sbloccata e contrassegna ogni nome utente
«Coffre : alias» (*Cassaforte: alias*). Una cassaforte bloccata non viene mai interrogata. Vedere
[Compilare e salvare nel browser](navigateur.md).

## Che cosa passa dalla riga di comando { #ce-qui-passe-par-la-ligne-de-commande }

Registrare una cassaforte in più, rinominarla, cambiare la cassaforte predefinita o rimuoverla
dall'elenco non si fa nell'applicazione 2.2.0:

| Comando | Effetto |
| --- | --- |
| `hirzla coffres` | Elenca le casseforti registrate, il loro stato, la loro modalità (Self o Server) e il loro percorso. |
| `hirzla coffres creer ALIAS [FICHIER]` | Crea una nuova cassaforte e la registra. Senza file, viene collocata accanto alla cassaforte predefinita. Resta bloccata. |
| `hirzla coffres ajouter ALIAS FICHIER` | Registra un file di cassaforte esistente (copiato da un'altra postazione, ripristinato da un backup). |
| `hirzla coffres rejoindre ALIAS LIEN` | Crea una cassaforte direttamente collegata al server del link di invito, per un nuovo account. |
| `hirzla coffres enroler ALIAS LIEN` | Crea una cassaforte come nuovo dispositivo del proprio account su un server. Vedere [I propri dispositivi](../equipe/appareils.md). |
| `hirzla coffres renommer ALIAS NOUVEL_ALIAS` | Cambia l'alias. |
| `hirzla coffres defaut ALIAS` | Sceglie la cassaforte dei comandi lanciati senza `--coffre`. |
| `hirzla coffres retirer ALIAS` | Arresta il suo nucleo e la rimuove dall'elenco. Il file viene conservato. |
| `hirzla coffres supprimer ALIAS` | Cancella la cassaforte da questa postazione (dalla 2.2.0). |

Le opzioni `--defaut` di `creer`, `ajouter`, `rejoindre` ed `enroler` la rendono la cassaforte
predefinita. Qualsiasi altro comando indica una cassaforte con `--coffre ALIAS` o con la variabile
`HIRZLA_COFFRE`:

```sh
hirzla coffres creer client-mairie
hirzla --coffre client-mairie unlock
hirzla --coffre client-mairie ls
```

L'applicazione vede la nuova cassaforte non appena viene registrata. Vedere
[Casseforti, sblocco, recupero](../cli/coffre.md) per il dettaglio dei comandi.

## Dove si trovano le casseforti { #ou-sont-les-coffres }

L'alias di ogni cassaforte è leggibile senza sbloccarla: scegliere un nome che non riveli nulla di
sensibile.

| Sistema | Elenco delle casseforti | Cassaforte predefinita |
| --- | --- | --- |
| Windows | `%APPDATA%\Hirzla\coffres` | `%APPDATA%\Hirzla\coffre.hirzla` |
| macOS | `~/Library/Application Support/Hirzla/coffres` | `~/Library/Application Support/Hirzla/coffre.hirzla` |
| Linux | `~/.config/hirzla/coffres` | `~/.local/share/hirzla/coffre.hirzla` |

## Limitazioni { #limites }

!!! warning "Limitazione"
    - Nessuna copia né spostamento di segreti da una cassaforte all'altra. Passare per
      un'[esportazione di armadietto](exporter-un-casier.md), che crea un nuovo armadietto nella
      cassaforte di destinazione.
    - Una cassaforte è collegata a un solo server. Per due organizzazioni, tenere due casseforti.
    - Registrare, rinominare, scegliere la cassaforte predefinita e rimuovere dall'elenco: solo da
      riga di comando.
