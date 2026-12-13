---
title: Cassaforte per password post-quantistica, libera e offline
title_seo: Hirzla · Cassaforte per password post-quantistica, libera e offline
description: "Hirzla, gestore di password open source (AGPL-3.0) per Windows, macOS e Linux: cifratura ibrida post-quantistica, offline o self-hosted."
hide:
  - navigation
  - toc
  - path
---

<div class="hz-accueil" markdown>

# Hirzla, la cassaforte per password post-quantistica

<p class="hz-chapeau">Hirzla è un gestore di password libero (AGPL-3.0) per Windows, macOS e
Linux. Custodisce le Sue password, i codici TOTP, le chiavi SSH e le passkey in una cassaforte
cifrata sulla Sua postazione, con una crittografia ibrida classica e post-quantistica (ML-KEM,
ML-DSA). Funziona da solo, senza account né rete, oppure collegato a un server `hirzlad` che la
Sua organizzazione ospita e che non può leggere nulla.</p>

[Scaricare Hirzla 2.3.0](installer/index.md){ .md-button .md-button--primary }
[Scoprire Hirzla](decouvrir/index.md){ .md-button }

</div>

![Finestra principale di Hirzla: l'elenco dei segreti a sinistra e la scheda di una password sigillata a destra](/assets/captures/liste-et-fiche-clair.webp){ .capture .clair width="1600" height="1031" }
![Finestra principale di Hirzla: l'elenco dei segreti a sinistra e la scheda di una password sigillata a destra](/assets/captures/liste-et-fiche-sombre.webp){ .capture .sombre width="1600" height="1031" }

## Hirzla in breve { #hirzla-en-bref }

La versione attuale è la **2.3.0**, pubblicata il 13 dicembre 2026. Hirzla è scritto in Rust,
il suo codice e le sue specifiche sono pubblici e non invia nulla in rete finché non lo si
collega a un server.

<div class="hz-cartes" markdown>

<div class="hz-carte" markdown>
### Cifrato sulla Sua postazione { #chiffre-sur-votre-poste }
Il nucleo `hirzla-core` cifra e decifra sul Suo computer. È l'unico processo che detiene le
chiavi.
</div>

<div class="hz-carte" markdown>
### Post-quantistico ibrido { #post-quantique-hybride }
Ogni scambio di chiavi combina ECDH P-384 e ML-KEM-1024, ogni firma ECDSA P-384 e
ML-DSA-87. Entrambi devono reggere.
</div>

<div class="hz-carte" markdown>
### Modalità Self o modalità Server { #mode-self-ou-mode-serveur }
Una cassaforte locale, senza server né account. Oppure armadietti condivisi, ruoli e un
registro di audit per un team.
</div>

<div class="hz-carte" markdown>
### Un server cieco { #un-serveur-aveugle }
Il server `hirzlad` si ospita in proprio. Archivia e distribuisce blocchi cifrati, senza mai
detenere una chiave in grado di aprirli.
</div>

<div class="hz-carte" markdown>
### Prima di tutto offline { #hors-ligne-dabord }
Nessuna telemetria né CDN; la ricerca delle nuove versioni è disattivata per impostazione
predefinita. Hirzla si installa e si usa in rete isolata.
</div>

<div class="hz-carte" markdown>
### Libero e verificabile { #libre-et-verifiable }
Licenza AGPL-3.0, checksum `SHA256SUMS`, provenienza della compilazione Sigstore e manifesto
degli eseguibili firmato dall'editore.
</div>

</div>

## Da dove cominciare { #par-ou-commencer }

| Lei è | Cominci da | Poi |
| --- | --- | --- |
| **Utente**: vuole una cassaforte per sé | [Scaricare e installare](installer/index.md) | [Primi passi](utiliser/index.md), [Importare da KeePass o da un CSV](utiliser/importer.md), [Estensione del browser](installer/extension.md) |
| **Team**: condivide credenziali | [Modalità Self e modalità Server](decouvrir/modes.md) | [Collegarsi a un server](equipe/index.md), [Armadietti condivisi e ruoli](equipe/casiers-partages.md) |
| **Amministratore**: ospita il server | [Panoramica e prerequisiti](administrer/index.md) | [Installare e inizializzare `hirzlad`](administrer/installer.md), [Backup e ripristino](administrer/sauvegarde.md) |
| **Sicurezza**: valuta il prodotto | [Come Hirzla protegge i Suoi segreti](securite/index.md) | [Crittografia](securite/cryptographie.md), [Modello di minaccia e limiti](securite/modele-de-menace.md), [Verificare un download](securite/verifier.md) |
| **Collaboratore**: vuole leggere o modificare il codice | [Contribuire](contribuer/index.md) | [Compilare dai sorgenti](contribuer/compiler.md), [Decisioni di architettura](contribuer/adr.md) |

Per sapere con precisione che cosa contiene ogni versione, e che cosa non è ancora
disponibile, consulti [Stato delle funzioni](decouvrir/fonctions.md).

## Trasparenza { #transparence }

Hirzla è progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
cybersicurezza). Ad oggi non è né certificato né qualificato, e nessun audit di terze parti ha
ancora avuto luogo. Le app Android e iOS sono in sviluppo e non fanno parte dei file
pubblicati.

Presentazione del prodotto: [hirzla.fr](https://hirzla.fr/it/). Codice, specifiche e decisioni
di architettura: [repository GitHub](https://github.com/Phdhebde/Hirzla). Contatto:
`contact@hirzla.fr`.
