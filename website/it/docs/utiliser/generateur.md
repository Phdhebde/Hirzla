---
title: Generatore di password
description: Generare con Hirzla una password robusta, una passphrase in francese o un PIN, e leggerne l'entropia di fronte a una ricerca quantistica.
---

# Generatore di password

Il generatore di Hirzla estrae password, passphrase, valori pronunciabili, PIN o valori secondo un
modello. Ogni valore viene estratto in modo uniforme dal nucleo, a partire dalla casualità del
sistema, e l'indicatore mostra la sua entropia, anche di fronte a un computer quantistico. Per
impostazione predefinita, produce 24 caratteri, cioè più di 128 bit di entropia.

Lo si apre da **Generatore**, nel riquadro di sinistra, o con ++ctrl+g++
(++cmd+g++ su macOS).

![Generatore in modalità Caractères, profilo Par défaut: valore, robustezza di 147 bit e impostazioni](/assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generatore in modalità Caractères, profilo Par défaut: valore, robustezza di 147 bit e impostazioni](/assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Generare e usare un valore { #generer-et-utiliser-une-valeur }

1. Scegliere una modalità in alto: **Caratteri**, **Passphrase**
   (*Passphrase*), **Pronunciabile**, **PIN** o **Modello**
   (*Modello*).
2. Scegliere un profilo, o regolare le impostazioni: a ogni modifica viene estratto un nuovo
   valore.
3. Usare il valore:
    - **Genera** ne estrae un altro;
    - **Copia** lo copia, con svuotamento degli appunti allo scadere del tempo
      impostato (30 secondi per impostazione predefinita);
    - **Crea un segreto con questo valore** apre «Nuovo segreto»,
      con la password già compilata;
    - **Genera un lotto di 10** mostra dieci valori, ciascuno con il suo
      pulsante di copia.

Nel valore visualizzato, le cifre e i simboli si distinguono dalle lettere per il colore. I valori
estratti vengono dimenticati quando si lascia la vista o quando la cassaforte si blocca.

### Dal modulo di un segreto { #depuis-le-formulaire-dun-secret }

In «Nuovo segreto» o «Modifica il segreto», il pulsante **Genera** del
campo password apre un generatore rapido (dalla versione 2.1.0): scegliere un profilo, poi
**Altro valore** o **Usa**. L'entropia del valore compare sotto.

## Le cinque modalità { #les-cinq-modes }

| Modalità | Impostazioni | Predefinito |
| --- | --- | --- |
| Caratteri | «Lunghezza» da 8 a 256; famiglie **Minuscole**, **Maiuscole**, **Cifre**, **Simboli**, ciascuna con un numero minimo («Almeno»); «Simboli consentiti»; «Caratteri esclusi»; regole | 24 caratteri, quattro famiglie |
| Passphrase | «Numero di parole (da 3 a 32)»; «Separatore»: Trattino, Punto, Trattino basso, Virgola, Spazio; «Cifre aggiunte (da 0 a 4)»; «Maiuscola all'inizio di ogni parola» | 6 parole, trattino, 1 cifra |
| Pronunciabile | «Numero di sillabe (da 4 a 128)»; «Cifre aggiunte (da 0 a 4)»; «Maiuscola all'inizio»; «Escludi i caratteri che si confondono» | 12 sillabe, 2 cifre |
| PIN | «Numero di cifre (da 4 a 12)»; «Nessuna cifra ripetuta di seguito»; «Aucune suite montante ou descendante» (*Nessuna sequenza crescente o decrescente*, 123, 987) | 6 cifre |
| Modello | Uno schema; «Simboli consentiti»; «Caratteri esclusi»; regole | `Aa-9999-aaa-AA` |

Le regole della modalità Caractères:

- «Escludi i caratteri che si confondono» (`0 O o`, `1 l I`);
- «Mêmes touches en AZERTY et en QWERTY» (*Stessi tasti in AZERTY e in QWERTY*, solo lettere),
  utile per digitare da tastiera su una postazione sconosciuta;
- «Inizia con una lettera»;
- «Nessun carattere ripetuto di seguito».

### Passphrase { #phrase-de-passe }

Le parole provengono da un elenco francese di 2 048 parole integrato nel nucleo (l'elenco BIP-39
francese): ogni parola apporta 11 bit di entropia. Le sei parole dell'impostazione predefinita ne
apportano 66; ne servono 12 per superare i 128 bit. L'indicatore tiene conto delle cifre aggiunte
e delle opzioni.

![Generatore in modalità Phrase de passe, con un lotto di dieci passphrase](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generatore in modalità Phrase de passe, con un lotto di dieci passphrase](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

### Modello { #modele }

Ogni carattere del modello fissa la natura di una posizione:

| Carattere | Estratto tra |
| --- | --- |
| `a` | una minuscola |
| `A` | una maiuscola |
| `9` | una cifra |
| `#` | un simbolo |
| `*` | una delle quattro famiglie |
| `\x` | il carattere `x` stesso |

La punteggiatura e lo spazio restano invariati. Il modello `Aa-9999-aaa-AA` produce per esempio
`Kp-4071-mzr-QD`.

## I profili { #les-profils }

Un profilo compila le impostazioni della modalità Caractères; è poi possibile regolarle (il
profilo viene allora deselezionato). Il generatore si apre su «Predefinito».

| Profilo | Impostazioni | Obiettivo |
| --- | --- | --- |
| Predefinito | 24 caratteri, almeno 2 di ogni famiglia, simboli `!#$%&*+-=?@^_`, senza caratteri che si confondono, senza ripetizioni, inizia con una lettera | 128 bit |
| Lunga durata, 256 bit | 40 caratteri, almeno 1 di ogni famiglia | 256 bit |
| Sito esigente | 16 caratteri, simboli `-_!`, senza ripetizioni, inizia con una lettera | 80 bit |
| Wi-Fi, senza ambiguità | 20 caratteri, senza simboli, senza caratteri che si confondono | 80 bit |
| Account di servizio | 32 caratteri, simboli `-_.+=^~`, senza ripetizioni | 128 bit |

## Leggere l'entropia { #lire-lentropie }

La scheda **Robustezza** indica l'entropia del valore estratto, in bit, una volta
applicate le regole:

| Riga | Significato |
| --- | --- |
| Estrazioni possibili | La dimensione dell'insieme di partenza: per esempio «70 caratteri, 24 posizioni» |
| Contro una ricerca classica | L'entropia completa |
| Face à une recherche quantique (Grover) (*Di fronte a una ricerca quantistica*) | Circa la metà |

L'indicatore va da 0 a 256 bit. Il suo riferimento segna l'obiettivo del profilo («Obiettivo del profilo: 128 bit») o, senza profilo, «Riferimento: 128 bit»; l'indicatore cambia colore sotto questo riferimento.

Un computer quantistico dimezza l'entropia utile di un segreto estratto a caso (algoritmo di
Grover). Per questo il profilo «Longue durée» punta a 256 bit: in questo caso ne conserva 128.
Per la scelta di una password principale, che bisogna ricordare, vedere
[Scegliere una password principale](../guides/mot-de-passe-maitre.md).

## Nell'estensione del browser { #dans-lextension-de-navigateur }

La finestra dell'estensione ha un proprio generatore, più semplice: «Lunghezza» da 8 a 128 (20 per
impostazione predefinita), casella «Simboli», pulsante **Genera**, e **Usa su questa pagina** per compilare il campo della nuova password. Non ha né modalità né
profili. Vedere [Compilare e salvare nel browser](navigateur.md).

## Da riga di comando { #en-ligne-de-commande }

```sh
hirzla gen                                   # 24 caratteri, copiati
hirzla gen 32 --sans-symboles
hirzla gen 8 --mode phrase --separateur . --majuscule
hirzla gen 8 --mode pin --sans-suite
hirzla gen --modele "Aa-9999-aaa-AA"
hirzla gen --profil longue-duree
```

L'entropia compare sull'output di errore. Vedere
[Segreti, TOTP, connessioni, generatore](../cli/secrets.md) e
l'[ADR 0068](https://github.com/Phdhebde/Hirzla/blob/main/docs/adr/0068-generateur-de-mots-de-passe.md)
(in francese).
