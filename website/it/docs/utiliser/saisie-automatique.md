---
title: Digitazione automatica nelle applicazioni
description: Far digitare a Hirzla un nome utente o una password in un'altra applicazione, su Windows, macOS o Linux X11, senza mai premere Invio.
---

# Digitazione automatica nelle applicazioni

Hirzla può digitare da tastiera, al posto Suo, il nome utente o la password di un segreto in
un'altra applicazione: un client desktop, una console di amministrazione, una finestra di
accesso. Il valore non passa dagli appunti. Hirzla indica prima l'applicazione che lo riceverà,
e non preme mai Invio.

Funzione disponibile dalla versione 1.0.0 (ADR 0072), su **Windows** e su **Linux in sessione
X11**, e su **macOS** dalla versione 2.6.0.

## Sistemi supportati { #systemes-pris-en-charge }

| Sistema | Digitazione automatica |
| --- | --- |
| Windows | Sì |
| Linux, sessione X11 | Sì, se il server X ha l'estensione XTEST |
| Linux, sessione Wayland | No, nemmeno con XWayland: una sessione Wayland nasconde le sue finestre ai programmi X |
| macOS | Sì, dalla versione 2.6.0, con il consenso dell'utente, chiesto da macOS |

Su un sistema non supportato, il pulsante **Digita in un'applicazione…** non compare sulla scheda del segreto.

!!! info "Dalla versione 2.6.0"
    **macOS**: Hirzla scrive il valore nel campo, senza passare dalla tastiera. Una password va
    solo in un campo password; se non c'è, non viene digitato nulla. La prima volta macOS chiede
    se Hirzla può agire sull'applicazione: da macOS 27.3 solo per quella, prima per tutte.
    Accettare, poi ricominciare. Il consenso si revoca in **Impostazioni di Sistema › Privacy e
    sicurezza**. Un terminale riceve solo tasti, che macOS può rifiutare: in tal caso copiare il
    valore.

    **Browser**: l'avviso compare sempre e la casella «Non avvisarmi più» non viene proposta,
    perché Hirzla vede il browser, non l'indirizzo del sito. Verificarlo prima di digitare.
    L'estensione invece controlla l'indirizzo: preferirla per un sito web.

    **Ricerca rapida**: **Compila** (++ctrl+enter++, ++cmd+enter++ su macOS) digita il nome
    utente e la password nella finestra in cui si era. Per una pagina in due passaggi,
    scegliere il nome utente nell'avviso, confermare di persona, poi ricominciare con la
    password.

## Digitare in un'applicazione { #saisir-dans-une-application }

1. Nell'altra applicazione, posizionare il cursore nel campo desiderato.
2. Tornare in Hirzla, aprire la scheda del segreto e fare clic su **Saisir dans une
   application…**.
3. Sotto **Cosa digitare?**, scegliere il valore, poi fare clic su
   **Continua**.
4. La finestra di Hirzla si riduce a icona. L'applicazione che riprende la tastiera entro 3
   secondi viene individuata, poi Hirzla ritorna e mostra «Hirzla va saisir … de “ titre ” dans :»
   (*Hirzla digiterà … di «titolo» in:*) seguito dal nome dell'applicazione, dal suo percorso e
   dal titolo della sua finestra.
5. Verificare che sia proprio l'applicazione prevista, poi fare clic su **Digita**.
   Altrimenti, **Annulla**.
6. Hirzla digita il valore e annuncia «Saisi dans … Validez vous-même dans l'application.»
   (*Digitato in … Confermi Lei stesso nell'applicazione.*). Confermare nell'applicazione.

![Finestra Saisir dans une application: scelta del valore da digitare](/assets/captures/saisie-choix-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Finestra Saisir dans une application: scelta del valore da digitare](/assets/captures/saisie-choix-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

![Avviso che indica l'applicazione e la finestra che riceveranno il testo](/assets/captures/saisie-avertissement-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Avviso che indica l'applicazione e la finestra che riceveranno il testo](/assets/captures/saisie-avertissement-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Subito prima del primo tasto, Hirzla verifica ancora che la finestra che ha la tastiera sia la
stessa annunciata. Se è cambiata, non viene digitato nulla.

## Che cosa può essere digitato { #ce-qui-peut-etre-saisi }

| Tipo di segreto | Scelte proposte sotto «Cosa digitare?» |
| --- | --- |
| Password | «Il nome utente, Tab, poi la password», «La password», «Il nome utente», «Il contenuto o le note (una sola riga)» |
| Nota | «Il contenuto o le note (una sola riga)» |
| Chiave SSH | «La passphrase» |
| Codice TOTP | «Il nome utente» (il codice stesso non viene proposto) |
| Connessione SSH, connessione RDP, passkey | Nessuna: il pulsante non compare |

Vengono proposte solo le scelte il cui campo è compilato. Un segreto nel cestino non si può
digitare. Il valore digitato non può superare 4 096 caratteri né contenere caratteri di
controllo: una nota su più righe viene rifiutata.

!!! warning "Non ancora disponibile"
    Specificata (ADR 0072) ma non ancora implementata: la digitazione del codice TOTP monouso.
    Copiare il codice dalla scheda con **Copia il codice TOTP**.

## L'avviso e i terminali { #lavertissement-et-les-terminaux }

- Nell'avviso, la casella **Non avvisarmi più per questa applicazione** salta questo passaggio la volta successiva: Hirzla digita non appena
  l'applicazione viene individuata. L'elenco di queste applicazioni è specifico della
  postazione. Lo si gestisce in **Réglages › Général › Sur ce poste › Applications sans
  avertissement de saisie** (*Impostazioni › Generale › Su questa postazione › Applicazioni
  senza avviso di digitazione*: **Avvisa di nuovo**, *Avvisa di nuovo*, **Avertir de nouveau
  pour toutes**, *Avvisa di nuovo per tutte*). Vedere [Impostazioni](reglages.md).
- Per un terminale o una console (PowerShell, `cmd`, GNOME Terminal, Konsole, kitty…), l'avviso
  compare sempre, con la dicitura «È un terminale: ciò che vi viene digitato può restare nella cronologia dei comandi.» La casella non viene proposta.

## Limitazioni { #limites }

!!! warning "Limitazione"
    Una volta digitato, il valore è visibile all'applicazione che lo riceve e a qualsiasi
    programma che osserva la tastiera, come una digitazione manuale. Il nome di un programma è
    un indizio, non una prova: un software malevolo può avere il nome di un programma noto.
    Hirzla non preme mai Invio: un campo selezionato per errore non conferma nulla da sé.

Da riga di comando, la digitazione automatica non esiste: la CLI copia negli appunti. Vedere
[Segreti da riga di comando](../cli/secrets.md).
