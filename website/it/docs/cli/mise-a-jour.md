---
title: Aggiornamento offline da riga di comando
description: "Applicare senza rete un aggiornamento firmato di Hirzla con hirzla mise-a-jour: firma ibrida post-quantistica, contenuto verificato, nessun downgrade."
---

# Aggiornamento offline

`hirzla mise-a-jour` verifica e installa un pacchetto di aggiornamento firmato dall'editore,
trasportato su un supporto rimovibile o tramite gli strumenti di gestione del Suo parco
macchine. Non vengono usati né la rete né il nucleo: è la via prevista per le postazioni in rete
isolata (air gap).

!!! warning "Limitazione"
    Ad oggi non è pubblicato alcun pacchetto di aggiornamento offline (`.hirzla-maj`): le release
    contengono solo i programmi di installazione. Per aggiornare, installi la nuova versione con
    il suo programma di installazione (`.msi`, `.pkg`, `.deb`, `.rpm`): vedere
    [Aggiornare](../installer/mise-a-jour.md). I comandi qui sotto servono per i pacchetti che
    l'editore fornisse separatamente.

## Che cosa viene verificato { #ce-qui-est-verifie }

Prima di qualsiasi installazione, la CLI controlla:

1. **La firma**: il pacchetto deve recare la firma ibrida dell'editore (ECDSA P-384 e
   ML-DSA-87, entrambe devono reggere), verificata con la chiave dell'editore compilata in
   `hirzla`, ancor prima di leggere il manifesto.
2. **Il contenuto**: ogni file viene sottoposto a hash (SHA-384) e confrontato con il manifesto
   firmato; un contenuto modificato, troncato o seguito da byte aggiuntivi viene rifiutato. Sono
   ammessi solo i file `hirzla`, `hirzla-core`, `hirzla-desktop`, `hirzla-native-host` e
   `hirzla-clients.manifest`.
3. **Il manifesto dei client** incluso: firmato con la stessa chiave, della stessa versione e
   dello stesso sistema, deve indicare esattamente gli eseguibili del pacchetto.
4. **Il sistema**: il pacchetto deve essere destinato al sistema e all'architettura di `hirzla`
   (`linux-x86_64`, `windows-x86_64`, `macos-aarch64`).
5. **La versione**: deve essere strettamente superiore alla versione installata.

### Nessun ritorno indietro { #pas-de-retour-en-arriere }

`appliquer` rifiuta una versione uguale o precedente a quella installata («retour en arrière
refusé», *ritorno indietro rifiutato*), senza alcuna opzione per forzarlo. La versione installata
è la maggiore tra quella di `hirzla` e quella del file `.hirzla-version` della cartella di
installazione. Un pacchetto vecchio ma autentico non può quindi reinstallare una versione che
conteneva una vulnerabilità poi corretta.

I file vengono scritti accanto alla loro destinazione, verificati e poi messi in opera insieme
tramite ridenominazione. Un errore prima di questa fase non modifica nulla.

## `mise-a-jour verifier` { #mise-a-jour-verifier }

Verifica un pacchetto e ne mostra il contenuto, senza installare nulla.

```text
hirzla mise-a-jour verifier FICHIER [--cle-editeur FICHIER]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--cle-editeur` | file | chiave compilata | Chiave pubblica dell'editore da usare. Riservata allo sviluppo: rifiutata dalle versioni pubblicate. |

La CLI mostra «Paquet authentique : signature hybride de l'éditeur vérifiée, contenu intact.»
(*Pacchetto autentico: firma ibrida dell'editore verificata, contenuto integro.*), la versione,
il sistema, ogni file con la sua dimensione e il suo SHA-384, poi se è applicabile su questa
postazione.

```sh
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
```

## `mise-a-jour appliquer` { #mise-a-jour-appliquer }

Verifica il pacchetto, poi lo installa.

```text
hirzla mise-a-jour appliquer FICHIER [--repertoire DOSSIER] [--cle-editeur FICHIER]
```

| Opzione | Valore | Predefinito | Effetto |
| --- | --- | --- | --- |
| `--repertoire` | cartella | cartella reale di `hirzla` (collegamenti simbolici risolti) | Cartella di installazione da aggiornare. |
| `--cle-editeur` | file | chiave compilata | Come per `verifier`: solo sviluppo. |

Procedura:

1. Arresti il nucleo e l'applicazione: `hirzla stop`, poi chiuda Hirzla.
2. Verifichi il pacchetto con `hirzla mise-a-jour verifier`.
3. Lo applichi con i diritti di scrittura sulla cartella di installazione.
4. Riavvii l'applicazione, poi sblocchi la cassaforte.

```sh
hirzla stop
hirzla mise-a-jour verifier hirzla-2.3.0-linux-x86_64.hirzla-maj
sudo hirzla mise-a-jour appliquer hirzla-2.3.0-linux-x86_64.hirzla-maj
```

Risposta: «Mise à jour X installée dans D. Redémarrez le noyau et l'application.»
(*Aggiornamento X installato in D. Riavvii il nucleo e l'applicazione.*)

!!! warning "Limitazione"
    - Su macOS, l'installazione in `Hirzla.app` viene rifiutata (il sigillo dell'applicazione
      copre i suoi eseguibili): installi il `.pkg` della nuova versione.
    - Per i pacchetti `.deb` e `.rpm`, preferisca il gestore di pacchetti: sovrascrivere file
      tracciati da `dpkg` o `rpm` lo desincronizza.
    - Su Windows, `C:\Program Files\Hirzla\` richiede diritti di amministratore.

Il nome `.hirzla-maj` è solo una convenzione: la CLI giudica il pacchetto in base al contenuto e
alla firma, non all'estensione.
