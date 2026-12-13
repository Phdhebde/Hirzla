---
title: Scegliere una password principale
description: "Scegliere una password principale solida per il gestore di password: passphrase casuale, generatore, Argon2id, kit di recupero."
---

# Scegliere una password principale

La password principale è la chiave della Sua cassaforte Hirzla. La scelta migliore è una
**passphrase di almeno sei parole estratte a caso** da un generatore, imparata a memoria, non
usata da nessun'altra parte e affiancata da un **kit di recupero** nel caso la dimenticasse.
Questa pagina spiega perché, e come procedere con Hirzla.

## Perché è così importante { #pourquoi-il-compte-autant }

La Sua cassaforte è un file cifrato sulla Sua postazione. Chi ne ottiene una copia (furto del
computer, backup custodito male, software dannoso) può provare password su quella copia tutte
le volte che vuole, senza passare da Hirzla.

Hirzla rallenta ogni tentativo, ma non può compensare una password facile da indovinare:

- **Argon2id.** La password principale passa attraverso Argon2id, una funzione volutamente
  lenta e onerosa in termini di memoria. Alla creazione della cassaforte, Hirzla la calibra
  sulla Sua postazione in modo che una derivazione richieda circa un secondo, con un massimo
  di 1 GiB di memoria (64 MiB come minimo). Un attaccante paga questo costo a ogni tentativo.
- **Attesa dopo i fallimenti.** Dopo tre tentativi falliti, il nucleo impone un'attesa
  crescente, fino a 300 secondi. Questa protezione vale solo per i tentativi effettuati
  tramite Hirzla, non per una copia rubata del file.

!!! warning "Limitazione"
    Senza [cassaforte legata alla postazione](../utiliser/deverrouillage.md), una copia del file
    della cassaforte è protetta solo da Argon2id e dalla robustezza della Sua password
    principale. La cassaforte legata alla postazione, che combina la password con il chip del
    computer, oggi esiste solo su macOS e da riga di comando (`hirzla methods bind`).

## Le buone abitudini { #les-bons-reflexes }

1. **La estragga a caso.** Una password inventata da Lei segue abitudini (nome, data,
   citazione, sostituzione di lettere con cifre) che gli strumenti di attacco conoscono. Il
   caso di un generatore non ne ha.
2. **Preferisca una passphrase.** Più parole comuni, separate, si ricordano e si digitano
   meglio di una sequenza di simboli di pari robustezza.
3. **Punti sulla lunghezza.** Ogni parola in più moltiplica il lavoro dell'attaccante. Hirzla
   richiede almeno 12 caratteri; una frase di sei parole li supera ampiamente.
4. **Non la riutilizzi mai.** La password principale serve solo a Hirzla: non alla Sua
   sessione, non alla Sua posta, non a un vecchio gestore.
5. **Non la conservi su un computer.** Né in un file, né in un altro gestore, né in una nota
   del telefono.
6. **Preveda la dimenticanza** con un kit di recupero (vedere più avanti), piuttosto che con un
   foglietto incollato sotto la tastiera.

## Generare una passphrase con Hirzla { #generer-une-phrase-de-passe-avec-hirzla }

Il generatore di Hirzla ha una modalità **Phrase de passe** (*Passphrase*) che estrae parole da
un elenco francese di 2 048 parole incluso nel software. Ogni parola estratta in modo uniforme
tra 2 048 apporta 11 bit di entropia; l'indicatore del generatore mostra il totale, rispetto a
una ricerca classica e rispetto a una ricerca quantistica.

### Prima di creare la cassaforte: la riga di comando { #avant-de-creer-le-coffre-la-ligne-de-commande }

Il generatore funziona senza cassaforte. In un terminale:

```sh
hirzla gen --mode phrase 7 --stdout
```

- `7` è il numero di parole (6 per impostazione predefinita, da 3 a 32);
- `--separateur C` cambia il separatore (trattino per impostazione predefinita);
- `--chiffres N` aggiunge un numero di N cifre (da 0 a 4);
- `--majuscule` mette una maiuscola all'inizio di ogni parola.

