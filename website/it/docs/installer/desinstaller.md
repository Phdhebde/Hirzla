---
title: Disinstallare Hirzla
description: "Disinstallare il gestore di password Hirzla su Windows, macOS e Linux, e sapere che cosa resta: cassaforte, preferenze, host nativo."
---

# Disinstallare Hirzla

Disinstallare Hirzla rimuove gli eseguibili, ma **mai la Sua cassaforte**: il file cifrato
resta sulla postazione, insieme alle Sue preferenze. Questa pagina indica come disinstallare
su ciascun sistema, poi che cosa resta e dove.

## Prima di disinstallare { #avant-de-desinstaller }

- **Vuole conservare i Suoi segreti?** Faccia un backup del file della cassaforte (vedere la
  tabella più avanti) e conservi la password principale o il kit di recupero. Questo file si
  riapre con una nuova installazione di Hirzla.
- **Vuole cancellare la cassaforte da questa postazione?** La elimini prima
  dall'applicazione, **Réglages › Données › Supprimer ce coffre…** (*Impostazioni › Dati ›
  Elimina questa cassaforte…*) (oppure `hirzla coffres supprimer ALIAS`). Questa eliminazione
  rimuove anche le chiavi hardware dei suoi metodi di sblocco (Windows Hello, Touch ID), cosa
  che una semplice eliminazione del file non fa. Vedere
  [Eliminare una cassaforte](../utiliser/supprimer-un-coffre.md).
- **La Sua cassaforte è collegata a un server?** Il dispositivo resta registrato sul server e
  negli armadietti condivisi. Lo revochi da un altro dei Suoi dispositivi (**Serveur › Vos
  appareils** (*Server › I Suoi dispositivi*)) affinché gli armadietti cambino chiave. Vedere
  [I Suoi dispositivi](../equipe/appareils.md).

!!! warning "Limitazione"
    L'eliminazione di una cassaforte non sovrascrive il file: non garantisce la cancellazione
    fisica su un SSD o su un file system con journaling.

## Disinstallare { #desinstaller }

=== "Windows"

    1. Chiuda Hirzla (area di notifica › **Quitter** (*Esci*)).
    2. Apra **Impostazioni › App › App installate**, scelga **Hirzla**, poi **Disinstalla**.

    La cartella `C:\Program Files\Hirzla\` viene rimossa.

=== "macOS"

    Con Homebrew:

    ```sh
    brew uninstall --cask hirzla
    ```

    Senza Homebrew, non viene fornito alcun programma di disinstallazione. Rimuova
    l'applicazione, il manifesto e le ricevute del pacchetto:

    ```sh
    sudo rm -rf /Applications/Hirzla.app
    sudo rm "/Library/Application Support/Hirzla/hirzla-clients.manifest"
    sudo rmdir "/Library/Application Support/Hirzla"
    sudo pkgutil --forget app.hirzla.desktop.app
    sudo pkgutil --forget app.hirzla.desktop.manifest
    ```

    Se ha creato un collegamento `/usr/local/bin/hirzla`, elimini anche quello.

=== "Linux"

    ```sh
    sudo apt remove hirzla      # Debian, Ubuntu
    sudo dnf remove hirzla      # Fedora e distribuzioni rpm
    ```

    Per l'archivio della riga di comando, elimini la cartella in cui lo aveva decompresso.

## Che cosa resta sulla postazione { #ce-qui-reste-sur-le-poste }

Questi file appartengono al Suo account. Nessun programma di installazione li rimuove.

| Elemento | Windows | macOS | Linux |
| --- | --- | --- | --- |
| Cassaforte predefinita | `%APPDATA%\Hirzla\coffre.hirzla` | `~/Library/Application Support/Hirzla/coffre.hirzla` | `~/.local/share/hirzla/coffre.hirzla` |
| Casseforti aggiuntive (`coffre-….hirzla`) | Stessa cartella della cassaforte predefinita, salvo posizione scelta | Idem | Idem |
| Allegato della modalità Server (`….hirzla.serveur`) | Accanto a ogni cassaforte collegata a un server | Idem | Idem |
| Registro delle casseforti (file `coffres`, senza segreti) | `%APPDATA%\Hirzla\coffres` | `~/Library/Application Support/Hirzla/coffres` | `~/.config/hirzla/coffres` |
| Preferenze dell'applicazione (`preferences.json`) | `%APPDATA%\app.hirzla.desktop\` | `~/Library/Application Support/app.hirzla.desktop/` | `~/.config/app.hirzla.desktop/` |
| Manifesto dell'host nativo, se è stato installato | File scelto e chiave di registro `…\NativeMessagingHosts\hirzla.native_host` | Cartella `NativeMessagingHosts` del browser | Cartella `NativeMessagingHosts` o `native-messaging-hosts` del browser |

Su Linux, `$XDG_DATA_HOME` e `$XDG_CONFIG_HOME` sostituiscono `~/.local/share` e `~/.config`
quando queste variabili sono definite. Il motore di visualizzazione dell'applicazione conserva
anche i propri dati (tema, durata di visualizzazione di un segreto mostrato), in una cartella
che prende il nome da `app.hirzla.desktop`, senza segreti.

I frammenti di un kit di recupero e i file di esportazione di armadietto (`.hirzla-export`) si
trovano dove li ha salvati.

## Cancellare tutto { #tout-effacer }

Per non lasciare nulla, dopo la disinstallazione:

1. Se non l'ha già fatto, cancelli la cassaforte dall'applicazione **prima** di disinstallare
   (vedere sopra), per rimuovere le chiavi di Windows Hello o di Touch ID.
2. Elimini le cartelle della tabella: `%APPDATA%\Hirzla` e `%APPDATA%\app.hirzla.desktop` su
   Windows; `~/Library/Application Support/Hirzla` e
   `~/Library/Application Support/app.hirzla.desktop` su macOS; `~/.local/share/hirzla`,
   `~/.config/hirzla` e `~/.config/app.hirzla.desktop` su Linux.
3. Rimuova il manifesto dell'host nativo e, su Windows, la sua chiave di registro.
4. Rimuova l'estensione dalla pagina delle estensioni del browser.
