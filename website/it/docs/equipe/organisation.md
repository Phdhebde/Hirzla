---
title: Tipi di account e criterio dell'organizzazione
description: "Tipi di account (interno, fornitore esterno, macchina) e criterio dell'organizzazione firmato in modalità Server, dalla versione 2.3.0: regole, armadietto del criterio, schermate e comandi."
---

# Tipi di account e criterio dell'organizzazione

I tipi di account e il criterio dell'organizzazione consentono ai proprietari di
un'organizzazione di imporre regole alle casseforti collegate al loro server: tempo massimo di
blocco, metodi di sblocco ammessi, esportazione vietata, scadenza di un fornitore esterno,
fonte degli aggiornamenti. Queste funzioni (ADR 0086, lotto A) esistono dalla versione 2.3.0,
da riga di comando, e dalla versione 2.4.0 nell'applicazione.

L'applicazione per computer ha una schermata **Organizzazione**, nella pagina Server. Mostra il
tipo dell'account, la sua scadenza, le regole applicate e l'impronta dell'armadietto del criterio,
con la relativa conferma. Un'impostazione imposta dall'organizzazione è disattivata, con «Imposto
dall'organizzazione»; la Sua impostazione viene conservata e torna in vigore se la regola decade.
Un proprietario dell'armadietto del criterio vi stabilisce anche il tipo e la scadenza degli
account, rimuove un account scaduto dagli armadietti condivisi e propone un criterio da un modulo.
La creazione dell'armadietto del criterio resta da riga di comando.

## Tipi di account { #types-de-compte }

| Tipo | Per chi | Particolarità |
| --- | --- | --- |
| Interno | Membro dell'organizzazione che gestisce il server | Nessuna scadenza |
| Fornitore esterno | Persona esterna, incarico limitato nel tempo | Scadenza possibile |
| Macchina | Agente automatico (bastione Hornn, rotazione) | Scadenza possibile; una postazione rifiuta di assegnargli il ruolo Proprietario o Gestore |

- Un account senza tipo viene trattato come un **fornitore esterno senza scadenza**, il tipo più
  restrittivo.
- Il tipo viene fissato da un **proprietario dell'organizzazione**, non dall'amministratore del
  server: quest'ultimo crea gli account (`hirzlad admin creer-compte`) ma non sceglie né il tipo
  né le regole.
- **Scadenza**: superata la data, il server rifiuta le sessioni dell'account, e la cassaforte dei
  suoi dispositivi si blocca e rifiuta di sbloccarsi. Solo la rimozione del membro dai suoi
  armadietti (la chiave ruota) gli revoca davvero l'accesso: la scadenza non cancella ciò che ha
  già letto.

## Armadietto del criterio { #casier-de-politique }

I tipi e il criterio risiedono in uno **armadietto del criterio**: un armadietto condiviso senza
segreti, i cui proprietari sono quelli dell'organizzazione, e in cui ogni account è Lettore.

1. Un proprietario lo crea con `hirzla organisation creer-politique`. Il comando mostra il suo
   identificativo e la sua **impronta**.
2. L'amministratore del server lo registra una sola volta:
   `hirzlad admin casier-de-politique --casier ID --empreinte EMPREINTE`.
3. Ogni postazione lo riceve e lo **fissa** al primo contatto; un altro armadietto del criterio
   ricevuto in seguito viene rifiutato.
4. Ogni utente confronta l'impronta con un proprietario o con l'amministratore, attraverso un
   altro canale, poi la conferma: `hirzla organisation confirmer EMPREINTE`.

## Regole del criterio { #regles-de-la-politique }

Un criterio fissa regole per tipo di account. Viene proposto da un proprietario e deve raccogliere
il quorum dei proprietari dell'armadietto del criterio, come le altre
[approvazioni](accords.md).

