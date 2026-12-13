---
title: Generatore di password
description: Generare con Hirzla una password robusta, una passphrase in francese o un PIN, e leggerne l'entropia di fronte a una ricerca quantistica.
---

# Generatore di password

Il generatore di Hirzla estrae password, passphrase, valori pronunciabili, PIN o valori secondo un
modello. Ogni valore viene estratto in modo uniforme dal nucleo, a partire dalla casualità del
sistema, e l'indicatore mostra la sua entropia, anche di fronte a un computer quantistico. Per
impostazione predefinita, produce 24 caratteri, cioè più di 128 bit di entropia.

Lo si apre da **Générateur** (*Generatore*), nel riquadro di sinistra, o con ++ctrl+g++
(++cmd+g++ su macOS).

![Generatore in modalità Caractères, profilo Par défaut: valore, robustezza di 147 bit e impostazioni](/assets/captures/generateur-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generatore in modalità Caractères, profilo Par défaut: valore, robustezza di 147 bit e impostazioni](/assets/captures/generateur-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

## Generare e usare un valore { #generer-et-utiliser-une-valeur }

1. Scegliere una modalità in alto: **Caractères** (*Caratteri*), **Phrase de passe**
   (*Passphrase*), **Prononçable** (*Pronunciabile*), **Code PIN** (*PIN*) o **Modèle**
   (*Modello*).
2. Scegliere un profilo, o regolare le impostazioni: a ogni modifica viene estratto un nuovo
   valore.
3. Usare il valore:
    - **Générer** (*Genera*) ne estrae un altro;
    - **Copier** (*Copia*) lo copia, con svuotamento degli appunti allo scadere del tempo
      impostato (30 secondi per impostazione predefinita);
    - **Créer un secret avec** (*Crea un segreto con*) apre «Nouveau secret» (*Nuovo segreto*),
      con la password già compilata;
    - **Générer un lot de 10** (*Genera un lotto di 10*) mostra dieci valori, ciascuno con il suo
      pulsante di copia.

Nel valore visualizzato, le cifre e i simboli si distinguono dalle lettere per il colore. I valori
estratti vengono dimenticati quando si lascia la vista o quando la cassaforte si blocca.

### Dal modulo di un segreto { #depuis-le-formulaire-dun-secret }

In «Nouveau secret» o «Modifier le secret» (*Modifica il segreto*), il pulsante **Générer** del
campo password apre un generatore rapido (dalla versione 2.1.0): scegliere un profilo, poi
**Autre valeur** (*Altro valore*) o **Utiliser** (*Usa*). L'entropia del valore compare sotto.

## Le cinque modalità { #les-cinq-modes }

| Modalità | Impostazioni | Predefinito |
| --- | --- | --- |
| Caractères (*Caratteri*) | «Longueur» (*Lunghezza*) da 8 a 256; famiglie **Minuscules** (*Minuscole*), **Majuscules** (*Maiuscole*), **Chiffres** (*Cifre*), **Symboles** (*Simboli*), ciascuna con un numero minimo («Au moins», *Almeno*); «Symboles autorisés» (*Simboli consentiti*); «Caractères exclus» (*Caratteri esclusi*); regole | 24 caratteri, quattro famiglie |
| Phrase de passe (*Passphrase*) | «Nombre de mots (3 à 32)» (*Numero di parole, da 3 a 32*); «Séparateur» (*Separatore*): Tiret, Point, Tiret bas, Virgule, Espace (*trattino, punto, trattino basso, virgola, spazio*); «Chiffres ajoutés (0 à 4)» (*Cifre aggiunte, da 0 a 4*); «Majuscule au début de chaque mot» (*Maiuscola all'inizio di ogni parola*) | 6 parole, trattino, 1 cifra |
| Prononçable (*Pronunciabile*) | «Nombre de syllabes (4 à 128)» (*Numero di sillabe, da 4 a 128*); «Chiffres ajoutés (0 à 4)»; «Majuscule au début» (*Maiuscola all'inizio*); «Écarter les caractères qui se confondent» (*Escludi i caratteri che si confondono*) | 12 sillabe, 2 cifre |
| Code PIN (*PIN*) | «Nombre de chiffres (4 à 12)» (*Numero di cifre, da 4 a 12*); «Aucun chiffre répété à la suite» (*Nessuna cifra ripetuta di seguito*); «Aucune suite montante ou descendante» (*Nessuna sequenza crescente o decrescente*, 123, 987) | 6 cifre |
| Modèle (*Modello*) | Uno schema; «Symboles autorisés»; «Caractères exclus»; regole | `Aa-9999-aaa-AA` |

Le regole della modalità Caractères:

- «Écarter les caractères qui se confondent» (`0 O o`, `1 l I`);
- «Mêmes touches en AZERTY et en QWERTY» (*Stessi tasti in AZERTY e in QWERTY*, solo lettere),
  utile per digitare da tastiera su una postazione sconosciuta;
- «Commencer par une lettre» (*Inizia con una lettera*);
- «Aucun caractère répété à la suite» (*Nessun carattere ripetuto di seguito*).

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
profilo viene allora deselezionato). Il generatore si apre su «Par défaut» (*Predefinito*).

| Profilo | Impostazioni | Obiettivo |
| --- | --- | --- |
| Par défaut (*Predefinito*) | 24 caratteri, almeno 2 di ogni famiglia, simboli `!#$%&*+-=?@^_`, senza caratteri che si confondono, senza ripetizioni, inizia con una lettera | 128 bit |
| Longue durée, 256 bits (*Lunga durata, 256 bit*) | 40 caratteri, almeno 1 di ogni famiglia | 256 bit |
| Site capricieux (*Sito esigente*) | 16 caratteri, simboli `-_!`, senza ripetizioni, inizia con una lettera | 80 bit |
| Wi-Fi, sans ambiguïté (*Wi-Fi, senza ambiguità*) | 20 caratteri, senza simboli, senza caratteri che si confondono | 80 bit |
| Compte de service (*Account di servizio*) | 32 caratteri, simboli `-_.+=^~`, senza ripetizioni | 128 bit |

## Leggere l'entropia { #lire-lentropie }

La scheda **Robustesse** (*Robustezza*) indica l'entropia del valore estratto, in bit, una volta
applicate le regole:

| Riga | Significato |
| --- | --- |
| Tirages possibles (*Estrazioni possibili*) | La dimensione dell'insieme di partenza: per esempio «70 caractères, 24 positions» (*70 caratteri, 24 posizioni*) |
| Face à une recherche classique (*Di fronte a una ricerca classica*) | L'entropia completa |
| Face à une recherche quantique (Grover) (*Di fronte a una ricerca quantistica*) | Circa la metà |

L'indicatore va da 0 a 256 bit. Il suo riferimento segna l'obiettivo del profilo («Objectif du
profil : 128 bits», *Obiettivo del profilo: 128 bit*) o, senza profilo, «Repère : 128 bits»
(*Riferimento: 128 bit*); l'indicatore cambia colore sotto questo riferimento.

Un computer quantistico dimezza l'entropia utile di un segreto estratto a caso (algoritmo di
Grover). Per questo il profilo «Longue durée» punta a 256 bit: in questo caso ne conserva 128.
Per la scelta di una password principale, che bisogna ricordare, vedere
[Scegliere una password principale](../guides/mot-de-passe-maitre.md).

## Nell'estensione del browser { #dans-lextension-de-navigateur }

La finestra dell'estensione ha un proprio generatore, più semplice: «Longueur» da 8 a 128 (20 per
impostazione predefinita), casella «Symboles», pulsante **Générer**, e **Utiliser sur cette page**
(*Usa in questa pagina*) per compilare il campo della nuova password. Non ha né modalità né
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
