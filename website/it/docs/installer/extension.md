---
title: Installare l'estensione del browser
description: Installare l'estensione del gestore di password Hirzla in Firefox, Chrome, Edge o Brave, e dichiarare a mano l'host nativo che la collega alla cassaforte.
---

# Installare l'estensione del browser

L'estensione Hirzla compila le Sue credenziali e propone le Sue passkey in Firefox (128 e
successivi) e nei browser Chromium (Chrome, Chromium, Edge, Brave, versione 121 e successive).
Non è pubblicata in nessuno store: la si carica dal file `hirzla-extension-2.2.0.zip`, poi si
dichiara a mano l'**host nativo**, il piccolo programma `hirzla-native-host` che la collega al
nucleo.

L'installazione si svolge in tre passaggi: caricare l'estensione, dichiarare l'host nativo,
verificare. Hirzla deve essere già installato sulla postazione ([Windows](windows.md),
[macOS](macos.md) o [Linux](linux.md)).

!!! warning "Limitazione"
    Nessun programma di installazione (MSI, `.pkg`, deb, rpm) dichiara l'host nativo, non
    esiste un pacchetto Firefox firmato da Mozilla, e l'estensione non è né sul Chrome Web
    Store né su addons.mozilla.org. In Firefox, l'estensione è un componente aggiuntivo
    temporaneo, da ricaricare dopo ogni riavvio del browser.

## 1. Caricare l'estensione { #1-charger-lextension }

Decomprima `hirzla-extension-2.2.0.zip` in una cartella che conserverà (per esempio
`~/hirzla-extension`). Il file `manifest.json` si trova nella radice di questa cartella.

=== "Firefox"

    1. Apra `about:debugging`, poi **Questo Firefox**.
    2. Faccia clic su **Carica componente aggiuntivo temporaneo…** e scelga il file
       `manifest.json` della cartella.

    L'identificativo dell'estensione è fisso: `extension@hirzla.invalid`. Il componente
    aggiuntivo scompare alla chiusura di Firefox: ripeta questi due passaggi a ogni riavvio.

=== "Chrome, Chromium, Edge, Brave"

    1. Apra `chrome://extensions` (`edge://extensions` in Edge, `brave://extensions` in
       Brave) e attivi la **Modalità sviluppatore**.
    2. Faccia clic su **Carica estensione non pacchettizzata** (**Carica decompressa** in Edge)
       e scelga la cartella.
    3. Annoti l'**ID** mostrato sotto il nome dell'estensione (32 lettere): serve al passaggio
       successivo.

    L'ID dipende dalla posizione della cartella. Se sposta la cartella, o se la installa su
    un'altra postazione, l'ID cambia: ripeta il passaggio 2 con il nuovo ID. Chrome segnala
    una chiave `browser_specific_settings` sconosciuta: è propria di Firefox e non ha effetto.

## 2. Dichiarare l'host nativo { #2-declarer-lhote-natif }

Il browser avvia `hirzla-native-host` in base a un piccolo file JSON, il **manifesto
dell'host**, che deve chiamarsi `hirzla.native_host.json`.

### Scrivere il manifesto { #ecrire-le-manifeste }