| Chiave del file | Regola | Valori |
| --- | --- | --- |
| `verrouillage_max` | Tempo massimo di blocco automatico | Secondi, da 30 a 86 400 |
| `verrouillage_veille` | Blocco alla sospensione imposto | `oui` o `non` |
| `verrouillage_session` | Blocco con la sessione imposto | `oui` o `non` |
| `methodes` | Metodi di sblocco ammessi | Elenco tra `mot-de-passe`, `tpm`, `touchid`, `fido2`, `hello`, `kit`, `empreinte-android`, `poste` |
| `presse_papiers_max` | Tempo massimo di cancellazione degli appunti | Secondi, da 5 a 600 |
| `copie_entre_coffres` | Copia di segreti verso un'altra cassaforte | `oui` o `non` |
| `export` | Esportazione cifrata di un armadietto | `oui` o `non` |
| `source_maj` | Fonte della ricerca degli aggiornamenti (regola 11) | `aucune` (ricerca vietata) o un indirizzo `https://` (fonte imposta) |

- Per ogni impostazione, il nucleo applica la più restrittiva tra la regola e l'impostazione
  locale della cassaforte. L'impostazione locale non viene riscritta: torna in vigore se la regola
  decade.
- La password principale e il kit di recupero restano sempre ammessi, affinché un criterio non
  renda mai impossibile sbloccare una cassaforte.
- Senza criterio, la copia tra casseforti è vietata; in ogni caso non esiste ancora in Hirzla.
- Un criterio che la postazione non sa leggere mantiene la cassaforte bloccata: «Il criterio dell'organizzazione non è leggibile da questa versione di Hirzla: la cassaforte resta bloccata. Aggiorni Hirzla.»
- Un'azione rifiutata dal criterio mostra «Rifiutato dal criterio dell'organizzazione.»
  (*Rifiutato dal criterio dell'organizzazione.*); un account giunto a scadenza, «Il Suo account ha raggiunto la scadenza: la cassaforte resta bloccata. Chieda una proroga a un proprietario dell'organizzazione.»
- Una postazione 2.2.0 o precedente non sa leggere la regola `source_maj` e rifiuta di aprire
  la cassaforte: aggiorni tutte le postazioni prima di impostarla. Vedere
  [Aggiornare](../installer/mise-a-jour.md#pour-un-administrateur).
- Il criterio si applica solo in modalità Server. In modalità Self esistono solo le impostazioni
  locali.

Esempio di file per `hirzla organisation proposer`:

```ini
# Regole per tipo di account
[interne]
verrouillage_max = 900
presse_papiers_max = 30

[prestataire]
verrouillage_max = 300
verrouillage_veille = oui
verrouillage_session = oui
methodes = mot-de-passe, fido2, kit
export = non
```

## Comandi { #commandes }

| Comando | Effetto |
| --- | --- |
| `hirzla organisation politique` | Mostra il criterio applicato a questa cassaforte: tipo di account, scadenza, armadietto del criterio, regole, impostazioni applicate. |
| `hirzla organisation creer-politique` | Crea l'armadietto del criterio (una sola volta) e mostra identificativo e impronta. |
| `hirzla organisation confirmer EMPREINTE` | Conferma l'impronta dell'armadietto del criterio, confrontata fuori banda. |
| `hirzla organisation comptes` | Elenca gli account e i loro tipi (proprietari). |
| `hirzla organisation type MEMBRE interne\|prestataire\|machine [--echeance DATE]` | Assegna il tipo a un account. `DATE`: `AAAA-MM-JJ` (fine del giorno, UTC) o `AAAA-MM-JJTHH:MMZ`. |
| `hirzla organisation proposer FICHIER` | Prepara un criterio e scrive la richiesta `hirzla-demande:…` da far firmare ad altri proprietari. |

Vedere [Server, dispositivi, approvazioni](../cli/serveur.md).

## Compatibilità { #compatibilite }

Una volta registrato l'armadietto del criterio, `hirzlad` produce link di invito versione 2, che
Hirzla 2.2.0 o precedente rifiuta. L'amministratore può ancora produrre un link della versione precedente con
`hirzlad invitation --v1`.

## Limitazioni { #limites }

!!! warning "Limitazione"
    Il criterio è firmato e verificato, ma è il nucleo di ogni postazione ad applicarlo: è una
    regola per client onesti, non un confine di sicurezza. Un client modificato lo ignora.

!!! warning "Non ancora disponibile"
    Specificati (ADR 0084 e ADR 0086, lotto B) ma non ancora implementati: i dispositivi di
    approvazione e l'approvazione di un altro dispositivo prima di ogni dissigillo. Le chiavi
    `approbation`, `approbateur_distinct` e `grace_max` del file sono accettate ma non applicate.
