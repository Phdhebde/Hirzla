---
title: Scorciatoie da tastiera
description: "Tutte le scorciatoie da tastiera di Hirzla: palette Ctrl+K, ricerca, nuovo segreto, blocco, generatore, elenco ed estensione del browser."
---

# Scorciatoie da tastiera

!!! info "Dalla versione 2.6.0"

    L'applicazione desktop ha una nuova presentazione: una barra laterale mostra gli armadietti, le
    loro cartelle, il cestino e le impostazioni, e la scheda ha un solo pulsante principale. Le
    schermate e parte dei testi e delle scorciatoie di questa pagina mostrano ancora la precedente.

Hirzla si può usare da tastiera. Questa pagina elenca le scorciatoie dell'applicazione desktop
2.3.0 e quella dell'estensione del browser. Su macOS, ++cmd++ sostituisce ++ctrl++.

## Cassaforte sbloccata { #coffre-ouvert }

Queste scorciatoie valgono quando la cassaforte è sbloccata e non è visualizzata alcuna finestra
di dialogo.

| Scorciatoia | Effetto |
| --- | --- |
| ++ctrl+k++ | Apre la palette «Cerca un segreto o un'azione» |
| ++ctrl+f++ | Mostra l'elenco e posiziona il cursore in «Filtra l'elenco» |
| ++ctrl+n++ | Apre «Nuovo segreto» |
| ++ctrl+l++ | Blocca la cassaforte |
| ++ctrl+g++ | Apre il generatore |

## Ricerca { #recherche }

| Scorciatoia | Effetto |
| --- | --- |
| ++escape++ | Svuota la ricerca |
| ++arrow-down++ | Passa dalla ricerca all'elenco |

Digitare nella ricerca da un'altra vista mostra l'elenco filtrato.

## Elenco dei segreti { #liste-des-secrets }

| Scorciatoia | Effetto |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Segreto precedente, segreto successivo |
| ++home++ | Primo segreto |
| ++end++ | Ultimo segreto |
| ++enter++ | Passa alla scheda del segreto selezionato |

## Palette { #palette }

| Scorciatoia | Effetto |
| --- | --- |
| ++arrow-up++, ++arrow-down++ | Seleziona un risultato |
| ++enter++ | Apre il segreto, o avvia l'azione |
| ++ctrl+enter++ | Copia la password del segreto selezionato |
| ++escape++ | Chiude la palette |

## Scheda, finestre di dialogo e impostazioni { #fiche-dialogues-et-reglages }

| Scorciatoia | Effetto |
| --- | --- |
| ++escape++ (menu **⋯** aperto) | Chiude il menu «Altre azioni» |
| ++escape++ (finestra di dialogo aperta) | Chiude la finestra di dialogo senza salvare |
| ++arrow-left++, ++arrow-right++ (schede di **Impostazioni**, *Impostazioni*) | Passa da una scheda all'altra: Generale, Sicurezza, Dati |
| ++tab++ | Passa al campo o al pulsante successivo |

## Estensione del browser { #extension-de-navigateur }

| Scorciatoia | Effetto |
| --- | --- |
| ++alt+shift+h++ | «Apri Hirzla su questa pagina»: apre la finestra dell'estensione |

Il browser permette di cambiare questa scorciatoia: in Firefox, in `about:addons`, menu
dell'ingranaggio; in Chrome, Edge e Brave, in `chrome://extensions/shortcuts`.

## Da un'altra applicazione { #depuis-une-autre-application }

!!! info "Dalla versione 2.6.0"

    La **ricerca rapida** apre una piccola finestra di ricerca da qualsiasi applicazione, con
    ++alt+shift+space++ (++option+shift+space++ su macOS). ++enter++ copia la password, la
    finestra scompare e si torna al proprio lavoro; ++escape++ la nasconde.

    Sotto i risultati, dei pulsanti aprono il sito o copiano il nome utente o il codice TOTP.

    **Compila** (++ctrl+enter++, ++cmd+enter++ su macOS) digita il nome utente, Tab e la password
    nella finestra in cui si era, senza mai premere Invio. Portare prima il cursore nel campo del
    nome utente. Vedere [Digitazione automatica](saisie-automatique.md).

    Se la finestra principale di Hirzla è aperta altrove, si chiude; se vi è un inserimento in
    corso, la scorciatoia riporta a quella finestra.

    È disattivata per impostazione predefinita. Attivarla o cambiarne i tasti in **Impostazioni ›
    Generale › Ricerca rapida con una scorciatoia di sistema**, poi premerli: «Funziona» appare
    quando Hirzla li riceve. Hirzla deve essere in esecuzione, con la finestra aperta o chiusa.
    Wayland non permette a un'applicazione di ascoltare una scorciatoia di questo tipo.

## Che cosa non ha una scorciatoia { #ce-qui-na-pas-de-raccourci }

A parte la ricerca rapida, nessuna scorciatoia globale del sistema apre Hirzla o digita un segreto da un'altra applicazione:
usare l'icona dell'area di notifica, o **Digita in un'applicazione…** sulla scheda (vedere [Digitazione automatica](saisie-automatique.md)). Hirzla
non aggiunge menu contestuali, tranne nei campi di testo.