Parta dal modello corrispondente al Suo browser. I modelli si trovano nella cartella
`native-host-manifests/` dell'archivio della riga di comando Linux, e nel repository:
[`firefox.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/firefox.json),
[`chromium.json`](https://github.com/Phdhebde/Hirzla/blob/main/apps/extension/native-host-manifests/chromium.json).

1. Sostituisca `path` con il percorso assoluto dell'host nativo:

    | Installazione | Percorso di `hirzla-native-host` |
    | --- | --- |
    | Windows (MSI) | `C:\\Program Files\\Hirzla\\hirzla-native-host.exe` (barre rovesciate raddoppiate nel JSON) |
    | macOS (`.pkg` o Homebrew) | `/Applications/Hirzla.app/Contents/MacOS/hirzla-native-host` |
    | Linux (deb, rpm) | `/usr/bin/hirzla-native-host` |
    | Linux (archivio) | La cartella in cui lo ha decompresso, per esempio `/opt/hirzla/hirzla-native-host` |

2. Per un browser Chromium, sostituisca `IDENTIFIANT_DE_L_EXTENSION` con l'ID annotato al
   passaggio 1.
3. Non cambi il nome `hirzla.native_host`: è quello che l'estensione richiama.

Esempio per Chrome su Linux:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "/usr/bin/hirzla-native-host",
  "type": "stdio",
  "allowed_origins": ["chrome-extension://abcdefghijklmnopabcdefghijklmnop/"]
}
```

Esempio per Firefox su Windows:

```json
{
  "name": "hirzla.native_host",
  "description": "Hirzla : hôte de messagerie native de l'extension",
  "path": "C:\\Program Files\\Hirzla\\hirzla-native-host.exe",
  "type": "stdio",
  "allowed_extensions": ["extension@hirzla.invalid"]
}
```

L'host nativo deve restare nella stessa cartella di `hirzla-core`: il nucleo lo accetta solo
accanto a sé. Non lo copi altrove.

### Collocare il manifesto { #placer-le-manifeste }

=== "Linux"

    Copi `hirzla.native_host.json` nella cartella del Suo browser. La cartella «per tutta la
    postazione» richiede i diritti di amministratore.

    | Browser | Per il Suo account | Per tutta la postazione |
    | --- | --- | --- |
    | Firefox | `~/.mozilla/native-messaging-hosts/` | `/usr/lib/mozilla/native-messaging-hosts/` o `/usr/lib64/mozilla/native-messaging-hosts/` |
    | Chrome | `~/.config/google-chrome/NativeMessagingHosts/` | `/etc/opt/chrome/native-messaging-hosts/` |
    | Chromium | `~/.config/chromium/NativeMessagingHosts/` | `/etc/chromium/native-messaging-hosts/` |
    | Edge | `~/.config/microsoft-edge/NativeMessagingHosts/` | `/etc/opt/edge/native-messaging-hosts/` |
    | Brave | `~/.config/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Per esempio, per Firefox:

    ```sh
    mkdir -p ~/.mozilla/native-messaging-hosts
    cp hirzla.native_host.json ~/.mozilla/native-messaging-hosts/
    ```

    Un browser installato tramite **Snap** o **Flatpak** è isolato: Chromium non riesce ad
    avviarvi l'host nativo, e Firefox in Snap ci riesce solo in alcune versioni, tramite il
    portale del desktop. Preferisca un browser installato con il pacchetto del sistema.

=== "macOS"

    Copi `hirzla.native_host.json` nella cartella del Suo browser:

    | Browser | Per il Suo account | Per tutta la postazione |
    | --- | --- | --- |
    | Firefox | `~/Library/Application Support/Mozilla/NativeMessagingHosts/` | `/Library/Application Support/Mozilla/NativeMessagingHosts/` |
    | Chrome | `~/Library/Application Support/Google/Chrome/NativeMessagingHosts/` | `/Library/Google/Chrome/NativeMessagingHosts/` |
    | Chromium | `~/Library/Application Support/Chromium/NativeMessagingHosts/` | `/Library/Application Support/Chromium/NativeMessagingHosts/` |
    | Edge | `~/Library/Application Support/Microsoft Edge/NativeMessagingHosts/` | `/Library/Microsoft/Edge/NativeMessagingHosts/` |
    | Brave | `~/Library/Application Support/BraveSoftware/Brave-Browser/NativeMessagingHosts/` | |

    Per esempio, per Chrome:

    ```sh
    mkdir -p ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts
    cp hirzla.native_host.json ~/Library/Application\ Support/Google/Chrome/NativeMessagingHosts/
    ```

=== "Windows"

    Su Windows, il browser trova il manifesto tramite una chiave di registro.

    1. Salvi `hirzla.native_host.json` in una cartella che Le appartiene, per esempio
       `%LOCALAPPDATA%\Hirzla\`.
    2. Crei la chiave di registro del Suo browser. Il suo **valore predefinito** è il percorso
       completo del manifesto. In `HKEY_CURRENT_USER` (`HKCU`) per il Suo account, in
       `HKEY_LOCAL_MACHINE` (`HKLM`) per tutta la postazione.

    | Browser | Chiave |
    | --- | --- |
    | Firefox | `HKCU\Software\Mozilla\NativeMessagingHosts\hirzla.native_host` |
    | Chrome | `HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host` |
    | Chromium | `HKCU\Software\Chromium\NativeMessagingHosts\hirzla.native_host` |
    | Edge | `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\hirzla.native_host` |
    | Brave | `HKCU\Software\BraveSoftware\Brave-Browser\NativeMessagingHosts\hirzla.native_host` |

    Per esempio, per Chrome, in un prompt dei comandi:

    ```bat
    reg add "HKCU\Software\Google\Chrome\NativeMessagingHosts\hirzla.native_host" /ve /t REG_SZ /d "%LOCALAPPDATA%\Hirzla\hirzla.native_host.json" /f
    ```

    È sufficiente una chiave in una delle due viste del registro (64 o 32 bit).

Riavvii il browser dopo aver collocato il manifesto. In Firefox, ricarichi poi il componente
aggiuntivo temporaneo (passaggio 1).

## 3. Verificare { #3-verifier }

1. Sblocchi la cassaforte con l'applicazione (oppure `hirzla unlock`). L'estensione non sblocca
   mai la cassaforte da sé.
2. Vada su una pagina `https` le cui credenziali sono registrate in Hirzla con il relativo
   indirizzo esatto.
3. Faccia clic sull'icona di Hirzla nella barra degli strumenti, oppure prema
   ++alt+shift+h++. La finestra dell'estensione indica «Ouvert» (*Sbloccata*) e propone un
   pulsante **Remplir** (*Compila*) per ciascuna credenziale.

| Messaggio | Causa e rimedio |
| --- | --- |
| «L'hôte Hirzla n'est pas installé pour ce navigateur…» (*L'host Hirzla non è installato per questo browser…*) | Il manifesto non viene trovato, il suo nome non è `hirzla.native_host.json`, oppure l'ID dell'estensione non corrisponde (Chromium). Riprenda il passaggio 2 |
| «Le noyau Hirzla n'est pas démarré…» (*Il nucleo Hirzla non è avviato…*) | Apra Hirzla o esegua `hirzla unlock` |
| «Le coffre est verrouillé…» (*La cassaforte è bloccata…*) | Sblocchi la cassaforte nell'applicazione, poi riapra la finestra dell'estensione |
| «Hirzla ne remplit que les pages servies en https.» (*Hirzla compila solo le pagine servite in https.*) | La pagina è in `http`: Hirzla si rifiuta di compilarla |
| «Aucun identifiant enregistré pour ce site exact.» (*Nessuna credenziale registrata per questo sito esatto.*) | L'indirizzo registrato è diverso dalla pagina (sottodominio, `www.`): corregga gli indirizzi web del segreto nell'applicazione |

L'uso è descritto in [Compilare e salvare nel browser](../utiliser/navigateur.md), le passkey
in [Passkey](../utiliser/cles-d-acces.md).

## Aggiornare l'estensione { #mettre-a-jour-lextension }

A ogni nuova versione di Hirzla, scarichi il nuovo zip, sostituisca il contenuto della cartella
dell'estensione, poi la ricarichi (pulsante di ricaricamento in `chrome://extensions`, oppure
nuovo caricamento temporaneo in Firefox). Conservi la stessa cartella affinché l'ID Chromium
non cambi. Il manifesto dell'host resta valido finché il percorso di `hirzla-native-host` non
cambia.

## Rimuovere l'estensione { #retirer-lextension }

La rimuova dalla pagina delle estensioni del browser, poi elimini il file
`hirzla.native_host.json` (o la chiave di registro su Windows). La disinstallazione di Hirzla
non li rimuove.
