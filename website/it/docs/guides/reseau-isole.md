---
title: Installare in rete isolata
description: "Hirzla in una rete isolata senza Internet: nessuna chiamata in uscita, installazione offline, WebView2, verifica, aggiornamenti, hirzlad interno."
---

# Installare in rete isolata

Hirzla funziona senza accesso a Internet: non invia alcuna telemetria, non carica nulla da una
CDN, e la ricerca delle nuove versioni dell'applicazione è disattivata per impostazione
predefinita. L'unico scambio di rete possibile è quello di una postazione in modalità Server verso il server `hirzlad` che Lei ha collegato, e `hirzlad`
stesso non apre alcuna connessione in uscita. Questa guida descrive un'installazione completa
su una rete isolata: preparazione dei file, installazione delle postazioni, server interno,
aggiornamenti e limiti attuali.

## Che cosa si connette, e a che cosa { #ce-qui-se-connecte-et-a-quoi }

| Componente | Connessioni di rete |
| --- | --- |
| Nucleo `hirzla-core` in modalità Self | Nessuna. |
| Nucleo in modalità Server | Solo verso il server collegato, durante una sincronizzazione o un'azione di condivisione, e nulla prima della conferma della sua impronta. |
| Applicazione desktop, CLI, host nativo | Nessuna: comunicano con il nucleo tramite un canale locale (socket Unix o named pipe), mai in TCP. |
| Estensione del browser | Nessuna: comunica con l'host nativo della postazione. |
| Server `hirzlad` | Resta in ascolto su due porte (dispositivi e amministrazione) e non apre alcuna connessione in uscita. Un test del progetto lo verifica con `strace`. |

Non esiste alcuna verifica online di licenza, di revoca di certificati o di versione.

## 1. Preparare i file su una postazione connessa { #1-preparer-les-fichiers-sur-un-poste-connecte }

1. Su una postazione con accesso a Internet, scarichi dalla
   [pagina dell'ultima versione](https://github.com/Phdhebde/Hirzla/releases/latest) i file
   che Le servono, e sempre `SHA256SUMS`:

    | File | Per |
    | --- | --- |
    | `Hirzla_2.3.0_x64_fr-FR.msi` | postazioni Windows 10 e 11, x64 |
    | `Hirzla_2.3.0_aarch64.pkg` | postazioni macOS 11 e successivi, Apple Silicon |
    | `Hirzla_2.3.0_amd64.deb`, `Hirzla-2.3.0-1.x86_64.rpm` | postazioni Linux x86-64 |
    | `hirzla-cli-2.3.0-linux-x86_64.tar.gz` | CLI, nucleo e host nativo per un'altra distribuzione Linux, e modelli di manifesto dell'host nativo |
    | `hirzla-extension-2.3.0.zip` | estensione del browser |
    | `hirzlad-2.3.0-linux-x86_64.tar.gz` | server `hirzlad` e `hirzla-audit-verify` |

2. Verifichi i checksum e poi, finché dispone di rete, la provenienza (vedere
   [Verificare un download](../securite/verifier.md)):

    ```sh
    sha256sum -c --ignore-missing SHA256SUMS
    gh attestation verify Hirzla_2.3.0_amd64.deb --repo Phdhebde/Hirzla
    ```

    `sha256sum` funziona offline; `gh attestation verify` richiede un accesso alla rete.

3. Recuperi anche ciò che Hirzla non include:
    - per Windows, il programma di installazione **autonomo** del «WebView2 Runtime Evergreen»
      di Microsoft, se le Sue postazioni non lo hanno già;
    - per Linux, i pacchetti da cui dipende Hirzla, dal Suo mirror interno:
      `libwebkit2gtk-4.1-0`, `libgtk-3-0`, `libayatana-appindicator3-1`, `libudev1` (nomi
      Debian e Ubuntu).

4. Trasferisca il tutto sulla rete isolata con il Suo circuito abituale (supporto rimovibile
   controllato, stazione di transito), poi verifichi di nuovo `SHA256SUMS` all'arrivo.

!!! warning "Limitazione"
    `SHA256SUMS` è firmato in GPG solo per la versione 1.0.0, e la chiave pubblica GPG non è
    ancora pubblicata. Per una prova di origine verificabile offline, confronti il manifesto dei
    client con la chiave dell'editore usando `hirzla-signer`, da compilare personalmente a
    partire dal tag della versione: vedere [Verificare un download](../securite/verifier.md).

## 2. Installare le postazioni { #2-installer-les-postes }

=== "Windows"

    1. Se necessario, distribuisca prima il WebView2 Runtime offline, con i Suoi strumenti
       abituali. Il programma di installazione di Hirzla non lo include e non lo scarica.
    2. Distribuisca il MSI. Installa Hirzla in `C:\Program Files\Hirzla\`.
    3. Il MSI non ha una firma Authenticode: Windows può mostrare un avviso SmartScreen.
       Vedere [Installare su Windows](../installer/windows.md).

=== "macOS"

    1. Installi il pacchetto da riga di comando:
       `sudo installer -pkg Hirzla_2.3.0_aarch64.pkg -target /`.
    2. Il pacchetto non è firmato da Apple: Gatekeeper può bloccarlo se viene aperto dal
       Finder. Vedere [Installare su macOS](../installer/macos.md).
    3. Homebrew richiede un accesso alla rete: non è adatto a una rete isolata.

=== "Linux"

    1. Renda disponibili le dipendenze tramite il Suo mirror interno.
    2. Installi il pacchetto locale: `sudo apt install ./Hirzla_2.3.0_amd64.deb` oppure
       `sudo dnf install ./Hirzla-2.3.0-1.x86_64.rpm`.
    3. Servono glibc 2.34 o più recente (Ubuntu 22.04, Debian 12 o più recenti) e
       WebKitGTK 4.1.

Per l'estensione, carichi la cartella decompressa di `hirzla-extension-2.3.0.zip` e installi a
mano il manifesto dell'host nativo: nessun programma di installazione lo fa. Vedere
[Installare l'estensione](../installer/extension.md).

!!! warning "Limitazione"
    L'estensione non è pubblicata in nessuno store e non esiste alcun pacchetto firmato da
    Mozilla. In Firefox si carica come componente aggiuntivo temporaneo e scompare al riavvio
    del browser; in Chromium richiede la modalità sviluppatore.

## 3. Verificare che nessuna chiamata esca { #3-verifier-quaucun-appel-ne-sort }

- Blocchi tutto il traffico in uscita dalle postazioni, tranne quello verso il server
  `hirzlad` se lo usa, e verifichi che Hirzla funzioni: creazione della cassaforte, sblocco,
  compilazione nel browser, sincronizzazione.
- Osservi le connessioni di una postazione con i Suoi strumenti abituali (registro del
  firewall, `ss -tnp` su Linux): deve comparire solo il nucleo in modalità Server, verso
  l'indirizzo del server.
- Il codice è pubblico: la regola «nessuna chiamata di rete in uscita non configurata» fa parte
  delle regole non negoziabili del progetto
  ([Contribuire](../contribuer/index.md#regles-non-negociables)).

## 4. Installare un server `hirzlad` interno { #4-installer-un-serveur-hirzlad-interne }

Il server è un archivio Linux x86-64 senza dipendenze di rete. È adatto così com'è a una rete
isolata:

- `hirzlad` resta in ascolto su due indirizzi IP letterali, uno per i dispositivi e uno per
  l'amministrazione, con certificati emessi dall'**autorità di certificazione del Suo sito**.
  Non genera certificati.
- Le postazioni si collegano tramite un link di invito `hirzla-invitation:…` o tramite
  l'indirizzo `hirzla://HÔTE[:PORT]` (porta 7443 per impostazione predefinita lato
  postazione), il certificato dell'autorità e l'impronta del server. Il nome host viene risolto
  dal DNS interno della postazione.
