---
title: Licenza AGPL-3.0-or-later
description: "Licenza di Hirzla: solo AGPL-3.0-or-later, che cosa consente, distribuire hirzlad in azienda senza formalità, storia Apache-2.0 e accordo CLA."
---

# Licenza AGPL-3.0-or-later

!!! note "Traduzione a scopo informativo"
    Questa traduzione è fornita a scopo puramente informativo. Fa fede la
    [versione francese di questa pagina](https://docs.hirzla.fr/aide/licence/).

Hirzla è un software libero distribuito con la **GNU Affero General Public License, versione 3
o successiva** (`AGPL-3.0-or-later`). È la sua unica licenza dal 12 dicembre 2026
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), in
francese), la stessa per tutti, gratuitamente. Potete usarlo, studiarlo, modificarlo e
ridistribuirlo, a titolo personale o professionale.

!!! note "Non è una consulenza legale"
    Questa pagina riassume la licenza per aiutarvi. Non sostituisce né il testo della
    [licenza](https://github.com/Phdhebde/Hirzla/blob/main/LICENSE) né
    [`LICENSING.md`](https://github.com/Phdhebde/Hirzla/blob/main/LICENSING.md) (in francese). In
    caso di dubbio, consultate il vostro ufficio legale.

## Che cosa consente e che cosa richiede l'AGPL { #ce-que-lagpl-permet-et-demande }

| Che cosa fate | Che cosa richiede la licenza |
| --- | --- |
| Usare Hirzla, da soli o in azienda, senza modificarlo | Nulla. |
| Studiare il codice, compilarlo | Nulla. |
| **Distribuire** Hirzla, modificato o no (programma di installazione, immagine, appliance) | Fornire il codice sorgente corrispondente con la stessa licenza, insieme alle note di `LICENSE` e `NOTICE`. |
| **Modificare** Hirzla e lasciare che degli utenti lo usino **attraverso una rete** | Offrire loro il codice sorgente della vostra versione modificata (articolo 13 dell'AGPL). È ciò che distingue l'AGPL dalla GPL. |

## Distribuire `hirzlad` nella vostra organizzazione { #deployer-hirzlad-dans-votre-organisation }

È il caso più frequente: installate il server `hirzlad` e le postazioni Hirzla per i vostri team,
sulla vostra infrastruttura.

- **Versione non modificata** (file pubblicati, oppure compilati dal repository senza modifiche):
  nessuna formalità. L'articolo 13 riguarda solo le versioni modificate, e il codice sorgente
  resta disponibile nel repository pubblico.
- **Configurazione** (opzioni di `hirzlad`, ruoli, criterio dell'organizzazione): non costituisce
  una modifica del programma.
- **Versione modificata usata solo dai vostri dipendenti**: i vostri utenti interagiscono con
  `hirzlad` attraverso la rete; offrite loro il codice sorgente della vostra versione (basta un
  repository interno).
- **Versione modificata offerta a terzi** (clienti, società controllate distinte, pubblico):
  pubblicate il codice sorgente della vostra versione con licenza AGPL.

## Prezzo { #prix }

Hirzla è gratuito, senza abbonamento né versione a pagamento. L'offerta di licenza commerciale
che esisteva come opzione è stata ritirata; non viene proposta nessun'altra licenza. L'editore
può offrire dei servizi (hosting, assistenza, integrazione), che non cambiano nulla alla licenza
del software.

## Marchio { #marque }

La licenza non conferisce alcun diritto sul nome «Hirzla», sul suo logo né sull'identità visiva
della cartella `brand/` (l'AGPL lo consente, articolo 7 e). Una versione derivata distribuita da
terzi porta un altro nome, salvo accordo con l'editore.

## Cronologia { #historique }

| Periodo | Licenza | Che cosa ne resta |
| --- | --- | --- |
| Fino al 2026-11-15 | nessuna licenza pubblicata | Non applicabile. |
| Dal 2026-11-15 al 2026-11-17 | Apache-2.0 ([ADR 0062](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0062-licence-apache-2.md), in francese) | I commit pubblicati prima del 2026-11-17 restano disponibili con licenza Apache-2.0 per chi li ha ottenuti. |
| Dal 2026-11-17 al 2026-12-12 | AGPL, con in opzione una licenza commerciale dell'autore ([ADR 0074](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0074-double-licence-agpl-et-commerciale.md), in francese) | Le versioni dalla 1.0.0 alla 2.2.0 restano con licenza AGPL. L'opzione commerciale è ritirata. |
| Dal 2026-12-12 | Solo AGPL-3.0-or-later ([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), in francese) | Licenza attuale. |

Il motivo del passaggio alla sola AGPL: ottenere dalla SignPath Foundation una firma Authenticode
gratuita dei programmi di installazione per Windows, che la Foundation concede solo a progetti
senza doppia licenza commerciale.

!!! warning "Limitazione"
    Le note delle versioni 2.1.0 e 2.2.0 pubblicate su GitHub menzionano ancora la doppia licenza
    AGPL e commerciale. Risalgono a prima dell'ADR 0095: la licenza in vigore è solo
    l'AGPL-3.0-or-later. La firma Authenticode non è ancora attiva.

## Componenti di terze parti { #composants-tiers }

Il software include componenti con altre licenze compatibili, elencati in
[`NOTICE`](https://github.com/Phdhebde/Hirzla/blob/main/NOTICE), per esempio l'elenco di parole
francese del generatore di passphrase (licenza MIT). Le licenze delle dipendenze Rust sono
controllate da `cargo deny` a ogni modifica.

## Contributi e accordo di contribuzione { #contributions-et-accord-de-contribution }

I contributi sono accettati a due condizioni: una riga `Signed-off-by` in ogni commit (DCO) e la
firma dell'accordo di licenza per i contributi
([`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md), versione 1.1, in francese).
Conservate i vostri diritti d'autore e concedete all'autore una licenza che gli lascia la scelta
della licenza del progetto in futuro, con l'impegno di offrire sempre ogni contributo con una
licenza libera. Dettagli e stato attuale dell'accordo:
[Contribuire](../contribuer/index.md#accord-de-contribution-cla).

!!! warning "Limitazione"
    La scelta della licenza dell'SDK Go (`sdk/go`) resta aperta: con l'AGPL, vincola i programmi
    di terze parti che lo integrano. Un'eccezione di collegamento o una licenza permissiva deve
    essere decisa con un ADR.

## Contatti { #contact }

Domande sulla licenza: contact@hirzla.fr. Titolare dei diritti: Max, editore in proprio (vedere
`NOTICE`).
