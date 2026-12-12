---
title: Contribuire
description: "Contribuire a Hirzla, gestore di password open source: segnalare un bug, proporre una modifica, DCO, accordo di contribuzione (CLA) e regole."
---

# Contribuire

Questa pagina spiega come segnalare un problema, proporre una modifica del codice o della
documentazione di Hirzla, e quali regole un contributo deve rispettare per essere accettato.
Il codice si trova su [GitHub](https://github.com/Phdhebde/Hirzla), con licenza
[AGPL-3.0-or-later](../aide/licence.md).

## Segnalare un bug o proporre un'idea { #signaler-un-bogue-ou-proposer-une-idee }

Aprite un ticket su [GitHub](https://github.com/Phdhebde/Hirzla/issues/new/choose) con uno dei
due modelli proposti:

- **Signaler un bogue** (*Segnalare un bug*): un comportamento inatteso dell'applicazione, della
  riga di comando, dell'estensione o del server. Indicate la versione (`hirzla --version`, oppure
  **Réglages** (*Impostazioni*) › Sécurité › Coffre, righe «Version du noyau» (*Versione del
  nucleo*) e «Version de l'application» (*Versione dell'applicazione*)), il sistema e i passaggi
  per riprodurre il problema.
- **Proposer une amélioration** (*Proporre un miglioramento*): che cosa cercate di fare, e perché
  oggi è difficile.

Non incollate mai in un ticket un segreto, un file `.hirzla`, un frammento del kit di recupero né un
registro non riletto.

