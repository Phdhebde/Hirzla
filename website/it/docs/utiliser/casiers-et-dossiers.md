---
title: Scomparti e cartelle
description: "Organizzare le password in Hirzla: lo scomparto, unità di cifratura e di condivisione, e le cartelle, una struttura ad albero per classificare i segreti."
---

# Scomparti e cartelle

Hirzla organizza i segreti su due livelli. Lo **scomparto** è l'unità di cifratura e di
condivisione: ha una propria chiave e, in modalità Server, i suoi membri e i loro ruoli. La
**cartella** è solo un modo di ordinare all'interno di uno scomparto: non ha né chiave né diritti.
Le cartelle esistono dalla versione 1.1.0.

| | Scomparto | Cartella |
| --- | --- | --- |
| Chiave di cifratura | Una per scomparto | Nessuna (quella dello scomparto) |
| Diritti, membri | Sì, in modalità Server | No |
| Annidamento | No | Fino a 32 livelli |
| Nome sigillato | Sì | Sì, come il resto dello scomparto |

## Gli scomparti della cassaforte { #les-casiers-de-votre-coffre }

La sezione «Casiers» (*Scomparti*) del riquadro di sinistra elenca gli scomparti della
cassaforte:

- lo **scomparto personale**, creato con la cassaforte. Le importazioni CSV e KeePass vanno qui;
- uno **scomparto importato** tramite esportazione cifrata: ogni importazione di un'esportazione
  di scomparto crea un nuovo scomparto (vedere [Esportare uno scomparto](exporter-un-casier.md));
- in modalità Server, gli **scomparti condivisi** di cui si è membri.

Fare clic su uno scomparto mostra i segreti archiviati **nella sua radice**; quelli delle cartelle
compaiono aprendo la cartella. **Tous les secrets** (*Tutti i segreti*) mostra tutto, comunque sia
organizzato.

### Scomparti condivisi { #casiers-partages }

In modalità Server, **Nouveau casier partagé…** (*Nuovo scomparto condiviso…*, sotto l'elenco
degli scomparti) crea uno scomparto che si può aprire ad altri membri. L'intestazione di uno
scomparto condiviso ricorda il proprio ruolo («Casier partagé · votre rôle : …», *Scomparto
condiviso · il Suo ruolo: …*) e propone **Membres et rôles** (*Membri e ruoli*). Vedere
[Scomparti condivisi e ruoli](../equipe/casiers-partages.md).

!!! warning "Limitazione"
    L'applicazione non crea scomparti non condivisi e non rinomina uno scomparto. Un segreto non
    passa da uno scomparto all'altro: occorre ricrearlo nello scomparto desiderato.

## Creare e gestire le cartelle { #creer-et-gerer-des-dossiers }

![Cartella «Finances» visualizzata, con i pulsanti Nouveau dossier, Renommer, Déplacer… e Supprimer…](/assets/captures/dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Cartella «Finances» visualizzata, con i pulsanti Nouveau dossier, Renommer, Déplacer… e Supprimer…](/assets/captures/dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Scegliere uno scomparto o una cartella nel riquadro di sinistra. Sopra l'elenco compaiono il
percorso (per esempio «Personnel / Finances») e quattro pulsanti.

### Creare una cartella { #creer-un-dossier }

1. Scegliere lo scomparto (per una cartella nella radice) o la cartella superiore.
2. Fare clic su **Nouveau dossier** (*Nuova cartella*).
3. Inserire il «Nom du dossier» (*Nome della cartella*, al massimo 255 byte), poi fare clic su
   **Créer le dossier** (*Crea la cartella*).

La cartella compare sotto la cartella superiore, nel riquadro di sinistra; i pulsanti **Déplier**
(*Espandi*) e **Replier** (*Comprimi*) aprono o chiudono la struttura ad albero. Due cartelle
vicine possono avere lo stesso nome.

### Rinominare una cartella { #renommer-un-dossier }

Scegliere la cartella, fare clic su **Renommer** (*Rinomina*), inserire il nuovo nome, poi
**Renommer**.

### Spostare una cartella { #deplacer-un-dossier }

1. Scegliere la cartella, poi **Déplacer…** (*Sposta…*).
2. In «Destination» (*Destinazione*), scegliere un'altra cartella dello stesso scomparto, o
   **Racine du casier** (*Radice dello scomparto*).
3. Fare clic su **Déplacer** (*Sposta*).

La cartella si sposta con le sue sottocartelle e i suoi segreti. Non può finire sotto se stessa né
sotto una delle sue discendenti, né in un altro scomparto.

![Finestra «Déplacer « Finances »» con la destinazione Racine du casier](/assets/captures/deplacer-un-dossier-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra «Déplacer « Finances »» con la destinazione Racine du casier](/assets/captures/deplacer-un-dossier-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Eliminare una cartella { #supprimer-un-dossier }

Scegliere la cartella, poi **Supprimer…** (*Elimina…*). La conferma «Supprimer le dossier ?»
(*Eliminare la cartella?*) indica le sottocartelle eliminate con essa e se alcuni segreti
finiranno nel cestino. Dopo la conferma, l'applicazione annuncia per esempio «Dossier supprimé ;
3 secrets mis à la corbeille.» (*Cartella eliminata; 3 segreti spostati nel cestino.*).

I segreti non vengono cancellati: sono nel **Corbeille** (*Cestino*), da cui è possibile
ripristinarli. Un segreto ripristinato la cui cartella non esiste più compare nella cartella
superiore più vicina, o nella radice.

## Archiviare un segreto { #ranger-un-secret }

- **Alla creazione**: un segreto creato mentre è visualizzata una cartella viene archiviato lì.
- **In seguito**: sulla scheda, menu **⋯** › **Déplacer…**, scegliere la destinazione, poi
  **Déplacer**. «Le secret reste dans son casier : seul son rangement change.» (*Il segreto resta
  nel suo scomparto: cambia solo la sua collocazione.*) Questo menu compare solo se lo scomparto
  ha almeno una cartella.

## Cartelle in modalità Server { #dossiers-en-mode-serveur }

Le cartelle di uno scomparto condiviso si sincronizzano con esso. Creare, rinominare, spostare o
eliminare una cartella richiede il diritto di scrivere nello scomparto (ruolo Editor o superiore).
Se due membri spostano cartelle nello stesso momento e formano un ciclo (A sotto B, B sotto A),
ogni postazione ricollega alla radice l'ultima spostata: nulla va perso, ed è possibile
ricollocarla.

Lo scomparto conta al massimo 2 048 cartelle, eliminate incluse.

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla dossier liste                          # albero dello scomparto personale
hirzla dossier creer "Finances/Comptes"       # crea anche le cartelle superiori mancanti
hirzla dossier renommer Finances Banque
hirzla dossier deplacer "Banque/Comptes" /    # / indica la radice
hirzla dossier supprimer Banque               # chiede «oui»; --oui fuori dal terminale
hirzla mv "Impots.gouv.fr" Banque             # archivia un segreto
```

L'opzione `--casier CASIER` indica uno scomparto diverso dallo scomparto personale. Vedere
[Segreti, TOTP, connessioni, generatore](../cli/secrets.md). La progettazione delle cartelle è
descritta
nell'[ADR 0076](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0076-dossiers-dans-les-casiers.md)
(in francese).