- Il registro di audit si verifica e si esporta offline con `hirzla-audit-verify`.

La procedura completa si trova in [Installare e inizializzare hirzlad](../administrer/installer.md).

!!! warning "Limitazione"
    `hirzlad` non invia da sé il proprio registro a un SIEM: il trasporto syslog TLS non è stato
    scritto. `hirzla-audit-verify --export syslog` produce i messaggi sul proprio standard
    output, da instradare con i Suoi strumenti. Non c'è né replica su più nodi, né sigillo
    tramite HSM: un solo nodo, sigillato da un quorum di depositari.

## 5. Aggiornare offline { #5-mettre-a-jour-hors-ligne }

In una rete isolata non cambia nulla: la ricerca delle nuove versioni dell'applicazione desktop
resta disattivata finché nessuno la attiva. Per vietarla su tutto il parco, collochi su ogni
postazione il file `mise-a-jour.conf` con `source = aucune`, oppure la regola corrispondente del
criterio dell'organizzazione ([Per un amministratore](../installer/mise-a-jour.md#pour-un-administrateur)). La procedura effettiva oggi:

1. Legga le note della nuova versione. Quando indicano «Mettez à jour le serveur»
   (*Aggiornate il server*), aggiorni `hirzlad` (e `hirzla-audit-verify`) prima delle
   postazioni.
2. Prepari e verifichi i nuovi file come al passaggio 1.
3. Installi il nuovo programma di installazione sopra il precedente: MSI, `.pkg`, oppure
   `apt`/`dnf` del nuovo pacchetto locale.
4. Su ogni postazione, l'applicazione, la CLI, l'host nativo e il nucleo devono avere la stessa
   versione. Se il vecchio nucleo è ancora in esecuzione, l'applicazione mostra «Accès refusé :
   cette application n'est pas autorisée à parler au noyau…» (*Accesso negato: questa
   applicazione non è autorizzata a comunicare con il nucleo…*): chiuda la sessione o riavvii
   la postazione. Il pacchetto macOS arresta da sé il vecchio nucleo.

!!! warning "Limitazione"
    Hirzla sa applicare un pacchetto di aggiornamento offline firmato con la chiave
    dell'editore (`.hirzla-maj`, da riga di comando: `hirzla mise-a-jour verifier` poi
    `appliquer`), ma **nessun pacchetto di questo tipo è ancora stato pubblicato**. I programmi
    di installazione MSI, deb, rpm e `.pkg` non impediscono il ritorno a una versione
    precedente. Vedere [Aggiornamento offline](../cli/mise-a-jour.md).

Dalla versione 2.3.0, l'applicazione desktop può anche cercare nuove versioni su una fonte
configurata (ADR 0094, in francese), ad esempio un mirror interno in `https://`. Questa ricerca
è disattivata per impostazione predefinita; senza un mirror raggiungibile dalla rete isolata, le
procedure qui sopra restano quelle previste. Vedere
[Aggiornare](../installer/mise-a-jour.md#mise-a-jour-depuis-une-source-configuree).

## Vedere anche { #voir-aussi }

- [Sistemi supportati](../decouvrir/plateformes.md)
- [Aggiornare](../installer/mise-a-jour.md)
- [Panoramica dell'amministrazione](../administrer/index.md)