!!! warning "Una vulnerabilità di sicurezza non si segnala in un ticket pubblico"
    Usate la [segnalazione privata di GitHub](https://github.com/Phdhebde/Hirzla/security/advisories/new)
    oppure scrivete a contact@hirzla.fr indicando «Sécurité» nell'oggetto. Vedere
    [Segnalare una vulnerabilità](../securite/signaler.md).

Il manutentore segue il lavoro in uno strumento interno (ticket `HIR-NN`). Non dovete
occuparvene: è lui stesso a collegare il vostro ticket o la vostra richiesta di merge.

## Proporre una modifica { #proposer-une-modification }

1. Leggete [`CLAUDE.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLAUDE.md) e
   [`CONTRIBUTING.md`](https://github.com/Phdhebde/Hirzla/blob/main/CONTRIBUTING.md) (in
   francese). Le regole di `CLAUDE.md` valgono per ogni contributore, umano o no.
2. Se la vostra modifica tocca una decisione di progettazione, aprite prima un ADR (vedere più
   sotto). Il codice viene dopo.
3. Create un ramo a partire da `dev`. Dategli un nome composto dal tipo di modifica e da una
   breve descrizione, per esempio `fix/import-csv-separateur`. Il manutentore aggiunge
   l'identificativo del ticket se necessario.
4. Fate commit nel formato [Conventional Commits](https://www.conventionalcommits.org/),
   **in inglese**: `feat(crypto): …`, `fix(vault): …`, `docs(adr): …`. Ogni commit porta una
   riga `Signed-off-by` (vedere più sotto).
5. Prima di aprire la richiesta di merge, fate passare le quattro verifiche (dettagli in
   [Compilare dai sorgenti](compiler.md)):

    ```sh
    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo deny check
    ```

6. Aprite la richiesta di merge **verso `dev`**, mai verso `main`. Compilate il modello: oggetto
   (citando l'ADR interessato), nuove dipendenze giustificate una per una, caselle di verifica ed
   elenco di revisione.

### Rami `dev` e `main` { #branches-dev-et-main }

| Ramo | Ruolo |
| --- | --- |
| `dev` | Ramo di lavoro. Ogni ramo parte da qui, ogni richiesta di merge torna qui. |
| `main` | Versioni pubblicate. Solo la richiesta di merge di versione va da `dev` a `main`. |

Ciò che viene integrato in `dev` non è ancora in una versione pubblicata: la documentazione lo
segnala con il riquadro «Prossima versione».

### Lingua { #langue }

Il codice, gli identificativi, i commenti e i messaggi di commit sono in inglese. La
documentazione di `docs/` e i testi dell'interfaccia sono prima di tutto in francese, con il
vocabolario fissato dal [glossario](../aide/glossaire.md) e dalle [linee guida](charte.md).
Questa documentazione esiste in francese, inglese, spagnolo, italiano e tedesco; fa fede la
versione francese.

### Revisione { #relecture }

Ogni richiesta di merge viene rivista con questo elenco:

- nessun segreto in un registro, in un errore, in un `Debug` o in un test;
- ogni segreto si trova in un tipo che si azzera (`zeroize`);
- i confronti tra segreti sono a tempo costante;
- ogni rifiuto atteso ha il suo test negativo;
- nessuna nuova dipendenza non giustificata;
- la documentazione e l'ADR interessati sono aggiornati.

Ogni modifica di `crates/hirzla-crypto`, di `crates/hirzla-keystore` o del formato della
cassaforte richiede in più la revisione del referente per la crittografia del progetto.

## DCO: la riga `Signed-off-by` { #dco-la-ligne-signed-off-by }

Ogni commit deve portare una riga `Signed-off-by` conforme al
[Developer Certificate of Origin](https://developercertificate.org). Attesta, commit per commit,
che avete il diritto di sottoporre quel codice.

1. Aggiungetela a ogni commit con `git commit -s`.
2. Deve riportare il vostro vero nome e l'indirizzo del vostro account GitHub.
3. Per correggere commit già fatti: `git rebase --signoff origin/dev`, poi eseguite di nuovo il
   push del vostro ramo.

## Accordo di contribuzione (CLA) { #accord-de-contribution-cla }

Oltre al DCO, Hirzla chiede la firma di un accordo di licenza per i contributi,
[`CLA.md`](https://github.com/Phdhebde/Hirzla/blob/main/CLA.md) (in francese), versione 1.1 del
2026-12-12 (sostituisce la versione 1.0 del 2026-11-17).

**Che cosa dice l'accordo, in sintesi** (fa fede il testo):

- restate titolari dei vostri diritti d'autore: concedete una licenza, non cedete nulla;
- concedete all'autore del progetto una licenza mondiale, gratuita, perpetua e irrevocabile, con
  diritto di concedere sublicenze, compreso il diritto di distribuire i vostri contributi con
  licenze diverse dall'AGPL;
- in cambio, l'autore si impegna a offrire sempre ogni contributo con almeno una licenza
  approvata dall'OSI o riconosciuta come libera dalla FSF;
- concedete anche una licenza sui brevetti che coprano il vostro contributo;
- se il vostro datore di lavoro detiene diritti sul vostro lavoro, dovete avere la sua
  autorizzazione;
- l'accordo è regolato dal diritto francese.

Perché un CLA quando la licenza è solo l'AGPL: lascia all'autore la possibilità di cambiare
licenza in futuro senza dover rintracciare ogni contributore
([ADR 0095](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0095-licence-agpl-seule.md), in
francese).

**Come si firma**, secondo `CONTRIBUTING.md`:

1. Alla vostra prima richiesta di merge, l'applicazione GitHub **CLA Assistant**
   (cla-assistant.io) pubblica un commento con un link all'accordo.
2. Lo leggete e lo firmate accedendo con il vostro account GitHub.
3. Finché non è firmato, la verifica `license/cla` resta in errore e la richiesta non può essere
   integrata.

## Regole non negoziabili { #regles-non-negociables }

Queste regole provengono da `CLAUDE.md`. Un contributo che ne indebolisce una viene rifiutato,
anche se «temporaneamente».

| Regola | Che cosa significa per voi |
| --- | --- |
| Nessuna crittografia fatta in casa | Assemblate primitive di librerie sottoposte ad audit (`docs/crypto.md`). Non scrivete mai a mano un algoritmo, una modalità o una codifica crittografica. |
| Tutto l'asimmetrico è ibrido | Ogni scambio di chiavi o firma combina un algoritmo classico e un algoritmo post-quantistico, ed entrambi devono reggere. Mai ML-KEM o ML-DSA da solo, mai una curva da sola. |
| Il server è cieco | `hirzlad` non riceve, non archivia e non registra alcun segreto in chiaro, né alcuna chiave in grado di decifrarne uno. |
| Le chiavi vivono solo nel nucleo | L'interfaccia, l'estensione e la CLI comunicano con `hirzla-core` tramite il canale locale autenticato e vedono solo il segreto richiesto. |
| Ogni segreto in memoria è tipizzato | Un segreto vive in un tipo `secrecy` o `zeroize`, mai in una `String`, in un `Vec<u8>` nudo, in un registro, in un messaggio di errore, in un `Debug` o in uno snapshot di test. |
| Niente `unsafe` | Vietato fuori da `hirzla-keystore` (accesso all'hardware), dove ogni blocco porta un commento `// SAFETY:`. Uniche eccezioni: i punti di ingresso JNI e C delle app Android e iOS (ADR 0080, 0090). Un test (`unsafe_policy.rs`) lo verifica. |
| Nessuna chiamata di rete in uscita non configurata | Niente telemetria, niente CDN, nessuna verifica online. Il prodotto deve funzionare in una rete isolata. |
| Specificare prima di implementare | Il formato (`docs/format.md`) e il protocollo (`docs/sync-protocol.md`) vengono scritti prima del codice. Un cambiamento di formato passa per un ADR e un numero di versione. |

Convenzioni che ne derivano:

- un tipo di errore per crate (`thiserror`), mai `unwrap` né `expect` fuori dai test;
- un messaggio di errore non contiene mai dati segreti né dettagli utili a un attaccante;
- vettori ufficiali (NIST ACVP o KAT) per ogni primitiva, test basati su proprietà per i formati e
  l'unione, un test negativo per ogni rifiuto atteso;
- ogni confronto tra segreti passa per una funzione a tempo costante sottoposta ad audit
  (`aws_lc_rs::constant_time::verify_slices_are_equal` o `subtle`), mai per `==`;
- le versioni delle dipendenze sono bloccate in `Cargo.lock`, e ogni nuova dipendenza è
  giustificata nella richiesta di merge e passa `cargo deny`.

## Quando proporre un ADR { #quand-proposer-un-adr }

Un ADR (Architecture Decision Record) registra una decisione e le sue motivazioni. Proponetene
uno, senza scrivere ancora il codice, quando la vostra modifica:

- tocca la suite crittografica, il formato della cassaforte, il protocollo di sincronizzazione o
  il modello dei ruoli, senza che un ADR esistente l'abbia già decisa;
- aggiunge una dipendenza che manipola segreti, usa la rete o contiene `unsafe`;
- sembra impossibile senza indebolire una delle regole qui sopra.

Per farlo:

1. Copiate [`docs/adr/0000-modele.md`](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0000-modele.md)
   con il prossimo numero libero.
2. Compilate le sezioni Contexte, Décision, Conséquences e Alternatives écartées (contesto,
   decisione, conseguenze e alternative scartate), con lo stato «proposé» (*proposto*) e la data.
3. Aprite una richiesta di merge `docs(adr): …` che contenga solo l'ADR. Il manutentore lo
   decide.

L'elenco delle decisioni esistenti si trova in [Decisioni di architettura](adr.md).

## Codice di condotta { #code-de-conduite }

Il progetto applica il [Contributor Covenant 2.1](https://github.com/Phdhebde/Hirzla/blob/main/CODE_OF_CONDUCT.md).
Un comportamento contrario si segnala in privato a contact@hirzla.fr.

## Vedere anche { #voir-aussi }

- [Compilare dai sorgenti](compiler.md)
- [Architettura del codice](architecture.md)
- [Specifiche](specifications.md)
- [Licenza](../aide/licence.md)
