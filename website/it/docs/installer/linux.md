---
title: Installare Hirzla su Linux
description: "Installare il gestore di password Hirzla su Linux x86-64: pacchetto deb o rpm, WebKitGTK 4.1, glibc 2.34, archivio della riga di comando."
---

# Installare Hirzla su Linux

Hirzla si installa su Linux **x86-64** tramite un pacchetto deb (Debian, Ubuntu) o rpm (Fedora
e distribuzioni rpm). Gli eseguibili richiedono la **glibc 2.34** o più recente e
**WebKitGTK 4.1**: in pratica Ubuntu 22.04, Debian 12 e le versioni successive. Per una
postazione senza interfaccia grafica, un archivio contiene la sola riga di comando.

!!! warning "Limitazione"
    Non viene pubblicata alcuna AppImage, e non esistono pacchetti per i processori ARM. I
    pacchetti non sono firmati in GPG e non sono distribuiti tramite un repository di
    pacchetti: verifichi il file scaricato ([Scaricare](index.md#verifier-le-fichier-telecharge)).

## Dipendenze { #dependances }

I pacchetti dichiarano queste dipendenze, che il gestore di pacchetti installa dai repository
della distribuzione (o dal suo mirror interno):

| Pacchetto deb | Libreria rpm | Ruolo |
| --- | --- | --- |
| `libwebkit2gtk-4.1-0` | `libwebkit2gtk-4.1.so.0` | Motore di visualizzazione dell'applicazione |
| `libgtk-3-0` | `libgtk-3.so.0` | Finestre |
| `libayatana-appindicator3-1` | `libayatana-appindicator3.so.1` | Icona nell'area di notifica |
| `libudev1` | `libudev.so.1` | Chiavi di sicurezza FIDO2 via USB |

Su RHEL e openSUSE, la disponibilità di WebKitGTK 4.1 e di `ayatana-appindicator` non è stata
verificata.

## Installare il pacchetto { #installer-le-paquet }

=== "Debian, Ubuntu"

    ```sh
    sudo apt install ./Hirzla_2.2.0_amd64.deb
    ```

    Il `./` è necessario: indica ad `apt` un file locale.

=== "Fedora e distribuzioni rpm"

    ```sh
    sudo dnf install ./Hirzla-2.2.0-1.x86_64.rpm
    ```

    Su openSUSE: `sudo zypper install ./Hirzla-2.2.0-1.x86_64.rpm`. Il pacchetto non è firmato
    in GPG: `rpm -K` segnala solo checksum, nessuna firma.

Il pacchetto si chiama `hirzla`. Installa:

| Elemento | Posizione |
| --- | --- |
| Eseguibili `hirzla-desktop`, `hirzla-core`, `hirzla`, `hirzla-native-host` | `/usr/bin/` |
| Manifesto degli eseguibili | `/usr/bin/hirzla-clients.manifest` |
| Collegamento dell'applicazione | `/usr/share/applications/Hirzla.desktop` |

Il pacchetto non esegue alcuno script all'installazione, non dichiara l'host nativo
dell'estensione e non installa alcun servizio.

Avvii **Hirzla** dal menu delle applicazioni, oppure `hirzla-desktop` in un terminale. Compare
la schermata **Bienvenue dans Hirzla** (*Benvenuto in Hirzla*): faccia clic su **Créer mon
coffre** (*Crea la mia cassaforte*) e segua [Primi passi](../utiliser/index.md).

![Schermata «Bienvenue dans Hirzla» al primo avvio, con il pulsante «Créer mon coffre»](/assets/captures/bienvenue-clair.webp){ .capture .clair width="1600" height="1031" loading="lazy" }
![Schermata «Bienvenue dans Hirzla» al primo avvio, con il pulsante «Créer mon coffre»](/assets/captures/bienvenue-sombre.webp){ .capture .sombre width="1600" height="1031" loading="lazy" }

La cassaforte viene creata in `~/.local/share/hirzla/coffre.hirzla` (oppure
`$XDG_DATA_HOME/hirzla/coffre.hirzla` se questa variabile è definita).

## Archivio della riga di comando { #archive-de-la-ligne-de-commande }

Per un server, una postazione senza interfaccia grafica o una distribuzione senza un pacchetto
adatto, `hirzla-cli-2.2.0-linux-x86_64.tar.gz` contiene:

| File | Ruolo |
| --- | --- |
| `hirzla` | La riga di comando |
| `hirzla-core` | Il nucleo |
| `hirzla-native-host` | L'host nativo dell'estensione |
| `hirzla-clients.manifest` | Il manifesto firmato degli eseguibili |
| `native-host-manifests/chromium.json`, `firefox.json` | Modelli di dichiarazione dell'host nativo |
| `LICENSE`, `NOTICE` | Licenza e note legali |

1. Decomprima l'archivio in una cartella che solo Lei (o root) può modificare, per esempio:

    ```sh
    sudo mkdir -p /opt/hirzla
    sudo tar -xzf hirzla-cli-2.2.0-linux-x86_64.tar.gz -C /opt/hirzla --strip-components=1
    ```

2. Tenga `hirzla`, `hirzla-core`, `hirzla-native-host` e `hirzla-clients.manifest` **nella
   stessa cartella**: il nucleo si avvia solo con il proprio manifesto accanto, e accetta solo
   client che si trovano accanto a lui.
3. Crei la cassaforte: `/opt/hirzla/hirzla init`. Vedere [Riga di comando](../cli/index.md).

L'archivio non contiene l'applicazione desktop. La glibc 2.34 resta necessaria.

## Area di notifica { #zone-de-notification }

L'icona di Hirzla compare nell'area di notifica se il desktop ne ha una. GNOME non ne ha senza
un'estensione (per esempio «AppIndicator»): in tal caso, chiudere la finestra blocca la
cassaforte e chiude l'applicazione, cosa che Hirzla Le segnala.

## Bloccare la memoria del nucleo { #verrouiller-la-memoire-du-noyau }

Affinché nessun segreto possa essere scritto nel file di swap, il nucleo blocca la propria
memoria quando il limite `memlock` del Suo account lo consente. Aumenti questo limite (per
esempio `DefaultLimitMEMLOCK=infinity` in `/etc/systemd/user.conf`, oppure una riga `memlock`
in `/etc/security/limits.conf`), riapra la sessione, poi sblocchi la cassaforte e verifichi:

```sh
hirzla status
```

Risultato atteso: «Mémoire verrouillée : appliqué» (*Memoria bloccata: applicato*). Su Windows
e macOS, la memoria del nucleo non è bloccata (vedere
[Modello di minaccia e limiti](../securite/modele-de-menace.md)).

## Chiave di sicurezza FIDO2 { #cle-de-securite-fido2 }

Una chiave di sicurezza FIDO2 che supporta l'estensione `hmac-secret` può sbloccare la
cassaforte (**Réglages › Sécurité › Déverrouillage** (*Impostazioni › Sicurezza › Sblocco*)).
A seconda della distribuzione, l'accesso a una chiave USB può richiedere una regola udev della
distribuzione o del produttore. Il chip TPM non viene usato. Vedere
[Bloccare e sbloccare](../utiliser/deverrouillage.md).

## Compilazione automatica { #saisie-automatique }

La compilazione automatica in un'altra applicazione funziona su X11. Su Wayland senza un
server X raggiungibile, il pulsante **Saisir dans une application…** (*Digita in
un'applicazione…*) non compare.

## Disinstallare { #desinstaller }

`sudo apt remove hirzla` oppure `sudo dnf remove hirzla`. La Sua cassaforte non viene
eliminata: vedere [Disinstallare Hirzla](desinstaller.md).