L'entropia viene scritta sullo standard error. Senza `--stdout`, la frase va negli appunti,
cancellati dopo l'intervallo impostato.

### Per cambiare password principale: l'applicazione { #pour-changer-de-mot-de-passe-maitre-lapplication }

1. Sblocchi la Sua cassaforte, poi apra **Générateur** (*Generatore*) nella barra a sinistra
   (++ctrl+g++).
2. Scelga la modalità **Phrase de passe**.
3. Regoli **Nombre de mots (3 à 32)** (*Numero di parole (da 3 a 32)*), **Séparateur**
   (*Separatore*), **Chiffres ajoutés (0 à 4)** (*Cifre aggiunte (da 0 a 4)*) e, se lo
   desidera, **Majuscule au début de chaque mot** (*Maiuscola all'inizio di ogni parola*).
4. Faccia clic su **Générer** (*Genera*) finché non ottiene una frase che pensa di poter
   ricordare. Non la modifichi a mano: le toglierebbe casualità.
5. Vada in Réglages › Sécurité › Mot de passe maître, inserisca il **Mot de passe actuel**
   (*Password attuale*), la nuova frase e la sua **Confirmation** (*Conferma*), poi faccia clic
   su **Changer le mot de passe** (*Cambia la password*).

![Generatore di Hirzla in modalità passphrase, con l'indicatore di entropia](/assets/captures/generateur-phrase-de-passe-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Generatore di Hirzla in modalità passphrase, con l'indicatore di entropia](/assets/captures/generateur-phrase-de-passe-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Cambiare la password principale non cifra di nuovo i Suoi segreti: il nucleo sigilla di nuovo
la chiave della cassaforte con la nuova password, e quella vecchia non sblocca più la
cassaforte.

## Ricordarla { #le-retenir }

- La digiti più volte al giorno durante la prima settimana: blocchi la cassaforte
  (++ctrl+l++) e la sblocchi di nuovo.
- Immagini una scena che collega le parole nel loro ordine.
- Ne conservi una copia cartacea provvisoria in un luogo sicuro, poi la distrugga quando la
  conosce, una volta creato il kit di recupero.

## Prevedere la dimenticanza: il kit di recupero { #prevoir-loubli-le-kit-de-recouvrement }

Nessuno può reimpostare la Sua password principale: non è memorizzata da nessuna parte, e la
modalità Self non ha un server. Il **kit di recupero** è l'unico rimedio.

Il kit divide una chiave di emergenza in più frammenti (file `.hirzla-part`); un numero minimo di
essi sblocca la cassaforte e impone una nuova password principale. Alla creazione della
cassaforte, Hirzla propone 3 frammenti di cui 2 sono sufficienti; in Réglages › Sécurité › Kit de
recouvrement, si sceglie da 2 a 16 frammenti.

Affidi ciascun frammento a una persona o a un luogo diverso (chiavetta USB, cassaforte fisica),
poi cancelli i file dalla cartella in cui Hirzla li ha scritti. Dettagli:
[Kit di recupero e password principale](../utiliser/recouvrement.md).

## E Windows Hello, Touch ID, una chiave FIDO2? { #et-windows-hello-touch-id-une-cle-fido2 }

Questi metodi sbloccano la cassaforte più rapidamente nell'uso quotidiano, ma **non
sostituiscono** la password principale: questa resta sempre valida, ed è la protezione di una
copia del file. Windows Hello e Touch ID si basano su algoritmi classici e sono disattivati per
impostazione predefinita. Vedere [Bloccare e sbloccare](../utiliser/deverrouillage.md).

## Vedere anche { #voir-aussi }

- [Crittografia post-quantistica](../securite/cryptographie.md), per i dettagli su Argon2id
- [Modello di minaccia e limiti](../securite/modele-de-menace.md)
