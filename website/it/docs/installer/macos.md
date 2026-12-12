---
title: Installare Hirzla su macOS
description: "Installare il gestore di password Hirzla su un Mac Apple Silicon (macOS 11 e successivi): pacchetto .pkg, avviso Gatekeeper, Homebrew."
---

# Installare Hirzla su macOS

Hirzla si installa su un Mac **Apple Silicon** (M1 e successivi) con macOS 11 o più recente,
tramite il pacchetto `Hirzla_2.2.0_aarch64.pkg` o tramite Homebrew. Il pacchetto non è firmato
da un account Apple Developer: Gatekeeper si rifiuta quindi di aprirlo al primo tentativo, ed
è necessario autorizzarlo nelle Impostazioni di Sistema.

!!! warning "Limitazione"
    I Mac con processore Intel non sono supportati: nessun file pubblicato è destinato a loro.
    Non esiste nemmeno un'immagine disco (`.dmg`): solo il pacchetto `.pkg` installa Hirzla
    correttamente.

## Con il pacchetto `.pkg` { #avec-le-paquet-pkg }

1. Scarichi `Hirzla_2.2.0_aarch64.pkg` e `SHA256SUMS`, poi verifichi il checksum
   ([Scaricare](index.md#verifier-le-fichier-telecharge)).
2. Faccia doppio clic sul pacchetto. macOS indica che non può verificare lo sviluppatore.
   Faccia clic su **OK**, e non su **Sposta nel Cestino**.
3. Apra **Impostazioni di Sistema › Privacy e sicurezza**. Nella sezione **Sicurezza**, in
   corrispondenza del messaggio che cita il pacchetto Hirzla, faccia clic su **Apri comunque**,
   poi confermi con la password della Sua sessione.
4. Avvii di nuovo il pacchetto e segua la procedura guidata. Viene richiesta la password di
   amministratore.
5. Avvii **Hirzla** dalla cartella Applicazioni o dal Launchpad. Se macOS chiede la stessa
   autorizzazione al primo avvio, ripeta il passaggio 3 per l'applicazione.

Nelle versioni recenti di macOS, il clic destro › **Apri** non basta più a superare l'avviso:
usi le Impostazioni di Sistema come indicato sopra.

Può anche installare il pacchetto dal Terminale, il che evita l'avviso:

```sh
sudo installer -pkg Hirzla_2.2.0_aarch64.pkg -target /
```

!!! warning "Limitazione"
    Il pacchetto e l'applicazione hanno solo una firma «ad hoc», senza account Apple Developer
    (ADR 0063). Hirzla verifica da sé i propri eseguibili: il nucleo controlla il manifesto
    firmato con la chiave dell'editore, e ciascun client controlla il nucleo.

## Con Homebrew { #avec-homebrew }

Lo stesso pacchetto `.pkg` è offerto da un cask, aggiornato a ogni versione pubblicata dalla
1.1.1:

```sh
brew tap hirzla/hirzla
brew install --cask hirzla
```

Viene richiesta la password di amministratore, perché il cask avvia il pacchetto `.pkg`. Se
Homebrew si rifiuta di usare questo tap di terze parti, lo approvi come indicato: la
documentazione del progetto cita a questo scopo `brew trust hirzla/hirzla`.

Il cask verifica il checksum SHA-256 del pacchetto, ripreso da `SHA256SUMS` al momento della
pubblicazione. Non verifica né la provenienza Sigstore né il manifesto firmato: per una
postazione sensibile, esegua prima sul pacchetto le verifiche di
[Verificare un download](../securite/verifier.md).

## Che cosa installa il pacchetto { #ce-que-le-paquet-installe }

| Elemento | Posizione |
| --- | --- |
| Applicazione | `/Applications/Hirzla.app` |
| Eseguibili (`hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host`) | `/Applications/Hirzla.app/Contents/MacOS/` |
| Manifesto degli eseguibili | `/Library/Application Support/Hirzla/hirzla-clients.manifest` |
| La Sua cassaforte, creata al primo avvio | `~/Library/Application Support/Hirzla/coffre.hirzla` |

Il manifesto viene installato fuori dall'applicazione, in una cartella riservata
all'amministratore (ADR 0065). Per questo una copia di `Hirzla.app` trascinata altrove non si
avvia: reinstalli tramite il pacchetto.

## Primo avvio { #premier-lancement }

L'applicazione avvia il nucleo, poi mostra la schermata **Bienvenue dans Hirzla**
(*Benvenuto in Hirzla*). Faccia clic su **Créer mon coffre** (*Crea la mia cassaforte*) e
scelga la Sua password principale.

![Passaggio «Choisissez votre mot de passe maître» della creazione della cassaforte, con i criteri «Au moins 12 caractères» e «Les deux saisies sont identiques»](/assets/captures/creation-du-coffre-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Passaggio «Choisissez votre mot de passe maître» della creazione della cassaforte, con i criteri «Au moins 12 caractères» e «Les deux saisies sont identiques»](/assets/captures/creation-du-coffre-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

Il seguito è descritto in [Primi passi](../utiliser/index.md).

## Touch ID e Secure Enclave { #touch-id-et-secure-enclave }

Una volta creata la cassaforte, può sbloccarla con Touch ID o con una chiave di sicurezza
FIDO2 (**Réglages › Sécurité › Déverrouillage** (*Impostazioni › Sicurezza › Sblocco*)).
Touch ID si basa su una crittografia classica: è disattivato per impostazione predefinita e si
autorizza dopo un avviso. La cassaforte legata alla Secure Enclave del Mac esiste solo da riga
di comando (`hirzla methods bind`). Vedere [Bloccare e sbloccare](../utiliser/deverrouillage.md).

!!! warning "Limitazione"
    La compilazione automatica in un'altra applicazione non è disponibile su macOS.

## Riga di comando { #ligne-de-commande }

`hirzla` si trova in `/Applications/Hirzla.app/Contents/MacOS/`, fuori dal `PATH`. Il cask
Homebrew crea un collegamento `hirzla` nella cartella di Homebrew. Senza Homebrew, crei Lei
stesso il collegamento:

```sh
sudo mkdir -p /usr/local/bin
sudo ln -s /Applications/Hirzla.app/Contents/MacOS/hirzla /usr/local/bin/hirzla
```

Un collegamento funziona: il comando cerca il nucleo accanto al proprio eseguibile reale.
Vedere [Riga di comando](../cli/index.md).

## Estensione del browser { #extension-de-navigateur }

Il pacchetto non dichiara l'host nativo dell'estensione: questo passaggio è manuale. Vedere
[Estensione del browser](extension.md).

## Disinstallare { #desinstaller }

Vedere [Disinstallare Hirzla](desinstaller.md). La Sua cassaforte non viene eliminata dalla
disinstallazione.
