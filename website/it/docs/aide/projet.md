---
title: Il progetto Hirzla
description: "Il progetto Hirzla, gestore di password open source post-quantistico: editore, contatti, link, valutazione e una roadmap onesta."
---

# Il progetto Hirzla

Hirzla è una cassaforte per password post-quantistica, libera (AGPL-3.0-or-later) e gratuita, per
Windows, macOS e Linux. È sviluppata da un editore indipendente in Francia e fa parte della gamma
Hornn, un bastione di amministrazione (PAM). Questa pagina spiega chi porta avanti il progetto,
come contattarlo, a che punto è la sua valutazione e che cosa è in corso.

Presentazione del prodotto: [hirzla.fr](https://hirzla.fr/it/).

## Chi sviluppa Hirzla { #qui-developpe-hirzla }

- **Editore e titolare dei diritti**: Max, editore in proprio (vedere
  [`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE)).
- **Manutentore del repository**: l'account GitHub `Phdhebde`, che prende le decisioni di
  architettura e integra i contributi.

## Contatti { #contact }

| Argomento | Dove |
| --- | --- |
| Domanda generale, stampa, partnership, licenza | contact@hirzla.fr |
| Bug, idea di miglioramento | [Ticket GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) |
| Vulnerabilità di sicurezza | [Segnalazione privata GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new), oppure contact@hirzla.fr con «Sécurité» nell'oggetto. Vedere [Segnalare una vulnerabilità](../securite/signaler.md). |
| Comportamento contrario al codice di condotta | contact@hirzla.fr, in privato |

## Link { #liens }

| Link | Contenuto |
| --- | --- |
| [hirzla.fr](https://hirzla.fr/it/) | Presentazione del prodotto |
| [docs.hirzla.fr](https://docs.hirzla.fr/it/) | Questa documentazione |
| [Repository GitHub](https://github.com/Phdhebde/Hirzla) | Codice sorgente, specifiche, decisioni di architettura |
| [Ultima versione](https://github.com/Phdhebde/Hirzla/releases/latest) | Programmi di installazione e file di verifica |
| [Note di rilascio](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) (in francese) | Novità e limiti noti di ogni versione |
| [Specifiche](../contribuer/specifications.md) | Formato, protocollo, crittografia, traguardo di sicurezza |

## Versioni pubblicate { #versions-publiees }

| Versione | Data | Punti salienti |
| --- | --- | --- |
| 1.0.0 | 2026-11-17 | Prima versione: modalità Self e Server, estensione, CLI, `hirzlad`, connessioni SSH e RDP |
| Dalla 1.1.0 alla 1.1.2 | 2026-11-18 e 19 | Windows Hello, Touch ID, chiavi FIDO2, codici TOTP, cartelle, esportazione cifrata di uno scomparto |
| 1.2.0 | 2026-11-24 | Passkey, indirizzi ed etichette modificabili |
| 2.1.0 | 2026-12-01 | Più casseforti per dispositivo, configurazione iniziale in quattro passaggi, gestione dei propri dispositivi e cancellazione alla revoca, cassaforte legata alla postazione (macOS) |
| 2.2.0 | 2026-12-03 | Eliminazione di una cassaforte, limiti di risorse di `hirzlad` |

La versione 2.0.0 non è mai stata pubblicata: le sue novità sono arrivate con la 2.1.0. Il
dettaglio versione per versione si trova in [Stato delle funzioni](../decouvrir/fonctions.md).

## Valutazione e certificazione { #evaluation-et-certification }

Hirzla è progettato secondo le raccomandazioni dell'ANSSI (l'agenzia nazionale francese per la
cybersicurezza). A oggi **non è né certificato né qualificato**, e **non è stato svolto alcun audit
da parte di terzi indipendenti**. Il progetto punta a una Certification de sécurité de premier
niveau (CSPN), poi a una qualifica: il fascicolo è in preparazione (traguardo di sicurezza in
bozza, guida all'installazione sicura, inventario delle interfacce, revisione interna), ma la
valutazione è rinviata e il suo perimetro
([ADR 0050](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0050-perimetre-et-configuration-evaluee-cspn.md), in francese)
non è ancora deciso. Vedere [Test, revisione e valutazione](../securite/evaluation.md).

## Roadmap { #feuille-de-route }

Questo elenco indica onestamente che cosa avanza e che cosa non è disponibile. Non riporta date:
nulla è promesso.

### Prossima versione { #prochaine-version }

!!! info "Prossima versione"
    Disponibile sul ramo di sviluppo, non ancora in una versione pubblicata (2.2.0).

- **Solo licenza AGPL-3.0-or-later**, accordo di contribuzione in versione 1.1 (già in vigore
  per il repository).
- **Estensione**: scelta dello scomparto e della cartella al salvataggio di una credenziale o di
  una passkey; password generata salvata e poi compilata nella pagina (**Enregistrer et
  remplir**, *Salva e compila*); attivazione più affidabile delle passkey.
- **Criterio dell'organizzazione** (ADR 0086): tipi di account e regole imposte alle postazioni,
  dalla riga di comando (`hirzla organisation`) e lato server (scomparto dei criteri);
  l'applicazione mostra per ora solo i messaggi di rifiuto.

### In sviluppo { #en-developpement }

!!! note "In sviluppo"
    Fuori dai file pubblicati: le app Android e iOS esistono nel repository, ma nessuna versione
    le contiene. Si installano solo con una procedura per sviluppatori, e l'app Android non ha
    ancora una chiave di firma per la distribuzione (ADR 0083, proposto).

### Non ancora disponibile { #pas-encore-disponible }

!!! warning "Non ancora disponibile"
    Specificato (ADR 0084, 0086, 0091, 0094…) ma non ancora implementato, o non ancora integrato.

- Aggiornamento da una fonte configurata (ADR 0094, in revisione, fuori dal ramo di sviluppo).
- Schermate «Organisation» (*Organizzazione*) nell'applicazione (ADR 0086).
- Approvazione da parte di un secondo dispositivo prima di ogni dissigillo (ADR 0084, proposto).
- Uscita dal server all'eliminazione di una cassaforte (ADR 0091, parte B).
- Visualizzazione e aggiunta di file allegati nell'applicazione.
- Compilazione automatica in macOS e in Wayland; inserimento di un codice TOTP (ADR 0072).
- Sblocco tramite chip TPM (prototipo fuori dalle versioni pubblicate, ADR 0052).
- Credenziali esca che segnalano un furto.
- Lato server: replica su tre nodi (ADR 0029), sigillo tramite HSM o TPM, invio del registro a un
  SIEM tramite syslog TLS (ADR 0022), arresto pulito su `SIGTERM` (ADR 0093).
- Programmi di installazione firmati: Authenticode per Windows (SignPath, non attivo), firma Apple
  per macOS (nessuna), estensione negli store dei browser.

I limiti noti di ogni versione sono elencati nelle
[note di rilascio](https://github.com/Phdhebde/Hirzla/blob/main/CHANGELOG.md) (in francese) e in
[Modello di minaccia e limiti](../securite/modele-de-menace.md).

## Contribuire { #contribuer }

Il codice è aperto ai contributi: vedere [Contribuire](../contribuer/index.md) e
[Licenza](licence.md).
